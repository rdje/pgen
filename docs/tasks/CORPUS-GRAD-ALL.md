# CORPUS-GRAD-ALL: every PGEN parser graduates from its external official/recognized corpora before `Done` — exhaustive per-family corpus discovery, audit, and gate wiring

## Metadata

- Tree ID: `CORPUS-GRAD-ALL`
- Status: **`active`** (created 2026-07-22, session #190, on the director's
  cross-family directives — verbatim: "All PGEN parser to be exersized against
  their external and official and recognized test corpus before claiming they
  are done." + "So you will need to do an exhaustive search for each parser and
  pin all the applicable external test corpus that will increase the confidence
  in the fact that the corresponding parser is really Done and is sota,
  signoff-grade." — [[project_all_parsers_done_requires_corpus_graduation]])
- Roadmap lane: the Nexsim delivery directive
  ([[project_nexsim_sv_signoff_delivery_focus]]) + the locked program + the
  external-corpus doctrine ([[project_external_corpus_doctrine]]).
- Created: `2026-07-22`
- Owner: repo-local workflow
- Cross-links: generalizes [[project_sv_done_requires_external_corpus_graduation]]
  (SV = the template campaign, tree `SV-CORPUS-GRAD`); supersedes the
  EXTERNAL-CORPUS "`.3+` not blocking all-parsers-Done" framing (they now DO
  block, per family); supersedes-by-GO the `REJECTS-VALID-DEFENSE` cross-family
  corpus clause (its non-corpus instruments stay parked); acquisition +
  characterization precedents = `EXTERNAL-CORPUS` (`regex_corpus_bundle/`,
  `json_corpus_bundle/`, `stimuli/sv/subs/`, `stimuli/vhdl/subs/`).

## Goal (the tree's single deliverable)

Every parser family's `Done` claim is backed by graduation from an
**exhaustively-discovered, pinned, frozen roster** of external official/
recognized corpora — adjudicated by each corpus's own answer key / governing
spec with **zero unexplained divergences**, proven by standing deterministic
per-family graduation gates wired into each family's `Done` computation — or an
honest, tracked **N/A-with-cause** adjudication where no external corpus can
exist. Never gamed ([[feedback_corpus_expected_from_spec_not_fix]]).

## Per-family state

⛔ **The `LIVE row` column is DERIVED, never stored here** — it is
`jq -r '.families | to_entries[] | "\(.key): \(.value.claimed_status)"' rust/test_data/grammar_quality/done_bar_family_register_v0.json`,
and the register is the authority (`docs/DERIVED_STATE_CONTAINMENT.md` R1/R3). The table below
originally stored a copy, and by `2026-08-08` **four of its rows had silently diverged** from the
register they claimed to report — `regex` and `ebnf` read `Done` here while the register says
`In Progress`, and `vhdl`/`systemverilog_preprocessor` read `Done` here while the register says
`Provisional (corpus pending)`. That is this tree's own instance of the staleness defect class it
exists to burn down ([[project_all_parsers_fully_pass_stimuli_and_external_corpora]] clause 4), so
the copies are removed rather than refreshed.

⭐ **What that correction changes about `.2`:** the VHDL row was demoted honestly at some point
after this tree was opened, so `.2` is no longer *deciding whether to demote* — it is discharging
the `(corpus pending)` clause the register already admits. The 29.4% below is likewise a
`2026-07-22`-vintage number carried for context only; `.2` re-measures before quoting.

| Family | Vendored today | Known gap / note |
|---|---|---|
| regex | PCRE2 `regex_corpus_bundle/` + live gates (2,189-cell oracle corpus, divergences tracked) | LIKELY already graduated — formal audit + roster check (candidates beyond PCRE2: cross-engine/Unicode suites — `.1` adjudicated applicability under the PCRE2-faithful contract) |
| systemverilog | `stimuli/sv/subs/` (sv-tests/verible/slang/verilator + designs) | campaign ACTIVE = `SV-CORPUS-GRAD` (roster additions, e.g. ivtest for `verilog_2005`, adjudicated there); the `403` unexplained divergences are STALE (last regenerated 2026-07-25) |
| systemverilog_preprocessor | (shares SV suites' preprocessor cases) | mapping pinned in `.1`; explicit slice pending |
| vhdl | `stimuli/vhdl/subs/` (ghdl incl. VESTS+gna / nvc / OSVVM / UVVM / vunit + designs; 29.4% at 2026-07-22, **not a HEAD measurement**) | **NOT graduated** — VESTS ≈2,042 compliant-but-rejected real gaps; the second campaign, `.2` (Nexsim also needs VHDL) |
| json (built-in) | `json_corpus_bundle/` (JSONTestSuite) | graduation inherently gated on the parked `JSON-RFC8259` commitment (`.4` conformance gate) |
| rtl_frontend / rtl_const_expr | — | internal subset grammars — N/A-with-cause (`.1`; possible mapped SV-subset slice) |
| return_annotation / semantic_annotation / ebnf | — | PGEN-defined DSLs — N/A-with-cause, ratified by the director (`.1`) |

## Leaves

### `.1` — EXHAUSTIVE per-family corpus discovery + pinning + `Done`-claim audit (research + read-only)

- **Status: `done`** (`PGEN-CORPUS-GRAD-ALL-0002`, session #190, 2026-07-22;
  read-only — research + banked evidence, zero code change).
- **Executed as four parallel research-grounded web sweeps** (primary sources,
  ~166 searches/fetches total, counts API-verified) + the repo-side vendored
  audit. Banked: `regex_corpus_discovery.md` (18 candidates),
  `sv_svpp_corpus_discovery.md` (33), `vhdl_corpus_discovery.md` (28),
  `json_corpus_discovery.md` (24), synthesized into
  **`frozen_rosters_v1.md`** — the per-family FROZEN graduation rosters
  (vendored tier / ADD v1 tier / rejects-with-cause / N/A-with-cause) + the
  honest `Done`-claim audits. All under `docs/tasks/artifacts/corpus_grad_all/`.
- **Headline discoveries:** ispras/sv-tests (LRM-clause-keyed
  POSITIVE/NEGATIVE suite — the "LRM extraction" instrument) + ivtest's keyed
  CE/gold regressions (and `regress-vlg.list` = THE verilog_2005 corpus);
  JSONTestSuite's un-vendored `test_transform` half + the JSON_checker
  license trap; VESTS has no live upstream (ghdl's copy is canonical, 2 files
  ahead) and NO public IEEE LRM-examples project exists (VASG Packages = the
  legal analogue); UTS#18 ships no conformance corpus; the only new
  VHDL negative-case corpus is vhdl-linter's; no large open preprocessor
  torture suite exists beyond the Verilator lineage (hdlConvertor's
  LRM-page-keyed sv_pp + verilog-perl's goldens are the adds).
- **Audit verdicts:** regex `Done` = corpus-backed today (formal graduation
  statement pending); svpp `Done` = backed via vendored preprocessor cases
  (explicit slice pending); vhdl `Done` = NOT corpus-backed (campaign `.2`);
  internal DSLs (annotation/ebnf/rtl_*) = N/A-with-cause — **RATIFIED by the
  director 2026-07-22 ("If there is none, fine, we will live with it"):** the
  mandate's purpose is maximal justified confidence; an honest exhaustive
  search that finds nothing satisfies it. These N/A rulings are final for v1.
- **Acceptance Checklist (enforced)**
  - [x] **REPRODUCE / ISSUE** — the director's exhaustive-search mandate; baseline = only 4 families had any corpus mapping.
  - [x] **ROOT CAUSE (WHY + WHERE)** — N/A (research leaf; the "why" is the doctrine record).
  - [x] **FIX** — N/A (read-only).
  - [x] **ADDRESSED (verified)** — four discovery reports with primary-source citations + API-verified counts banked; rosters frozen v1 with every candidate adjudicated (ADD / reject-with-cause / N/A-with-cause).
  - [x] **NO REGRESSION** — read-only; zero code/grammar/generated change.
  - [x] **LOCKSTEP** — tree + MEMORY + CHANGES this commit; LIVE tracker note already carries the audit flags.

### `.2.0` — the `furthest_position` diagnostic is SV-ONLY: universalize it, so a cross-family corpus campaign can be triaged at all

- **Status: `done`** (`PGEN-CORPUS-GRAD-ALL-0003`, session #213, 2026-08-08).
- **Why this comes before `.2`.** The VHDL campaign's first act is to turn ~9 700 raw
  parse-fails into a *ranked defect-class worklist*. The existing instrument for exactly
  that is `stimuli/sv/cluster_rejects_valid.py`, which clusters a rejects-valid population
  **by stuck-point signature read out of `furthest_position`** (its `POS_RE` treats the
  bracket as optional). Without the bracket a VHDL cluster key degenerates to the surface
  position, and because `vhdl_file := design_unit*` that surface position is always the
  START of the failing design unit — so every one of the 9 689 failures would cluster as
  `package ID is` / `architecture ID of ID is`, which names no defect. ⇒ the campaign's
  triage tool is inert on VHDL until this lands. Prior art checked before building anything
  new (`DESIGN-PRIOR-ART`): the clusterer exists and is family-agnostic except for its
  keyword set — it needed no replacement, it needed its **input signal** to exist.
- **The instrument was over-claiming, which is why nobody noticed.** `TOOLBOX.md` §3.2 is
  titled *"Furthest-position error diagnostic (always on)"* and states *"**every**
  parse-failure error is augmented with `furthest_position`"*. Measured, that is false for
  10 of the 12 detail-parse paths over generated parsers — an instrument whose
  documentation claims coverage it does not have ([[feedback_instrument_needs_ground_truth]]
  applied to the diagnostic surface itself).
- **Scope: repo-wide, not VHDL-only.** Every family's `--parse` rejection now names the deep
  locus, so this same triage is available to `systemverilog_preprocessor`, `json`, `ebnf`,
  `rtl_*`, the annotation DSLs and `regex` without a per-family patch — the "prefer ONE
  shared mechanism over per-probe patches" direction of
  [[project_all_parsers_fully_pass_stimuli_and_external_corpora]].

- **Acceptance Checklist (enforced)**
  - [x] **REPRODUCE / ISSUE** — `./rust/target/debug/parseability_probe --parse vhdl stimuli/vhdl/subs/OsvvmLibraries/AXI4/Axi4/src/Axi4ComponentPkg.vhd` → `Error: parse_full rejected sample for grammar 'vhdl' … Parser did not consume full input at position 1651` — the augmentation `TOOLBOX.md` §3.2 calls "always on" is **absent**. The same probe on SV emits it.
  - [x] **ROOT CAUSE (WHY + WHERE)** — `grep -n 'furthest_position()' rust/src/parser_registry.rs` returns exactly **2** call sites — `1151` (`parse_with_systemverilog_detail_profile_entry`) and `1501` (`parse_with_scratch_detail_entry`) — while `grep -nE '^fn parse_with_.*_detail' rust/src/parser_registry.rs` returns **17** detail entry points, **12** of which own a parser. WHY: the augmentation was written per-site for SV (`SV-EXH-PROOF.3.3.4.b.6.2.25`) as an inline `result.map_err(|err| … parser.furthest_position() …)` block and hand-copied ONCE to `scratch`; being a copied code block rather than a shared helper, it never reached the other 10. WHERE: the `*_detail` bodies in `rust/src/parser_registry.rs`, each of which ends `…map_err(|err| err.to_string())` inside `with_rule_entry_count_dump!` and returns that string unaugmented — including SV's own `parse_with_systemverilog_detail_profile_with_library` (1183), so the gap is not even uniform *within* SV. Verified the signal itself was always available: `grep -c 'pub fn furthest_position' generated/*_parser.rs generated/ebnf.rs` = 1 for all **11** generated parsers — nothing had to be computed, only reported. The observable WHY, side by side on the same probe: SV emits `Parser did not consume full input at position 113637 [furthest_position=643297, +529660 bytes deeper than surface position]` while `--parse vhdl` emits `…at position 1651` with **no `furthest_position=` segment at all** — same binary, same flag, different family.
  - [x] **FIX** — declarative-over-engine tier does not apply (this is a reporting seam, not grammar behaviour): extract the 2 copied blocks into ONE shared helper `augment_error_with_furthest_position(err, furthest)` and call it from every detail path. Net effect is a strict superset of today's diagnostics; no parse decision changes.
  - [x] **ADDRESSED (verified)** — before→after on the reproducer: `…at position 1651` → `…at position 1651 [furthest_position=3852, +2201 bytes deeper than surface position]`. Byte 3852 is line 112, `AxiBus : view Axi4ManagerView of Axi4RecType ;` — a **VHDL-2019 mode view indication** (`view <name> of <type>`) that `grammars/vhdl.ebnf` has no rule for. The surface position 1651 is line 54, `package Axi4ComponentPkg is`, which names no defect at all: it is merely where `vhdl_file := design_unit*` gave up. **+2 201 bytes and 58 source lines of diagnostic distance recovered on one file, in one run.** Coverage before→after: `grep -nE '^fn parse_with_.*_detail'` = **17** entry points, of which 4 are pure delegating wrappers and 1 is the bootstrap path; that leaves **12 own-parser detail paths, augmented 2 → 12** (`grep -c augment_error_with_furthest_position` = 13 = 1 definition + 12 sites). Cross-family spot-check, every one showing a locus the surface position missed: `json` 0→13 (the trailing comma, surface said byte 0), `svpp` 0→6, `rtl_frontend` 0→9, `return_annotation` 0→11, `semantic_annotation` 12→14, `ebnf` 12→13, `regex` 1→4, `rtl_const_expr` 2→3. The honest exclusion is `builtin_semantic_annotation`, whose detail path is the bootstrap `UnifiedSemanticAST::parse_bootstrap` and owns no parser object — stated in the code, not silently skipped.
  - [x] **NO REGRESSION** — `bash scripts/check_doctrines.sh` GREEN (17/17 doctrines); `make -C rust SHELL=/opt/homebrew/bin/bash clippy_on_rust_change` clean (strict source lint + generated-parser `clippy` correctness stage at 0); the 4 rejection-signature/position unit tests in `rust/src/main.rs` + `stimuli_generator.rs` pass, and the duality-hunt contract's pinned `Parser did not consume full input at position #` signatures stay **byte-identical** because `normalize_rejection_signature` now strips the diagnostic decoration before digit-normalizing (a signature names the failure CLASS; after digit collapse the bracket is a constant suffix carrying zero discriminating power) — so `rust/test_data/grammar_quality/duality_hunt_gate_contract_v0.json` needed no rebaseline.
  - [x] **LOCKSTEP** — `TOOLBOX.md` §3.2 corrected (the false "always on" claim → the measured per-family truth + the stated exclusion); `docs/book/src/diagnosing-unknowns.md` + `docs/book/src/parseability-probe-debug.md` mirrored; `CHANGES.md`, `DEVELOPMENT_NOTES.md`, `MEMORY.md` updated. No LIVE-status row changes (no family's closure claim moves).

### `.2` — VHDL graduation campaign opening (the second family campaign)

- **Status: `todo` — NEXT, and unblocked by `.2.0`** — the largest measured gap (29.4%; VESTS
  answer-key adjudication first: compliant[must-parse] / non_compliant[must-reject] /
  gna expected-fail drivers). Scoped from `.1`'s frozen VHDL roster; the VHDL `Done` row is
  re-adjudicated honestly. ⛔ Run inside THIS tree — `MEMORY.md` explicitly forbids opening
  another corpus tree; delegate to an own tree only if the burn-down outgrows a leaf list.
- **The standing 29.4% is NOT a measurement of HEAD, and that is provable, not suspected.**
  `git ls-files stimuli/vhdl/characterization/` lists **only** `characterization.md` — its own
  cited raw input, `results.tsv`, **is not tracked at all**; and every one of its 13 720 rows
  carries an ABSOLUTE path rooted at a *different checkout* — a home-directory clone on the boot
  volume, i.e. off the repository volume — which also breaches the repo-root-relative-paths rule
  (reproduce with `cut -f3 stimuli/vhdl/characterization/results.tsv | head -1`; the path is not
  quoted here because a tracked live doc may not carry one). So the first act of `.2` is a re-measure on HEAD,
  not a quote — exactly the discipline
  [[project_all_parsers_fully_pass_stimuli_and_external_corpora]] demands ("the first honest act
  is to re-measure them rather than to quote them"). ⇒ `stimuli/run_external_corpus.sh` must be
  fixed to emit repo-root-relative paths before its output can be tracked or diffed.
- **First named defect class, already located by `.2.0`'s instrument:** the **VHDL-2019 mode view
  indication** (`AxiBus : view Axi4ManagerView of Axi4RecType ;`) has no rule in
  `grammars/vhdl.ebnf`. Found at `furthest_position=3852` on
  `stimuli/vhdl/subs/OsvvmLibraries/AXI4/Axi4/src/Axi4ComponentPkg.vhd`, where the surface
  position named only `package … is`. Expect it to account for a large share of the OSVVM 8.5%
  row; the clustering pass sizes it rather than assuming it.
- **Method:** re-measure → cluster with `stimuli/sv/cluster_rejects_valid.py`'s stuck-point keying
  (family-agnostic apart from its keyword set) → rank classes → one leaf per class, expected
  verdicts derived from the LRM / suite metadata only ([[feedback_corpus_expected_from_spec_not_fix]]).
- ✅ **DIRECTOR CALL ANSWERED (2026-08-08) — no longer open.** Verbatim: *"I plan to delete
  `$HOME/Documents/github/pgen` at a later time. not now. I will in fact delete the whole
  `$HOME/Documents/github/`, but not now."* ⇒ the off-volume checkout is **director-owned and
  scheduled for deletion at their discretion**; PGEN work must neither act on it nor re-raise it.
  The repo is already independent of it: `stimuli/run_external_corpus.sh` emits repo-root-relative
  paths since `.2.1`, so no PGEN artifact points there any more.
  - **Read-only pre-deletion safety audit (2026-08-08), so the future deletion is a known-safe
    operation rather than a leap:** all 10 sibling git repos under `$HOME/Documents/github/` carry
    **0 unpushed commits** and **0 stashes**, and every entry there also exists under
    `/Volumes/SSD/Documents/github/` (`comm -23` of the two listings is empty). Six checkouts are
    simply BEHIND their SSD twins. The only uncommitted content anywhere is `anvil` `.DS_Store`,
    `specforge` `.claude/settings.json`, and — in the old `pgen` copy — two SUBMODULE POINTER
    drifts (`stimuli/sv/subs/opentitan`, `stimuli/vhdl/subs/ghdl`). ⇒ **nothing of value is unique
    to that tree.** Re-run before deleting if much time passes; the audit is seconds.
  - ⚠️ One forward note, not a blocker: `rust/scripts/ci_workflow_local_gate.sh` (its
    `audit_markdown_repo_relative_paths` function) greps tracked markdown for the old
    home-directory checkout path as a literal SEARCH TERM. That is a POLICY check looking FOR the
    path, not a dependency ON it, so it keeps working after the deletion — verified by reading the
    call site rather than inferring from the grep match. (The path is not quoted here: this file is
    a live doc, and that same policy forbids it — the check flagged this very sentence on first
    write, which is a fair demonstration that it works.)
- ⚠️ **ORIGINAL ROUTING RECORD (superseded by the director call above; kept because the evidence is
  what justified escalating rather than acting):**
  a second checkout of this repository exists in the user's home directory on the BOOT volume — a
  real directory, not a symlink, on a different `df` filesystem from the repo's own volume, last
  touched 2026-07-25 — which is where the stale `results.tsv` paths point. Under
  [[project_data_locality_same_volume]] that is project data owed the copy/verify/use/delete
  treatment, but deleting a git checkout is destructive and outside this leaf's scope — it needs an
  explicit director decision and its own tracked unit. (Reproduce:
  `df -h "$HOME/Documents/github/pgen" .` — two different filesystems.)

### ROUTING EVIDENCE (for the off-volume-checkout finding routed out of `.2`)

1. **Does it reproduce OUTSIDE the family it is routed to?** It is not a parser-family finding at
   all, which is exactly why it is routed out rather than fixed here: it is a repository
   DATA-LOCALITY finding, governed by [[project_data_locality_same_volume]], and it would be
   equally true if PGEN had no VHDL grammar. Routing it *into* `.2` would have made a
   volume-hygiene decision look like a corpus decision.
2. **What was MEASURED to place it there, not what makes it plausible?** `df -h` on the two paths
   reports two different filesystems (the repo on its own multi-terabyte volume, the second
   checkout on the boot filesystem); `ls -ld` shows the second path is a real directory, not a
   symlink into the repo volume (so it is a genuine second copy, not an alias); and
   `cut -f3 …/results.tsv` shows the untracked VHDL measurement's rows point at that copy — which
   is how the finding surfaced at all.
3. **What would make this routing WRONG, and was it checked?** It would be wrong if the second
   path were a symlink to this volume (then there is no off-volume data) — checked with `ls -ld`,
   it is not; or if the second checkout were a required read-only toolchain input rather than a
   stray clone (then it is documented cross-volume access, not a breach) — NOT checked, because
   establishing that requires reading another checkout's state, which is beyond this leaf and is
   part of what the director decision must settle. That gap is stated rather than assumed away.
   ⛔ No deletion, move, or inspection of the other checkout was performed.

### `.2.1` — RE-MEASURE VHDL axis 2 on HEAD, and turn 9 689 raw fails into a RANKED defect-class worklist

- **Status: `done`** (`PGEN-CORPUS-GRAD-ALL-0004`, session #213, 2026-08-08).
- **The re-measure: HEAD is byte-for-byte the July number, and that is a finding either way.**
  `13 720` files · `pass 4 031` · `fail 9 689` · `timeout 0` · `crash 0` · **29.4 %**, and every one
  of the ten per-sub-corpus rows is identical to the `2026-07-22` report. So the standing number was
  stale *by construction* (unre-runnable, unre-run) while happening to remain true — the same shape
  as `SV-EXH-PROOF.7.4.6.19`'s replay universe. ⭐ **The re-measure took 71 seconds** (peak RSS
  270 MB). A 71-second measurement had gone 17 days and an unknown number of grammar commits
  without a re-run, because nothing asked it to — which is the mechanizable core of clause 4 of
  [[project_all_parsers_fully_pass_stimuli_and_external_corpora]], and it is now cheap enough that a
  gate is clearly the right remedy (routed there by the record, not assumed here).
- **The worklist (the deliverable):** `docs/tasks/artifacts/corpus_grad_all/vhdl_fail_clusters.md` —
  9 689 rows → **861** distinct 3-token stuck signatures, ranked, each with a resolving example path
  and its stuck source line. Produced in 26 s. Top classes with their grammar-verified cause:

  | rows | signature | example stuck line | grammar reality (`grammars/vhdl.ebnf`, 546 lines / 216 rules) |
  |---|---|---|---|
  | 387 | `until ID =` | `wait until nReset = '1' ;` | `wait_statement := kw_wait (kw_for expression)? semi` — the LRM §10.2 **sensitivity (`on`) and condition (`until`) clauses do not exist**; only the `for` timeout does |
  | 357 | `range NUM to` | `type FREQ is range 0 to integer'high units` | `type_definition` has 3 of the LRM's classes (enumeration / array / record); **no scalar range, no physical type** — `kw_units` count 0 |
  | 256 | `after NUM ID` | `Clk <= not Clk after 10 ns ;` | **`after` appears nowhere in the grammar** — the LRM §10.5.2.1 waveform element's `after` time expression is unimplemented |
  | 219 | `file of ID` | `type T_PICFILE is file of character;` | no file type definition in `type_definition` |
  | 174 | `attribute ID :` | `attribute KEEP : boolean;` | **`kw_attribute` count 0** — no attribute declaration or specification |
  | 149 | `access ID ;` | `type CALL_PATH_VECTOR_PTR is access CALL_PATH_VECTOR ;` | **`kw_access` count 0** — no access type definition |
  | 86 | `shared variable ID` | `shared variable OperationFifo : … ;` | **`kw_shared` count 0** |
  | 71 | `alias ID :` | `alias Last : std_logic is ResultParam(0) ;` | `alias_declaration` accepts ONLY the VHDL-2019 `X is Y'converse` mode-view form — the general object alias is absent |

  ⇒ the honest headline is not "the VHDL parser has bugs" but **the VHDL grammar is an explicit
  SEED SUBSET** (its own header says so: *"Initial VHDL seed grammar focused on executable frontend
  readiness"*), and `.2` is a grammar-GROWTH campaign whose order is now measured rather than guessed.
- **Instrument work (why not a new tool):** `stimuli/sv/cluster_rejects_valid.py` already implements
  the whole engine and is family-neutral apart from its keyword set, so it was **parameterized, not
  forked** — practising the lesson `.2.0` recorded. Added: a `FAMILIES` profile table (keywords +
  multi-char operators + case-folding), a `--results` raw-fail input lane for a family with no
  adjudication yet, and `--grammar`/`--profile`/`--family`. VHDL needs case-folding: it is a
  case-insensitive language, so without it `ENTITY`/`Entity`/`entity` are three clusters and none
  shows its true size. SV defaults are untouched, so the SV invocation is byte-identical.
- ⭐ **Two DEFECTS IN THE INSTRUMENT were found and fixed before its output was trusted** — an
  instrument whose illustration contradicts its own key is a confident guess
  ([[feedback_instrument_needs_ground_truth]]):
  1. **the example line could name a different construct than the signature.**
     `furthest_position` often lands on trailing whitespace/newline; the tokenizer skips newlines and
     took its first token from the NEXT line, while the excerpt was read at the raw byte. Measured:
     cluster `alias ID :` was illustrated by `constant USER_RIGHT : integer := 1 ;` and `shared
     variable ID` by a `subtype` declaration. `signature_at` now also returns the offset of the first
     token it consumed, and the excerpt is anchored there — after the fix those two clusters show
     `alias Last : std_logic is …` and `shared variable OperationFifo : …`.
  2. **the example path was a nonsense doubled path** in the raw-results lane
     (`Compliance-Tests/stimuli/vhdl/subs/Compliance-Tests/…`), because `rel` is already
     repo-root-relative there and the suite was prefixed anyway. Now one path that resolves.
- **`stimuli/run_external_corpus.sh` column 3 is now REPO-ROOT-RELATIVE.** Verified
  backward-compatible before changing it: both consumers key on the `/subs/<suite>/` infix and split
  there, which a relative path still contains. The clusterer additionally **REFUSES** an absolute row
  with the regeneration command rather than silently failing to resolve it.
- **Tracked vs not, stated (no silent caps):** the ranked worklist `.md` is tracked. The per-row
  `vhdl_fail_clusters.tsv` (1.29 MB) and `results.tsv` (1.09 MB) are NOT: `.gitignore:412` excludes
  the raw dumps under a reviewed `EXTERNAL-CORPUS.3.1` policy ("regenerable; track
  characterization.md only"), and that policy is *stronger* now than when it was written, since the
  run is 71 s from portable paths. ⛔ Reversing a reviewed ignore policy is not a side effect of a
  measurement slice. Regenerate with the two commands in this leaf.
- **Acceptance Checklist (enforced)**
  - [x] **REPRODUCE / ISSUE** — the standing 29.4 % could not be re-run: `git ls-files stimuli/vhdl/characterization/` lists only `characterization.md`, and `cut -f3 stimuli/vhdl/characterization/results.tsv | head -1` showed every row rooted at a foreign checkout.
  - [x] **ROOT CAUSE (WHY + WHERE)** — `git ls-files stimuli/vhdl/characterization/` (one file, no raw results) + the absolute column-3 emitted by `parse_one` in `stimuli/run_external_corpus.sh`, which printed `"$f"` (the absolute find result) instead of a `$ROOT`-relative path. WHY the worklist could not be built regardless: `grep -c 'furthest_position' stimuli/sv/cluster_rejects_valid.py` shows the clusterer keys on the deep locus via `furthest_position=`, which no VHDL rejection carried until `.2.0`; the surface position for `vhdl_file := design_unit*` is always the failing design unit's first byte, so all 9 689 rows would have collapsed into two classes.
  - [x] **ADDRESSED (verified)** — re-measure on HEAD: `13720 parsed — pass=4031 fail=9689 timeout=0 crash=0 (29.4% pass)` in 71 s, `results.tsv` column 3 now `stimuli/vhdl/subs/…`; clustering: `rows: 9689  clusters: 861` in 26 s, with the 8 classes above each confirmed against `grammars/vhdl.ebnf` by keyword-count (`kw_until`/`kw_on`/`kw_after`/`kw_access`/`kw_attribute`/`kw_units`/`kw_shared` all **0**). Instrument fixes verified before→after on the two named clusters.
  - [x] **NO REGRESSION** — SV lane defaults unchanged (`--grammar systemverilog --profile sv_2017`, `SV_KEYWORDS`, `SV_OPERATORS`, the manifest input path), so the SV invocation is byte-identical; no SV artifact regenerated in this slice. `bash -n stimuli/run_external_corpus.sh` and `python3 -c "ast.parse(...)"` clean; `scripts/check_doctrines.sh` GREEN (17/17); zero Rust, zero grammar, zero generated change ⇒ clippy and the cert/`shape-contract` oracles are untouched by construction.
  - [x] **LOCKSTEP** — tree + `docs/TASK_TREE.md` frontier + `TOOLBOX.md` (the clusterer documented as family-neutral, with the VHDL invocation) + `CHANGES.md` + `DEVELOPMENT_NOTES.md` + `MEMORY.md`. LIVE-status register unchanged: `vhdl` stays `Provisional (corpus pending)` — this slice measures and ranks, it fixes no grammar.

### `.2.2` — the `wait` statement grows its missing two clauses (LRM §10.2) — worklist class #1 by name, 387 rows

- **Status: `done`** (`PGEN-CORPUS-GRAD-ALL-0006`, session #213, 2026-08-08).
- **The LRM shape vs what the grammar had:**
  ```
  wait_statement ::= [label:] wait [ on sensitivity_list ] [ until condition ] [ for time_expression ] ;
  ```
  `grammars/vhdl.ebnf` carried `wait_statement := kw_wait (kw_for expression)? semi` — the **timeout
  clause only**. So every `wait on …` and `wait until …` in the corpus rejected, and `wait until` is
  the single most common *named* stuck signature in the census (387 rows).
- **The fix is a three-optional sequence**, because the LRM fixes the clause order and makes each
  clause independently optional — no choice ordering is involved, so no branch-policy question
  arises. `sensitivity_clause` reuses `target` (which already models `rec.field` / `sig(3)`), since
  an LRM `signal_name` in a sensitivity list may be selected or indexed.
- ⛔ **Deliberately OUT of scope:** the `[label:]` prefix. Labels apply to *every* sequential
  statement, not just `wait`, so folding them in here would silently make this leaf a second,
  unmeasured change. It stays a separate class.
- **`.2.0` paid off immediately on this leaf's own reproducers:** all three rejecting files report
  surface position `26` — the start of the architecture body, which names nothing — while
  `furthest_position` lands exactly on the offending statement (`111` → line 6
  `wait until nReset = '1';`, `128` → line 7 `wait on clk;`).

- **Acceptance Checklist (enforced)**
  - [x] **REPRODUCE / ISSUE** — four reproducers under `rust/target/vhdl_wait_probe/` (repo-volume scratch per the data-locality policy). With the pre-change parser: `wait_on.vhd` REJECT, `wait_until.vhd` REJECT, `wait_all_clauses.vhd` REJECT, `wait_for_only.vhd` PASS — i.e. exactly the one clause the rule implemented passed. Corpus scale: 387 rows on signature `until ID =`, example `wait until nReset = '1' ;`.
  - [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: `grammars/vhdl.ebnf` `wait_statement`, whose whole optional part was `(kw_for expression)?`; `grep -cE "^kw_(until|on) :="` returned **0** for both, so the two clause keywords had no token rule at all. WHY, tool-backed rather than read off the grammar: `./rust/target/debug/parseability_probe --parse vhdl rust/target/vhdl_wait_probe/wait_until.vhd` → `Parser did not consume full input at position 26 [furthest_position=111, +85 bytes deeper than surface position]`, and byte 111 is line 6, `wait until nReset = '1';` — the deep locus names the exact construct while the surface position names the enclosing architecture. Confirmed independently on `wait_on.vhd` (`furthest_position=128` → line 7 `wait on clk;`).
  - [x] **FIX** — fix-hierarchy tier **grammar** (the declarative tier does not apply: this is missing language, not a directive or engine behaviour; no engine change is involved). Added `wait_sensitivity_clause` / `condition_clause` / `timeout_clause` plus the `kw_on` / `kw_until` tokens, and recomposed `wait_statement` as `kw_wait wait_sensitivity_clause? condition_clause? timeout_clause? semi`. `ast_pipeline --lint-grammar` after the change: **221 rules**, `non_terminating=0 ordered_choice_shadowing=0 unreachable_rules=0 undefined_references=0 nullable_repetition=0` — all clean.

- ⭐⭐ **THE FIRST VERSION OF THIS FIX WAS WRONG, AND THE CHEAP CHECKS ALL PASSED IT.** It named the
  new rule `sensitivity_clause` — a name the **process** statement already owns 70 lines earlier
  (`( a, b )`). Repeating a rule header within one file is a DELIBERATE PGEN idiom: the clauses merge
  into ALTERNATIVES of one rule (`LANG-CAPABILITY-AUDIT.9` made only CROSS-FILE collisions a hard
  error, precisely to keep the within-file idiom legal). ⇒ **the frontend behaved exactly as
  designed; the hazard is the author's**, because in a 546-line grammar an accidental collision is
  indistinguishable from an intended extra alternative.
  - **What it would have shipped:** over-acceptance in BOTH directions — `wait (a, b);` accepted as a
    wait statement AND `process on a, b` accepted as a process header — two LRM violations from one
    name clash, in a repo whose doctrine treats over-acceptance as a defect
    ([[feedback_sv_strict_lrm_compliance_default]]).
  - **What did NOT catch it:** the four reproducers (all flipped REJECT→PASS), `--lint-grammar`
    (0 errors — correctly, the merge is legal), and certificate coverage (`fully_certified`, every
    branch witnessed — the merged branch was witnessed *because it was real*).
  - **What DID catch it:** `ast_shape_contract`'s declared-annotation crosscheck, where PGEN's two
    inventory paths disagreed — the pipeline-emit artifact reported `sensitivity_clause` branch **1**,
    the frontend-JSON raw_ast walk reported branch **0**. The emitted inventory then showed one rule
    carrying two branches (`{list: $2}` and `[$2, $3::2*]`) that no single grammar site declares.
  - ⭐ **The arithmetic fingerprint was visible earlier and was read past:** rule count went
    **216 → 220** for **five** added definitions. After the rename it reads **221**, and
    `grep -oE '^[a-z_]+ :=' grammars/vhdl.ebnf | sort | uniq -d` is **empty** — no other collision in
    the grammar.
  - ⛔ **And the pass count LIED in the reassuring direction:** the buggy merged grammar scored
    **4 086** corpus passes, the correct one **4 082**. Those 4 extra passes were WRONG passes. *A
    rising pass-rate is not evidence of correctness* — which is exactly why the negative axis below
    is part of this leaf and not an afterthought.

  - [x] **ADDRESSED (verified)** — four axes, all measured:
    1. **REJECT→PASS** on the reproducers: `wait_on` / `wait_until` / `wait_all_clauses` REJECT→PASS, `wait_for_only` PASS→PASS (unchanged).
    2. **The class is GONE from the census, not merely smaller.** Re-clustered the fresh results: the target signature `until ID =` goes **387 → 0**, and *every* `until*`/`on*` class collapses with it (`until ID (` 31→0, `on ID (` 5→0, `until ( ID` 8→1, `on ID ;` 16→2) — ~464 → 3 rows total.
    3. **Corpus aggregate: pass 4 031 → 4 082** (fail 9 689 → 9 638; 29.4 % → 29.8 %), 13 720 files in 71 s. ⚠️ Stated honestly: **+51 passes against a 387-row class is the EXPECTED burn-down shape**, not a shortfall — a file fails at its FIRST gap, so most of those 387 files now fail DEEPER at their next one. Proven, not asserted: the classes that GREW are downstream constructs — `for ID :` 110→**338** (+228), `downto NUM =>` 67→101, `alias ID :` 71→83.
    4. **The NEGATIVE axis is right too.** The 3 residual `wait`-clause rows are all VESTS `vhdl-93/billowitch/non_compliant/analyzer_failure/` files — `wait until (j = 1) on i;`, `wait for 60 ns on i;`, `wait for 60 ns until (k = 1);` — i.e. clauses in the WRONG LRM order, which the three-optional sequence correctly REFUSES. The corpus's own answer-key directory naming confirms these rejections independently. Rule-isolated with `--entry-rule wait_statement` (⚠️ which also routes to the protocol graph — TOOLBOX 2.1): `wait (clk);` REJECTs at position 5 (`No match for regex pattern ';'`), while `wait on clk;` / `wait until c = 1;` / `wait;` PASS — so the merge-induced over-acceptance is provably gone. Whole-file `wait (clk);` still parses, but `--parse-dump-ast-pretty` shows it realizing as `{kind: "procedure_call"}`, i.e. the PRE-EXISTING "`identifier` does not exclude VHDL reserved words" class — routed below, not introduced here.
  - [x] **NO REGRESSION** — certificate coverage `vhdl` at **seeds 0/7/42**: `total=221 proof=0 witness=221 UNKNOWN=0 fully_certified=true (sample_parse_failures=0, proof_reverify_failures=0)` — every one of the 5 added rules is WITNESSED, and `spf=0` holds, so generator⟷parser duality is intact on the new language. `make clippy_on_rust_change` **exit 0** (strict source lint + the generated-parser `clippy::correctness` stage at 0 findings, peak RSS 8.5 GB). `ast_shape_contract` gate **18 passed / 0 failed** after regenerating the pinned inventory. `scripts/check_doctrines.sh` GREEN (17/17). Other grammars untouched: only `grammars/vhdl.ebnf` changed, and the regenerated artifacts are `vhdl_*` plus the bootstrap annotation pair that `focus_vhdl` always rebuilds.
  - [x] **LOCKSTEP** — tree + `docs/TASK_TREE.md` frontier + the regenerated worklist artifacts (`vhdl_fail_clusters.md`/`.tsv`) + `stimuli/vhdl/characterization/characterization.md` + `CHANGES.md` + `DEVELOPMENT_NOTES.md` + `MEMORY.md` + the pinned `rust/test_data/ast_shape_contract/vhdl_v1.json`. LIVE-status register **unchanged**: `vhdl` stays `Provisional (corpus pending)` — 29.8 % is not a status change, and `Done` is first-tier only ([[feedback_done_bar_is_first_tier_only]]).

- ⚠️ **ROUTED OUT of this leaf (measured here, owned elsewhere):** `identifier := trivia /[A-Za-z][A-Za-z0-9_]*/` in `grammars/vhdl.ebnf` does **not exclude VHDL reserved words**, so a reserved word is parseable as a plain identifier — measured: `wait (clk);` parses whole-file as `{kind: "procedure_call"}` with `wait` as the procedure name. That is a systemic OVER-ACCEPTANCE class, and it also means some corpus "passes" may pass for the wrong reason, which bears directly on how axis-2 numbers should be read. Pre-existing, not introduced or worsened here; needs its own leaf with an LRM reserved-word list.

### ROUTING EVIDENCE (for the reserved-word over-acceptance routed out of `.2.2`)

1. **Does it reproduce OUTSIDE the class it is routed away from?** Yes, and that is the point: it is
   independent of `wait`. `identifier` is referenced by `selected_name`, `identifier_list`,
   `procedure_call_statement` and ~40 other rules, so ANY reserved word can stand in for an
   identifier anywhere the grammar expects one. Fixing it inside a `wait` leaf would have addressed
   one symptom of a grammar-wide rule.
2. **What was MEASURED to place it there, not what makes it plausible?**
   `parseability_probe --parse-dump-ast-pretty vhdl …/neg_wait_paren.vhd` realizes the construct as
   `{kind: "procedure_call"}` — so the acceptance is `procedure_call_statement` matching `wait` via
   `identifier`, NOT `wait_statement` being permissive; and `--entry-rule wait_statement` on the same
   text REJECTs, which separates the two candidate causes decisively.
3. **What would make this routing WRONG, and was it checked?** It would be wrong if `wait_statement`
   itself were the acceptor (then it IS this leaf's defect) — checked by the entry-rule isolation
   above, it is not. It would also be wrong if the reserved-word leak were introduced by this change
   — checked: `identifier` is untouched by this leaf, and the accepting rule
   (`procedure_call_statement`) predates it. ⛔ NOT checked: how many of the 4 082 corpus passes
   depend on the leak. That is the measurement the owning leaf must open with, and it is stated
   rather than guessed at here.

### `.2.3` — the signal-assignment RHS becomes a WAVEFORM (LRM §10.5.2.1) — worklist class, 362 rows

- **Status: `done`** (`PGEN-CORPUS-GRAD-ALL-0007`, session #213, 2026-08-08). **The single largest
  win of the campaign so far: corpus pass 4 082 → 4 335 (29.8 % → 31.6 %).**
- **The LRM shape vs what the grammar had:**
  ```
  waveform         ::= waveform_element { , waveform_element } | unaffected
  waveform_element ::= value_expression [ after time_expression ] | null [ after time_expression ]
  ```
  `signal_assignment_rhs` was a bare `expression`, so **`after` appeared nowhere in the grammar**
  and neither did comma-separated waveform elements. Scale measured across ALL `after` signatures,
  not just the top one: **362 rows** (`awk` over `vhdl_fail_clusters.tsv`).
- **Scope decided BY MEASUREMENT, then stated:** `unaffected` measures **0** rows and is implemented
  anyway, because it is the other half of the same `waveform` production and a rule that silently
  omits half its LRM definition is the quiet subsetting this campaign exists to remove.
  `delay_mechanism` (`transport` / `[reject t] inertial`) measures **8** rows and is deliberately
  NOT in scope — it belongs to the assignment statement, not to `waveform`, so it gets its own leaf.
- ⛔ **The `null` branch is ordered FIRST, and that ordering is load-bearing.** Because `identifier`
  does not exclude VHDL reserved words (the class routed out of `.2.2`), `expression → primary →
  selected_name` would match `null` as a plain name, leaving the reserved-word branch DEAD — which
  certificate coverage would then report as an unwitnessed rule, breaking `fully_certified`. So the
  routed-but-unfixed over-acceptance class has a *design consequence here*, not merely a note.
- **Closing checks from `.2.2` applied up front, not after the fact:** the four new names were
  confirmed free before defining them, and the rule count moved **221 → 225** for exactly 4 added
  definitions, with `grep -oE '^[a-z_]+ :=' | sort | uniq -d` empty.

- **Acceptance Checklist (enforced)**
  - [x] **REPRODUCE / ISSUE** — six reproducers under `rust/target/vhdl_wave_probe/` (repo-volume scratch). With the pre-change parser: `after_simple` (`Clk <= not Clk after 10 ns;`) REJECT, `waveform_multi` (`s <= '0', '1' after 5 ns, '0' after 10 ns;`) REJECT, `null_wave` (`s <= null after 5 ns;`) REJECT, `plain_assign` PASS, `neg_after_bare` (`s <= '1' after;`) REJECT (must STAY rejected). ⚠️ `unaffected` PASSED before the fix — but only via the reserved-word leak, parsing as a plain identifier, i.e. accepted for the wrong reason.
  - [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: `grammars/vhdl.ebnf` `signal_assignment_rhs`, defined as `expression (kw_when …)?`; `grep -c "^kw_after :=" grammars/vhdl.ebnf` = **0**, so the `after` keyword had no token rule at all. WHY, tool-backed: all three rejects report a surface position of `26` (the architecture body start — uninformative) while `furthest_position` lands exactly on the offending statement — `after_simple` `[furthest_position=109, +83 bytes deeper than surface position]` → line 6 `Clk <= not Clk after 10 ns;`; `waveform_multi` `furthest_position=103` → line 6 `s <= '0', '1' after 5 ns, '0' after 10 ns;`; `null_wave` `furthest_position=104` → line 6 `s <= null after 5 ns;`. Three constructs, one production.
  - [x] **FIX** — fix-hierarchy tier **grammar** (missing language; no engine or directive change). `signal_assignment_rhs` now takes `waveform` on every arm including the conditional `else` arms; added `waveform`, `waveform_element` and the `kw_after` / `kw_unaffected` tokens. `--lint-grammar` after: **225 rules**, `non_terminating=0 ordered_choice_shadowing=0 unreachable_rules=0 undefined_references=0 nullable_repetition=0`.

- ⭐⭐ **A SECOND DEAD BRANCH, AND ONLY THE AST SHAPE COULD SEE IT.** The first version ordered
  `waveform := waveform_element (comma …)* | kw_unaffected`. Because `identifier` does not exclude
  reserved words, `expression → primary → selected_name` matched `unaffected` as a NAME, so the
  `kw_unaffected` branch never fired. ⛔ **`s <= unaffected;` PASSED both before and after the change
  — for the wrong reason both times** — so REJECT→PASS could not distinguish them;
  `--parse-dump-ast-pretty` realized `{kind: "function_call", name: "unaffected"}` where the LRM
  requires the null-ish waveform. After reordering `kw_unaffected` first the same input realizes
  `{kind: "unaffected"}` and `function_call` is **absent from the AST entirely**.
  - `--lint-grammar` reported `ordered_choice_shadowing=0` **both before and after** the reorder, so
    it did not flag the dead branch. Stated as measured, not as a defect claim: the check plausibly
    models syntactic prefix shadowing rather than overlap reached through a chain of rules.
  - ⇒ **the generalized rule, now written into the grammar:** wherever a reserved-word branch
    competes with a permissive `expression` branch, the reserved word goes FIRST — **at every level
    where the competition exists**, not just the innermost. This leaf had the guard on
    `waveform_element` (`null`) and still missed it one level up on `waveform` (`unaffected`).
  - This is a *design consequence* of the over-acceptance class routed out of `.2.2`, and the second
    time it has bitten in two leaves — evidence that the routed leaf is worth prioritizing.

  - [x] **ADDRESSED (verified)** — five axes:
    1. **REJECT→PASS**: `after_simple`, `waveform_multi`, `null_wave` REJECT→PASS; `plain_assign` PASS→PASS; `neg_after_bare` (`s <= '1' after;`) REJECT→REJECT (the incomplete clause stays refused).
    2. **SHAPE, not just verdict**: `s <= unaffected;` moves from `{kind: "function_call", name: "unaffected"}` to `{kind: "unaffected"}`, with `function_call` absent from the AST — the only axis on which this change is visible at all.
    3. **The class is gone from the census**: all `after` signatures **362 → 29** (`after NUM ID` 265→0, `after ID ;` 38→0, `after ID /` 10→0, `after ID *` 9→0, `after ID ,` 6→0).
    4. ⭐ **The residual CONFIRMS the declared scope boundary**: of the 29 remaining `after` rows, essentially all are `transport` (`S1 <= transport '1' after 5 ns;`) — i.e. the `delay_mechanism` production this leaf explicitly deferred. The scope statement is not a promise, it is visible in the data.
    5. **Corpus aggregate: pass 4 082 → 4 335** (fail 9 638 → 9 385; 29.8 % → **31.6 %**), 13 720 files in 71 s — the largest single-leaf movement of the campaign. Files that moved deeper land on the already-ranked next classes (`for ID :` 338→359, `( ID )` 169→177).
  - [x] **NO REGRESSION** — certificate coverage `vhdl` at **seeds 0/7/42**: `total=225 proof=0 witness=225 UNKNOWN=0 fully_certified=true (sample_parse_failures=0, proof_reverify_failures=0)`; all 4 added rules witnessed — which is also the independent confirmation that neither reserved-word branch is dead, since a dead branch's rule would show up unwitnessed. `make clippy_on_rust_change` **exit 0**. `ast_shape_contract` **18 passed / 0 failed** after regenerating the pinned inventory (+4 annotations, 0 removed, 0 changed). `scripts/check_doctrines.sh` GREEN (17/17). Only `grammars/vhdl.ebnf` changed; no other grammar touched.
  - [x] **LOCKSTEP** — tree + `docs/TASK_TREE.md` + regenerated worklist artifacts + `stimuli/vhdl/characterization/characterization.md` + `CHANGES.md` + `DEVELOPMENT_NOTES.md` + `MEMORY.md` + the pinned `rust/test_data/ast_shape_contract/vhdl_v1.json`. LIVE-status register **unchanged**: `vhdl` stays `Provisional (corpus pending)` — 31.6 % is not a status change ([[feedback_done_bar_is_first_tier_only]]).

- ⚠️ **NEXT MICRO-CLASS, named by this leaf's own residual:** `delay_mechanism` — `transport` /
  `[reject time_expression] inertial` (LRM §10.5.2.1), ~25 rows and rising as files move deeper.
  Small and self-contained; a natural `.2.4` companion to this one.

### ⛔ `.2.4` — the whole syntax of IEEE 1076-2019, in one release

- **Status: `in-progress`** (opened 2026-12-17, `PGEN-CORPUS-GRAD-ALL-0010`; documents, no parser byte yet). It replaces the plan "one leaf for each class of failures"; the delay mechanism, which `.2.3` set aside for a leaf of this number, is part of it.
- **Read 2026-12-17.** 253 short texts were written from the numbered clauses 3 to 15, each with the verdict that its clause gives, and put to the released parser `1.0.10`: 96 are valid and **84 of them are refused**; 157 are invalid and **34 of them are
  accepted**. A text can hold a dozen constructs and one unread construct refuses it whole, so this says how many parts of the language are missing, not how many files fail. Over the corpus the same release reads 4,393 of 13,720 files.

  **One construct at a time gives the measure**, read the same evening: of 203 texts with one construct each, the release refuses **106** and the candidate none. The first list published here, made from the long texts, named a part of them. It missed that the release reads no integer type, no type in a
  package body, no subprogram body that ends with `end;`, no shift operator and no instance `entity work.e(rtl)`. The whole list, with an example and the clause of each, is the table *What release 1.0.10 does not read* of the contract, which the VHDL book shows too.

  | The release accepts, invalid | Clause |
  | --- | --- |
  | a reserved word as a name (`signal entity : bit;`), `a_`, `a__b` | 15.4, 15.10 |
  | `1#0#`, `17#0#`, `16 #F#`, `X"F_"` | 15.5.3, 15.8 |
  | `a and b or c`, `a nand b nand c`, `not not a`, `(1 \| others => a)` | 9.1, 9.3.3 |
  | `library ieee;` as a whole file, `use ieee;`, `;;`, ports in front of generics | 3.2, 13.1, 13.4 |
  | a generate statement without a label, a configuration without a block, a signal in a package body | 3.4, 4.8, 11.8 |
  | `a(1 to 2, 3 to 4)`, `f(a => 1, 2)`, an element or an alternative after `others` | 6.5.7.1, 8.5, 9.3.3.1, 10.9 |

- **A verdict does not see a tree.** Reading the pages of the new book showed a fault that every text had passed: the last element `others` of an aggregate stood in an array of its own. The trees of the valid texts are read by a second check since: no list that holds both nodes and lists, no `null`, the same fields for the same construct.
- **Root cause.** The grammar was a seed, as its first lines say, and grew by the failures of the corpus. Nobody had put the standard's productions beside it one by one, so what no corpus file reaches first stayed unseen, and what is accepted wrongly no corpus count shows: `.2.2` had
  seen the reserved words and routed them out, and no leaf took them.
- **Decided.** One candidate holds every production of clauses 3 to 11, 13 and 15, and goes out as one release with one new tree (AST-dump schema `5`; written `4` until 2026-12-23, when `4` went to VHDL `1.0.12`: `ENGINE-UNIVERSAL-SERVICES.189` repairs `sign`, and `exit` gets the fields `loop_label` and `condition` this candidate already has, so its release keeps their names. Their values still move with it: in `1.0.12` a label is the raw token `[[], "l"]`, as every VHDL identifier is, and this candidate's `identifier` gives the text). A release for each class would move the tree a dozen times under Nexsim, which reads it. The numbered clause counts; Annex C is informative, and
  it differs from the clauses in three productions, read one by one.
- **Not in it, and said so in the contract:** PSL (clause 11 refers to IEEE 1850, whose text is not in the repository); the tool directives of 15.11, which are refused and not skipped, until a leaf of their own; the editions before 2019; and the rules that syntax does not hold, such as a repeated name at an `end` or the digits of a base.
- **Not checked by it, because the text of one construct does not decide it:** that an `exit` stands in a loop, a `wait` in no function, a `return` in a subprogram, and everything that needs a declaration.
- **A flaw of the standard, read and decided.** 10.8 defines `sequential_statement_body`, declarations and a `begin` in the body of an `if`, and no production uses it; Annex C does not have it. So `if a then variable v : t; begin … end if;` has no derivation and is refused. The sequential
  block of 10.15 does the same work.
- **State.** Candidate grammar of 512 rules, read by the interpreter only, nothing compiled: every one of the 253 texts has the standard's verdict (259 texts since, with the aliases of 6.6). Over the corpus an earlier state of it read **12,526 of 13,720 files**. 115 files that the release accepts were refused, and each was read: 80 use a
  reserved word as the name of a unit and 16 hold another marked error, all in the suite's own list of error tests; 7 use a word that a later edition reserved (`context`, `default`, `parameter`); 4 are marked as errors by the suites of GHDL and NVC; 4 are empty; and 4 write a comparison or an `or` as a
  choice, where the standard wants a simple expression and two tools are lenient. Then the 983 error tests of VESTS that it accepted were read too, and gave the last rules of the second table. The corpus is read again before the release.
  It stands in `rust/target/routed_in_5/g24/vhdl/` (ignored storage: `head.ebnf`, `body.ebnf`, `make.py`, `texts.txt`), as do the pages of the new book. The texts become the table of `DONE-BAR.5l` for VHDL.
- **Rehearsed 2026-12-17, nothing compiled** (`PGEN-CORPUS-GRAD-ALL-0012`). `land/fresh.sh` in that folder makes a fresh clone and lands the release there with `land/apply.py`: the grammar, the family's published identity, the two lists of texts with the tests that read them, the Rust examples of the book, the book, the contract and the manifest of shapes. The generator writes the parser from the
  candidate: 26.6 MB of Rust with 806 return annotations, where `1.0.10` has 8.2 MB with 263. The book builds. Two things came out that the interpreter does not show: the generator refused the rule names `match_equal` and five like it (`ENGINE-UNIVERSAL-SERVICES.166`), so they are called `matching_…`; and a level of parentheses opens more rules than before, so
  the nesting depth of the built parser is read beside `1.0.10` before the release.
- **The corpus, read again 2026-12-17** with the rules that the texts of the standard gave (before the repairs of the aliases and of the signed bit strings, which accept more): **12,473 of 13,720 files** are read, 53 fewer than before those rules, and 123 that the release accepts are refused. Each of the 53 was read. 27 stand in VESTS' own list of error tests. 26 others break a rule that the clause states:
  a constant without a value outside a package (6.4.2.2; four files of VESTS' `clifton-labs` among them, which the suite calls compliant), a configuration specification without an entity aspect (7.3.2.1), `bus` at a formal signal parameter (4.2.2.3), a positional element behind a named one, a parameter of mode `inout` in a pure function, a `force` whose target is an aggregate, a `protected body` in a package
  declaration (4.7), and so on. **One is stricter than a tool:** `((a, b, c), d) := r;`, in two files of NVC's own tests that NVC accepts. 10.6.2.1 says that "the expression in each element association of the aggregate shall be a locally static name", and an aggregate is none; 10.5.2.1 says the same of signals. The standard is followed, and the contract names the form. The built parser reads the whole
  corpus once more before the release.
- **Owed right after CI mirror run 21:** the ledger entries `VHDL-0011` onward, together with the family's label. `vhdl_parser_family_status_gate` computes the label from the open entries and fails when the register says another, and the running mirror reads both.
- **Done when.** (1) The grammar is in `grammars/vhdl.ebnf` and every rule is certified. (2) Every text has the standard's verdict in the built parser, as a table the status gate runs. (3) Each corpus file it refuses is read and has its reason. (4) The contract, the manifest of shapes and the
  VHDL book describe the new tree, and every example of the book is run. (5) The speed is read beside `1.0.10`. (6) Nexsim has the list of what moved.
- **Schedule.** The next release of the VHDL family, after the mirror and the push it guards.
- **Tier.** GRAMMAR.

### `.3` — Per-family graduation-gate wiring (code; per-family leaves)

- **Status: `todo`** — each family's `Done` computation gains its
  corpus-graduation criterion (the SV `.5` pattern generalized: deterministic
  gate over pinned corpus commits; family-status gates / LIVE-row oracles).

### `.4` — Lockstep

- **Status: `todo`** — LIVE tracker per-row re-adjudication from the audits,
  books (top-level corpus doctrine chapter + per-parser books), integration
  contracts.

## Delegations (owned elsewhere, tracked here)

- SV → `SV-CORPUS-GRAD` (active; axis 2 of the SV `Done` bar).
- JSON → `JSON-RFC8259` (parked; director-gated).
- The non-corpus REJECTS-VALID instruments → `REJECTS-VALID-DEFENSE` (parked).

### A peer's manifest of candidate suites (2026-12-07, `PGEN-CORPUS-GRAD-ALL-0009`) — recorded, nothing vendored

- **What it is.** Another project's session on this host (chipdoc) holds HDL material and offered it. Asked what helps, PGEN
  answered: a manifest and no files (per suite the URL, the pinned commit, the licence, the sparse path, file counts by
  extension, how the answer key is written); PGEN vendors by its own convention, a pinned sparse submodule. The manifest is
  `../../livework/hdl-corpus/WANTED.md`, in that project's directory and read-only from here (92 lines when read on
  2026-12-07). By its own statement nothing it lists was downloaded: each row was checked by `git ls-remote` and by the tree
  listing of a clone without file contents.
- **What it lists.** A. VHDL, ten suites: vhdl-linter (keyed diagnostics), vhdl-style-guide (per-rule fixtures), I99T, GRLIB,
  surf, microwatt, open-logic, vhdl-ideas, general-cores, the IEEE VASG packages. B. The SystemVerilog preprocessor, two
  suites with gold outputs: hdlConvertor's `tests/sv_pp` and verilog-perl's preprocessor tests. C. Verilog-2005: OSS-CVC,
  conditional on a licence read nobody has done, and ispras/hdl-benchmarks, which also holds 112 PSL files. D. Real designs:
  CVA6, and OpenCores as conditional (a branch per core defeats a pin). E. JSON: JSONTestSuite's `test_transform`, jansson,
  nativejson-benchmark and the JSON5 tests.
- **What PGEN told it**, from this tree's discovery records: which submodules are held, that the frozen roster's ADD v1
  lists are not vendored, the licence rule (a suite is usable as pinned parser test input, GPL and LGPL accepted on that
  basis and flagged, vendor simulation libraries excluded), why the roster rejected yosys-tests, and where the keyed tests
  are thin. By the local SystemVerilog characterization page (a generated page, last derived 2026-08-08): 9 keyed negatives
  in the whole 1800 family and none for Verilog 1364-2005. A suite whose rejects cite the clause they break is therefore
  worth more than a volume of positives.
- **Status.** Nothing is vendored and no roster moves. The manifest is input for the next family campaign that opens an ADD
  list, and for `.1`'s roster. Each licence it marks *verify* is unread. Owner: `.1`.

## Acceptance Criteria (tree)

1. Every family has a FROZEN, exhaustively-researched, pinned graduation roster
   (or a tracked N/A-with-cause adjudication).
2. Every family's `Done` claim is either backed by a green graduation gate over
   its roster or honestly re-adjudicated (no silent demotions, no gamed passes).
3. Gates are standing, deterministic, wired into each family's `Done`
   computation; full lockstep.
