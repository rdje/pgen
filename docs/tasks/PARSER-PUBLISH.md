# PARSER-PUBLISH: every PGEN parser installable as a released package, so a consumer declares a version instead of building PGEN

## Metadata

- Tree ID: `PARSER-PUBLISH`
- Status: `proposed` (planned 2026-11-20 with the director; **scheduled by the agent since 2026-12-08**, when the director
  delegated the timing of the split into one crate per parser; nothing is started; publication keeps its gate and its decisions)
- Family / slice-id prefix: `PGEN-PARSER-PUBLISH-<NNNN>`
- Created: `2026-11-20`
- Owner: the packaging pipeline (grammar-neutral) and each parser's crate
- Applies to: every PGEN parser. The regex parser is the first, because RGX waits on it.
- **Frontier: `.0`, then `.1`**, in the order of the Schedule section (`PGEN-PARSER-PUBLISH-0006`). Nothing is urgent (the director,
  2026-11-20); when is the agent's to decide (the director, 2026-12-08).

## The director's words (2026-11-20, verbatim)

> *"before RGX can be released or published, say on crates.io or similar platforms, PGEN regex parser needs to be published
> or released on such platforms first. We need to be decide when we think PGEN regex parser is worthy of such publication
> and lay out the required steps to achieve that in a signoff and production-grade way."*

> *"Publishing any PGEN parsers on such platforms mean we will start receiving demands or PRs, so we need to be ready such
> potentially extra works."*

> *"Ideally PGEN regex parser shall be installed and RGX shall use it without needing a git submoduling it"*

> *"this publication proceed is applicable to all PGEN parsers not just the regex parser. [...] you can plan things but do not
> start anything yet. RGX will wait on PGEN regex parser to be published to do anything on its side."*

> *"RGX is aimed at being published after PGEN regex parser goes live, I mean is published, then I guess RGX will have met some
> of its internal requirements first before deciding to go live too, I mean to publish to crates.io."*

## The director's words (2026-12-08, verbatim)

Asked whether the regex parser's standalone crate should be scheduled once the open regex defects are closed:

> *"it is up to you. You are the elite coder here. The direction is to have PGEN create a different crate per parser. That is
> what we should work towards at some point. PGEN crates would make it really easy to publish them later."*

- **What it settles.** The direction is one crate per parser inside PGEN, and when it is built is the agent's decision.
- **What it does not settle.** Publication to a registry. The gate below and the director's decisions (names, the
  registry account, the licence, the policy for outside contributions, speed) stand, and are asked before `.8`.

The same morning the director asked why a LinkedSpec test run compiles PGEN at all, the chain being LinkedSpec, which pins
RGX, which pins PGEN:

> *"I do not see the point in recompiling RGX every time there is a change in LINKEDSPEC code, because RGX is pinned in
> LINKEDSPEC. […] It would be fine if you guys, I mean PGEN, RGX and LINKEDSPEC can have a thorough discussion on all this and
> sort that out […] that is when RGX needs to rebuild PGEN and when LINKEDSPEC needs to rebuild RGX."*

The discussion was opened by mail the same hour. What it found is under *Why* below and its work is leaf `.0`.

## Why: install, do not submodule (measured 2026-11-20, read-only in the consumers)

- RGX embeds PGEN as its submodule `subs/pgen` and calls `pgen::embedding_api::parse_grammar_profile_named("regex",
  "regex_default", …)` and `parse_grammar_profile_ast_dump_named`. Its CI and its root Makefile run
  `make -C subs/pgen/rust regex_parser_bootstrap` on every fresh checkout: they build PGEN's generator and generate the regex
  parser each time, because `generated/` is not in Git since `0ed2b2ad0` (2026-04-29). A cold clone broke it once (RGX's
  `PGEN-RGX-0090`). LINKEDSPEC holds RGX as a submodule and inherits the step. RGX's pin of PGEN (`d9d41c28d`, 2026-07-21)
  was 1,198 commits behind when read.
- crates.io refuses a crate with a path or git dependency, so RGX cannot be published there while it reaches PGEN that way.
- `pgen` is one crate (`1.0.0`, MIT, edition 2024, `rust-version` 1.95, no `repository` field) holding every family;
  `generated/` is 277 MB, of which the SystemVerilog parser is 145 MB and the regex parser 38 MB (1.7 MB under `gzip -9`).
  One package per parser fits a registry; the whole crate does not.
- The repository is public on GitHub, so issues and PRs can already arrive; a registry multiplies the visibility.
- Measured 2026-12-07 (`OPS-MEMSAFE.4`'s reading of that day): one optimized compile of the whole `pgen` crate, for the
  regex timing probe, held 18 GB of compiler memory at its peak and took 18 minutes on this 24 GB host (`opt-level=3`, one
  code-generation unit, every generated parser in the crate). A consumer that builds PGEN compiles that crate too; a
  crate that holds one parser does not.
- **A pin does not stop a rebuild (2026-12-08, `PGEN-PARSER-PUBLISH-0006`).** Cargo knows nothing of a submodule's pin: it rebuilds a
  path dependency by file modification times, feature set, profile and flags, per target directory. Seen that morning
  in the process table: a `cargo test` in LinkedSpec's directory compiling the crate `pgen` from its copy of RGX's
  submodule (3.4 GB resident after one minute). What each side said, by mail, the consumers' build setups being theirs
  to state and not read from here:
  - **RGX**: its bootstrap and its local CI call PGEN's published `regex_parser_bootstrap` target only when a required
    generated parser is missing; a presence check, which does not attest the pin, so after a pin move its integration
    guide requires an explicit regeneration. One persistent target directory. It proposed to tell two kinds of reuse
    apart, generation and compilation, and asked PGEN for a stamp it can compare without knowing internals.
  - **LinkedSpec**: ordinary runs use a kept checkout and target directory; that morning's run was one focused
    `cargo test` and its log shows one compile of `pgen`, whose cause it has not established. Its milestone gate uses
    fresh checkouts and target directories on purpose for some probes, and some focused runs use another feature or
    compiler-flag set. It will run the same command twice on an unchanged tree with Cargo's fingerprint log.
  - **PGEN's own share, measured.** (1) A checkout holds no generated parser (`generated/` is ignored), so a cold
    consumer builds the generator, generates, and compiles the crate again. (2) A regeneration with the same bytes
    moves the file's modification time: the regex parser generated again over itself by the generator built at
    `6fa2c2036`, 51,751,338 bytes and the same SHA-256 before and after, and the time moved (`std::fs::write`,
    `rust/src/main.rs` line 1400,
    is unconditional); and `rust/build.rs` line 24 tells Cargo to watch the generated directory. So a consumer that
    regenerates recompiles, whatever the bytes. (3) The consumer compiles the whole library for one parser.

## The decided shape

- **PGEN is the generator**, run once per release. **Each parser is a released, self-contained package**: its generated parser,
  the runtime it needs, its typed API and its AST types, with a version. A consumer declares the version and never compiles
  PGEN or runs its pipeline; a fix arrives by a version bump.
- **Why a package and nothing else.** A Cargo git dependency drops the submodule but not the build-time generation (the
  generated parser is not in Git). Copying the generated parser into a consumer's Git breaks the director's rule that
  generated artifacts never enter Git, in any project. A crate whose build script generates the parser ships PGEN's whole
  generator. A registry package holds the generated code in a build product, which is what the rule allows.
- **The packaging pipeline is grammar-neutral**: any grammar in, one crate out. Prior art to read first: `rtl_frontend`, a
  standalone crate in this repository wired to `rtl_const_expr`.
- **One destination: crates.io** (decided by the director, 2026-11-20). A private registry was planned for a consumer that
  stays internal; RGX is headed for crates.io, so each crate goes there directly once it passes the gate. RGX then depends on
  the published regex crate while it is still unpublished itself, and decides its own publication later, on its own
  requirements. The public-facing documents and the contribution policy are therefore owed by the first release.

## The gate: when a parser is worthy of publication

All five, per parser:

1. **Its verdicts are settled**: no decision pending that would move what it accepts. For regex: `REGEX-PCRE2-FIDELITY`
   `ROUTED-IN-5` complete (every oracle case dispositioned, any narrowing released, the dialect statement approved by the
   director). For another parser: its open ledger entries and its family's pending verdict decisions.
2. **A standalone crate** with a small typed API (parse, typed nodes, errors with spans) that its consumer can switch to.
3. **Hardening passed**: a fuzz campaign with no panic or abort, adversarial nesting refused with a clean error (never a stack
   overflow), memory and time bounds measured and documented.
4. **Release engineering in CI**: semver checks, a package dry run with its size checked, a changelog per crate, the minimum
   Rust version stated, documentation that renders on docs.rs, and the parser's mdBook current for the release (its two book
   doctrines green).
5. **The public-facing documents and policy approved by the director**, before the first release.

Full `Done` is not required (`Provisional` ships). The family's leg-1 debt is closed or stated in the crate's README. For regex,
gate 1 is essentially its leg-3 table, so publication and `Done` arrive close together. A crate starts at `0.x`, its internal
release number recorded in its changelog, and reaches `1.0` after a consumer has shipped on it.

## The policy for outside contributions (to be approved before the first release)

- **Issues welcome**, through a template: the input, the expected and the actual verdict, the reference version (PCRE2 for regex,
  the edition for SystemVerilog).
- **PRs as reproducers and test cases only.** A grammar or engine change goes through PGEN's own process, the PR's case becoming
  the leaf's reproducer ("PRs by arrangement"). A PR against generated code cannot be taken: the grammar is the source of truth.
- **A private security channel** for crash and denial-of-service reports on hostile input.
- **No promised response time.** Triage and draft replies by the agent; a public reply is posted by the director, or by the agent
  only under the director's explicit delegation.

## Leaves (all `todo`, none started)

- `.0` **Before the split: a consumer rebuilds PGEN only when its pin moves** (opened 2026-12-08, `PGEN-PARSER-PUBLISH-0006`, from the
  discussion with RGX and LinkedSpec). Three items PGEN owes its consumers. (a) A generation stamp written beside the
  generated parser: the parser's contract fingerprint and the identities of the grammar and of the generator that wrote
  it, so that a consumer can tell *still valid* from *regenerate* without reading PGEN's internals. (b) A regeneration
  that leaves an identical file untouched and says *reused*: compare, then write. It is the generator's, for every
  grammar. (c) A *when to rebuild* table in the regex integration contract: regeneration apart from compilation; the
  identities a cached build depends on (pin, toolchain, profile, features, flags, target directory); the cold cases (a
  missing generated parser, a missing or incompatible target directory). Its wording goes to RGX and LinkedSpec before
  it lands, as a release's changes do. Tier: ENGINE for (a) and (b), contract for (c).
  - **What the discussion settled (2026-12-08, `PGEN-PARSER-PUBLISH-0007`; two rounds by mail).**
    Both consumers accepted this text by mail: LinkedSpec at 08:44 UTC, RGX at 13:50 UTC. RGX will verify the public
    contract and its adoption under its own integration task when the stamp and the no-write behaviour ship.
    It enters the regex integration contract together with (a) and (b), not before.
    - *Scope.* The rows are written for PGEN's direct consumer. Below it, a consumer follows its supplier's documented
      bootstrap and never has to find or read a transitive generated file: LinkedSpec follows RGX's bootstrap, and RGX's
      bootstrap owns the check of PGEN's stamp once the contract ships (LinkedSpec's request, RGX's agreement).
    - *Generation* (PGEN's generator writes the outputs; for RGX the regex parser and the return annotations). The
      consumer's bootstrap runs the check on a cold checkout and on a pin change: it compares the stamp. It refreshes,
      by the published regeneration target, when a required output is missing, or when the stamp is absent, of an
      unsupported schema version, or does not match. Otherwise it reuses. A pin change alone is no reason to
      regenerate (RGX's correction of the first draft, which said it was). A generation step run anyway leaves
      identical files untouched and prints *reused*.
    - *Compilation* (Cargo). A compiled `pgen` is reused only while the target directory, the toolchain and target
      triple, the profile, the feature set, the compiler flags, PGEN's sources at the pin and the generated outputs
      all stay the same. Cold for compilation means that no valid compiled target is available: a first build, a
      fresh or incompatible target directory. A fresh target directory does not by itself require generation; an
      isolated checkout may be cold for both, and a deliberate isolation run pays that by design. Another feature
      set or other compiler flags in the same target directory are Cargo behaviour to check for the configuration in
      use: the table states no guarantee there (LinkedSpec's wording, in place of the first draft's promise).
    - *The stamp* (RGX's specification, adopted for (a)). A versioned UTF-8 JSON file beside the outputs: a schema
      version; a stable parser identifier; the public contract version and fingerprint; a grammar digest; a generator
      identity that covers the generation options that matter; for each output its relative name and content digest.
      No absolute path and no timestamp. It covers both outputs RGX's bootstrap requires.
    - *A constraint for (b), read in the generator's make flow the same day and not yet measured.* The flow's file
      rules compare modification times (`rust/Makefile`; this host's make reads whole seconds, which
      `scripts/make_freshness_guard.sh` repairs for the same-second case only). An output left untouched stays older
      than an input that was rewritten, so its rule runs again at every call. (b) therefore applies to every file the
      chain writes (the grammar's JSON, the parser, the annotation inventory), and the stamp, not a modification
      time, is the consumer's evidence. The sentence *not after the no-write fix* reaches the contract only after a
      paired run with Cargo's fingerprint log shows it.
    - *Open on the consumers' sides:* LinkedSpec's paired warm run with Cargo's fingerprint log, which tells whether
      the same-content rewrite explains a compile it saw; RGX's stamp check in its bootstrap, after the contract ships.
- `.1` **The crate's design**, grammar-neutral: what runtime a generated parser needs and where it lives (inlined or a small
  shared runtime crate), the typed public API, the AST types and their serialization, naming, `no_std` (RGX's `rgx-core` has a
  `std` feature: read what it needs). Reads `rtl_frontend` first. Tier: ENGINE.
- `.2` **The packaging pipeline**: grammar to crate, the generated code included in the package (never in Git), the size
  checked, `cargo package` run in CI. Each crate's package carries the text of the Apache License 2.0 (decision 4; `LICENSE`
  section 4(a)): measured 2026-12-18, `cargo package --list` in `rtl_const_expr/` lists only the files of that directory, so
  the root `LICENSE` is in no package until the pipeline puts a copy there. Tier: ENGINE / OPS.
- `.3` **Hardening**: coverage-guided INPUT fuzzing of the crate's parse API (`cargo-fuzz` / libFuzzer, sanitizers on), seeded
  with the grammar's own stimuli samples and the family's corpus (for regex the PCRE2 oracle; PCRE2 ships its own libFuzzer
  harness under `testdata/fuzzing/`, prior art); the properties: no panic, no abort, no stack overflow on adversarial nesting
  (a clean error instead), a time and memory bound per input measured and documented; for regex a differential target
  against PCRE2's compile verdict, each divergence sorted by `ROUTED-IN-5`'s three outcomes. Not mutation testing (below).
  Today nothing fuzzes input coverage-guided: the stimuli generator makes grammar-valid samples (a seed corpus), and the
  stimuli spec deferred `libfuzzer-sys`. Tier: ENGINE.
- `.4` **Release engineering**: versioning (`0.x`, the internal release in the changelog), semver checks, the changelog per crate,
  the minimum Rust version, docs.rs. Mutation testing (`cargo-mutants`), which changes the CODE to check that the tests notice,
  applies to the hand-written code a crate ships (its runtime and API layer), not to its generated parser; it is the diff-scoped
  tier `CI-PARITY-GATE-ROT` already proposes (T5), reused, not duplicated. Tier: OPS.
- ~~`.5` The registry for phase A~~ — **not needed** (the director, 2026-11-20: crates.io is the destination; RGX follows the
  regex crate there). The crates.io account and its publishing token are decision 1.
- `.6` **The public-facing documents**: README per crate, CONTRIBUTING, SECURITY, issue templates, the policy above. Each
  parser's own mdBook is its crate's user guide (the director, 2026-11-20: *"that is why all PGEN parsers have their own
  mdbook"*): it already carries the Grammar Reference derived from the EBNF (`PARSER-BOOK-LOCKSTEP`) and names the release its
  family ships (`PARSER-BOOK-CURRENCY`). The README points to it, the API reference is on docs.rs, and where the rendered book
  is hosted for the public is decided here. Tier: process.
- `.7` **The regex crate**, the first: behind gate 1 (`ROUTED-IN-5`). Its consumer, RGX, moves to it on its own side.
- `.8` **Publication on crates.io**: the regex crate's first release once gates 1 to 5 hold; each later parser by the same path.

## The director's decisions (asked before publication, `.8`; the split itself is the agent's to schedule since 2026-12-08)

1. The crate names, and who owns the registry account and its publishing token.
2. The PR policy above.
3. Who answers public issues.
4. ~~The license~~ — **answered** (the director, 2026-12-18: *"Let's apply your recommendation and let's GRAMORPH know"*):
   **Apache-2.0, in every crate** (`docs/decisions/project_pgen_license_is_apache_2_0.md`). Every manifest declares
   `license = "Apache-2.0"`; `LICENSE` and `README.md` already said it; the doctrine `LICENSE-AGREEMENT` holds the three
   together on every commit; GRAMORPH was told that day. Before it, **the files disagreed** (read 2026-12-18, when GRAMORPH asked which
   license applies to the crate it links, mail `msg_01a288568b3375f1a6b6821ef557a6fb`): the root `LICENSE` was the text of the
   Apache License 2.0 (since the first commit, `2295bdfc0`) and `README.md` said Apache-2.0, while `rust/Cargo.toml` declared
   `license = "MIT"` (since `2baa468f0`, 2025-09-02); `rtl_frontend`, `rtl_const_expr`, `tools/generators` and
   `test_parsers/json_test` declared none, and there was no `NOTICE`. No decision record named the license. RGX and Nexsim
   are told with the commit that changes the manifests.
5. ~~Whether RGX stays internal~~ — **answered** (2026-11-20): crates.io, the regex crate first; RGX publishes later, on its own
   requirements.
6. **Speed and the gate** (logged by the agent, 2026-12-07, `PGEN-PARSER-PUBLISH-0005`: two records disagree). The row of `RGX-0078` in
   `docs/TASK_TREE.md` names regex speed a publication blocker, its closure a geometric mean under 5 times PCRE2's compile
   time. The gate above names no speed condition, and the director ordered on 2026-12-01 that the speed campaign waits for
   functionality and is then the engine's, for every parser (`docs/decisions/feedback_correctness_before_speed.md`). Measured
   that day on that tree's eight patterns: 5.46 times at release `1.1.106`, 5.15 times at `1.1.112`'s first build; RGX's own
   instrument read 8.64 times at `1.1.106`. To decide: speed as a sixth condition of the gate, or a `0.x` crate that states
   its measured ratio, with the engine-wide speed-up a condition of `1.0`. The agent recommends the second: a speed-up
   arrives by a version bump with no change of API, and RGX cannot leave the submodule before a crate exists.

## Schedule

**Scheduled by the agent on 2026-12-08** (`PGEN-PARSER-PUBLISH-0006`; the director that day: *"it is up to you"*). Nothing has run. The order:

1. **`.0`**, after the push of regex `1.1.116`: small, and it removes the rebuilds a consumer pays today.
2. **The regex slice promised to RGX** (`REGEX-0141` and `REGEX-0140`, tree `REGEX-PCRE2-FIDELITY`): a consumer's reported
   defects come before packaging.
3. **`.1`, the crate's design, regex first.** Its first measurement is the closure of what a generated parser calls. Read
   on 2026-12-08: the generated regex parser names only `crate::ast_pipeline::…` (12,914 references), and that directory
   holds 118,835 lines, the generator included. Which of them a parser needs decides the runtime crate.
4. **`.2` and `.7`**: a runtime crate and a regex crate inside this repository, which RGX can take as a path dependency
   before anything is published.

It does not jump ahead of a release in flight: the rest of the current order (`SV-CORPUS-GRAD.13c.2v.68`,
`REGEX-PCRE2-FIDELITY` `ROUTED-IN-5`, `PARSE-DIAGNOSTICS.2` and `.8`) keeps its place. Publication (`.8`) stays behind the
gate and the director's decisions. RGX does nothing on its side until the regex crate exists.
