# PARSER-PUBLISH: every PGEN parser installable as a released package, so a consumer declares a version instead of building PGEN

## Metadata

- Tree ID: `PARSER-PUBLISH`
- Status: `proposed` (planned 2026-11-20 with the director; **nothing is started**: no leaf runs before the director's go)
- Family / slice-id prefix: `PGEN-PARSER-PUBLISH-<NNNN>`
- Created: `2026-11-20`
- Owner: the packaging pipeline (grammar-neutral) and each parser's crate
- Applies to: every PGEN parser. The regex parser is the first, because RGX waits on it.
- **Frontier: none until the director starts the tree.** Nothing is urgent (the director, 2026-11-20).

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

- `.1` **The crate's design**, grammar-neutral: what runtime a generated parser needs and where it lives (inlined or a small
  shared runtime crate), the typed public API, the AST types and their serialization, naming, `no_std` (RGX's `rgx-core` has a
  `std` feature: read what it needs). Reads `rtl_frontend` first. Tier: ENGINE.
- `.2` **The packaging pipeline**: grammar to crate, the generated code included in the package (never in Git), the size
  checked, `cargo package` run in CI. Tier: ENGINE / OPS.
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

## The director's decisions (asked when the tree starts)

1. The crate names, and who owns the registry account and its publishing token.
2. The PR policy above.
3. Who answers public issues.
4. The license (MIT today; MIT or Apache-2.0 is the Rust norm).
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

Not started (the director raised the regex crate again on 2026-12-07, in discussion: not urgent, nothing changes). After the current order (`SV-CORPUS-GRAD.13c.2v.68`, `REGEX-PCRE2-FIDELITY` `ROUTED-IN-5`, `PARSE-DIAGNOSTICS.2` and
`.8`) and only on the director's go. RGX does nothing on its side until the regex crate exists.
