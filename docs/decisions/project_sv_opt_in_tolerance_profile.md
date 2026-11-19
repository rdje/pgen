---
name: project-sv-opt-in-tolerance-profile
description: >-
  "DIRECTOR DECISION (2026-10-02) — the SystemVerilog release carries an OPT-IN tolerance profile for the four
  simulator-tolerated spellings (foreach over a selected array, solve-before inside a foreach constraint, a
  dotted name as a cross item, a lifetime in a method prototype). The default profiles sv_2017 / sv_2023 stay
  strict-LRM and keep rejecting them. ADDENDUM 2026-10-05: a FIFTH member, a hierarchical name of three or more
  parts inside binsof(...), admitted by a call the director delegated (release 1.0.250, SV-CORPUS-GRAD.45).
  ADDENDUM 2026-10-26: a SIXTH member by a second delegated call — a `define's formal argument list continued
  over physical lines, in the PREPROCESSOR grammar's tolerant profile (ships with svpp release 1.0.10,
  SV-CORPUS-GRAD.13c.2v.22; the backslash-continued list and the split directives NOT admitted)."
id: project-sv-opt-in-tolerance-profile
topic: sv-language
title: "The SV release carries an opt-in tolerance profile; the default profiles stay strict"
date: 2026-10-02
evidence: "docs/tasks/SV-CORPUS-GRAD.md leaf .41 (PGEN-SV-CORPUS-GRAD-0427): DIALECT-CONSTRUCTS: scanned=16336 | prototype_lifetime: files=2 statements=3 | cross_dotted: files=3 statements=19 | foreach_selected: files=21 statements=71 | solve_in_foreach: files=5 statements=14; seven OpenTitan package files reject at one of the four under both readings of the pipeline lane; ADJUDICATION-REPROS listed=898 failures=0 with the four spellings pinned REJECT on sv_2017 and sv_2023"
reverify: "python3 docs/tasks/artifacts/sv_corpus_grad/dialect_constructs/scan.py   # the four spellings' corpus counts; and: python3 stimuli/sv/run_adjudication_repros.py   # the pins: REJECT under sv_2017 / sv_2023"
answers:
  - "does PGEN accept foreach (a[i][j]) or a lifetime in a method prototype"
  - "is there a tolerant or relaxed SystemVerilog profile, and is it the default"
  - "why does the SV parser reject code that VCS, Xcelium and Questa accept"
  - "who decided that dialect tolerance is opt-in and which spellings does it cover"
  - "how does a spelling join the tolerance profile"
  - "does the tolerant profile accept binsof of a hierarchical name, and who decided it"
  - "is a sized literal with a leading-zero size (01'b0) a tolerance or an edition difference"
tags: [systemverilog, profiles, tolerance, strict-lrm, director-decision, opentitan]
status: current
metadata:
  node_type: memory
  type: project
  director_directive: true
  created: 2026-10-02
  owning_tree: SV-CORPUS-GRAD
  owning_leaf: SV-CORPUS-GRAD.43
  bounded_by: feedback_sv_strict_lrm_compliance_default
---

**⛔ DIRECTOR DECISION (2026-10-02), verbatim:**

> About "One decision for you, not blocking - Whether the release should carry an opt-in tolerance profile
> for the four simulator-tolerated spellings. OpenTitan writes them in 24 files, and seven packages stay
> rejected without it.", looks like we should carry an opt-in tolerance profile, so, let's go for it.

**Context.** `SV-CORPUS-GRAD.41` asked the LRM text about every construct at which an OpenTitan DV package
rejects under both the `sv_2017` and the `sv_2023` reading of the pipeline lane. Four spellings are tool
tolerances: the commercial simulators accept them, neither IEEE 1800-2017 nor 1800-2023 derives them, and
the clause text speaks against each (§12.7.3, A.1.10, §19.6, §8.24). They were pinned `REJECT` and the
question of an opt-in layer was surfaced. [[feedback_sv_strict_lrm_compliance_default]] had left that door
open in its own words: *"Dialect tolerance may be ADDED later as an opt-in layer if a real need appears."*
The director judged the need real.

**Decision.** The SystemVerilog parser ships an opt-in tolerance profile that accepts the four spellings.
The default profiles are unchanged: `sv_2017` and `sv_2023` stay strict and keep rejecting all four.

**What the decision fixes, and what it leaves to execution.**

- FIXED by the director: the layer exists; it is OPT-IN; its scope is the four spellings of `.41`.
- Chosen in execution (`SV-CORPUS-GRAD.43`, revisable without re-opening this decision):
  - **One profile, named `sv_2023_tolerant`, built on `sv_2023`.** The newer edition is a measured superset
    of the older (`2017_only_pass = 0` over 16 336 files, on the raw lanes and through the pipeline), and a
    consumer asking for simulator-like acceptance wants the 2023 constructs too. The name carries its base
    so a second tolerant profile can be added without renaming this one.
  - **The existing `@profiles` directive carries it** — the first rung of the neutrality ladder: no engine
    byte. Every rule live under `sv_2023` is also listed for `sv_2023_tolerant`, and a check holds that
    invariant so the tolerant profile can never silently lose a strict construct. A profile-inheritance
    directive is the named alternative, not built: it would be an engine service with one customer.
  - **The four pins keep their `REJECT` rows on `sv_2017` and `sv_2023` and gain `ACCEPT` rows on
    `sv_2023_tolerant`.** A spelling the strict profiles start accepting still turns a pin red.

**Consequences.**

- The membership of the tolerant profile is a CLOSED LIST. A spelling joins it only with a ruling of the
  `.41` kind — its LRM text read, its corpus count, a reproducer pair — never because a file failed to parse.
- "Tolerant" is not "lenient": the profile accepts exactly `sv_2023` plus the listed spellings. Everything
  the strict profiles reject for another reason is rejected here too.
- The primary reading of the corpus and of the pipeline lane stays `sv_2017`; the verdict-coverage tuple is
  not redefined by this decision. The tolerant profile gets its own reading and its own census.
- Users see it in the SV parser book: the profile list, the four spellings with the rewrite the standard
  offers, and the statement that the default is strict.

## Addendum 2026-10-05 — a fifth member, by a delegated call: a hierarchical name inside `binsof(…)`

**⛔ DIRECTOR DELEGATION (2026-10-05), verbatim:**

> This call "The binsof(a.b.c) admission from the earlier slice is still your call and still not blocking."
> is yours to make but better be sota, signoff and production-grade.

**The call, made in execution (`SV-CORPUS-GRAD.45`): ADMIT.** A hierarchical name of three or more parts as
the operand of `binsof(…)` joins the closed list as its fifth member, under its own release and the full
ceremony. The ruling the list requires is on file (`SV-CORPUS-GRAD.44`: §19.6.1's text in both editions, the
corpus count, the reproducer pair).

**Why admit, measured.**

- **It is the REFERENCE form of the third member.** Every OpenTitan statement that writes it — all 8 — names
  a dotted cross item of its OWN cross (`sysrst_ctrl_in_out_inverted_vseq.sv:58-69`,
  `core_ibex_fcov_if.sv:686-689`, `core_ibex_pmp_fcov_if.sv:704-725`). A select expression has no other way
  to name an implicitly covered cross item: `binsof` takes the item's name. A profile that admits the
  declaration and rejects its only reference is not closed under its own construct.
- **The boundary it leaves today is an accident of token shape.** A TWO-part name inside `binsof` is
  syntactically `cover_point . bin` and parses on every profile; a THREE-part name does not. OpenTitan writes
  both on adjacent lines of ONE select expression (`core_ibex_pmp_fcov_if.sv:711-712`:
  `binsof(cs_registers_i.mstatus_q.mpp)` rejected, `binsof(cs_registers_i.priv_mode_id_o)` accepted). A
  boundary nobody chose is not one a release should publish.

**What "sota, signoff and production-grade" binds the admission to** — each a check, not a sentence:

1. **The boundary is the NAME and nothing else**: a `hierarchical_identifier` of three or more parts, the
   node the tolerated cross item already carries. An expression, a trailing select, a call inside `binsof`
   stay rejected under the tolerant profile, each a reproducer pin.
2. **The strict profiles move on no instrument**: zero movers on the three raw lanes, `ast_moved=0` on the
   AST identity sweeps, parse cost flat (the alternative is ONE gated rule, asked for nothing where the gate
   is off — `.43`'s lesson).
3. **Its own AST kind** (`tolerated_hierarchical`, the cross item's shape), and a two-part name keeps the
   standard `cover_point` reading under the tolerant profile, pinned by arm.
4. **Two-sided pins**: `.44`'s invalid pin keeps `sv_2017` / `sv_2023`; its byte twin is `tolerated` on the
   tolerant profile; the superset sweep and doctrine `SV-TOLERANT-PROFILE-SUPERSET` hold the rest.
5. **The full release ceremony and the tolerant reading re-run**, the prediction stated BEFORE the
   measurement — `sysrst_ctrl_env_pkg` and the two ibex coverage interfaces are expected to clear this
   construct; a further barrier behind it is reported, not hidden (`.43` predicted seven packages and
   measured six).
6. **The books, the contract and this record's list change in the same commit** ("four" becomes "five").

**Pre-screened in scratch before any tracked grammar byte moved** (2026-10-05, the interpreter on a scratch
grammar, `rust/target/sv45/`): `--lint-grammar` rc 0 at 1745 rules with the tracked grammar's notes line for
line; the OpenTitan shape, the isolated three-part name, a four-part name, a path with an inner select, and
OpenTitan's own 54-line covergroup read `sv_2017:false sv_2023:false sv_2023_tolerant:true`; an expression, a
trailing select and a call inside `binsof` read `false` under all three; the standard forms read `true` under
all three.

**What this does not do.** It does not open the list to "what a file needs": the next candidate still needs
its own ruling of the `.41` kind, and the list stays closed by name.

**Shipped: release `1.0.250` (2026-10-05, `SV-CORPUS-GRAD.45`), measured against the six checks.** (1) Boundary: three
pins reject an expression, a trailing select and a call inside `binsof` under all three profiles. (2) Strict
profiles: `pass_to_fail=0 fail_to_pass=0` on the three raw lanes, `ast_moved=0 verdict_moved=0` over 10 022 / 10 048 /
2 283 accepted files, the parse-cost ratchet `OK` after its rebaseline with no binding metric risen, both strict
pipeline readings `moved=0`. (3) AST: kind `tolerated_hierarchical` under `bins_expression`, the cross item's shape; the
standard-form control's AST byte-identical before and after on every profile, arm-pinned. (4) Pins:
`listed=919 tolerated_rows=8 failures=0`, the `.44` invalid pin narrowed to the strict profiles with its byte twin
accepted under the tolerant one. (5) Ceremony and prediction: the three files named in advance —
`sysrst_ctrl_env_pkg.sv`, `core_ibex_fcov_if.sv`, `core_ibex_pmp_fcov_if.sv` — are the three rows that move under the
tolerant reading (`tolerant_only_pass` 15 → 18, package files 6 → 7, members reached 315 → 337, `lost_tolerant=0`),
with no further barrier behind the construct. (6) Books, contract and this record in the release commit. One thing the
release does NOT have: the tolerant profile's own certificate does not witness the new rule by generation (a planner
gap shared with the three `solve` rules, routed as `ENGINE-UNIVERSAL-SERVICES.120`); the rule is exercised on the
generated parser by the pins and by those three corpus files.

## Addendum 2026-10-26 — a sixth member, by a second delegated call: a `define`'s formal argument list continued over physical lines (the preprocessor grammar)

**⛔ DIRECTOR DELEGATION (2026-10-26), verbatim** (about the finding *"`sv_2023_tolerant` and a formal list over several
lines … the tolerant lane now running will refuse them alike until you decide whether the tolerant profile admits the
form"*):

> it is yours to take decision and act upon them. If you already did fine, if not do it. In any case, your decisions or
> actions shall be sota, signoff and production-grade.

**The call, made in execution (`SV-CORPUS-GRAD.13c.2v.22`, the `systemverilog_preprocessor` release `1.0.10`): ADMIT.** A
`` `define `` whose formal argument list continues over physical lines — white space, newlines among it, between the
formals, with no backslash — joins the closed list as its sixth member, under the preprocessor grammar's
`sv_2023_tolerant` profile, with its own release and the full ceremony. The strict profile `sv_2023` keeps refusing it by
IEEE 1800-2023 §22.2; `sv_2017` and `verilog_2005` read it as they always did.

**The ruling of the `.41` kind.**

- *The LRM text, both editions.* IEEE 1800-2023 §22.2 (`docs/systemverilog/2023/md/section-22-compiler-directives.md:89`):
  *"Unless specified below as supporting multiple lines, compiler directives shall be all on one line"*; §22.5.1
  (`:172-175`) specifies multiple lines for the MACRO TEXT alone (*"the newline character shall be immediately preceded
  by a backslash"*) and says of the formals only that they are *"separated by commas and optionally white space"*. IEEE
  1800-2017 §22.5.1 (`docs/systemverilog/2017/md/section-22-compiler-directives.md:170-178`) carries the same formal-list
  sentence and no one-line sentence, and §5.3 counts newlines as white space — so the 2017 reading admits the form and
  the 2023 reading refuses it. Neither edition's Syntax 22-2 derives or forbids a newline between formals: this is a
  tolerance of 1800-2023's line discipline, not an edition contrast the strict `sv_2023` profile may read.
- *The corpus count* (`grep -rE '^\s*`define\s+\S+\([^)]*$'` over `stimuli/sv/subs`, 2026-10-26): 9 files open a formal
  list they do not close on its line — OpenTitan `hw/dv/sv/cip_lib/seq_lib/cip_base_vseq__tl_errors.svh:8` (a header
  every CIP DV environment's base sequence includes; the sv_2023 tree reading refused it through its own row and the
  three units `cip_base_pkg.sv`, `cip_base_vseq.sv`, `cip_seq_list.sv`), sv2v `test/core/dimensions.v:13`, verilator
  `t_array_pattern_concat.v:8` and `t_property_until.v:8`; and, not the clean form, iverilog `macro_with_args.v:20`, sv2v
  `lex/macro_arg_comment.sv:1` and verilator `t_preproc.v:277` (a comment inside the list, refused under every profile by
  `SVPP-EXPANSION.5`(o)), sv2v `lex/macro.sv:40,42` (the suite's own lexer tests) and verilator `t_preproc_eof2_bad.v:7`
  (the list never closes); plus verilator `t_preproc_def09.v:61` (a parenthesized default, outside the regex), which the
  lane found. Zero files write a backslash inside the list.
- *The reference tools, measured on this host* (`verilator -E -P`, Verilator 5.050; `iverilog -E`, Icarus Verilog 13.0;
  the scratch forms of `SVPP-EXPANSION.9.3`(d) part 3): both ACCEPT the two-line formal list and expand the macro. Icarus
  refuses the backslash-continued list (*"malformed `define directive ('\')"*) while Verilator accepts it, so that form
  is NOT admitted (the grammar and the stage refuse it under every profile). The other 2023 one-line forms —
  `` `timescale `` / `` `default_nettype `` / `` `unconnected_drive `` / `` `begin_keywords `` / `` `ifdef `` / `` `undef ``
  with the argument on the next line — are NOT admitted either: the corpus writes them in iverilog's own `br_gh782*`
  regression tests and nowhere else, Verilator's preprocessor passes them through unread, and Icarus refuses `` `ifdef ``,
  `` `undef ``, `` `line `` and `` `pragma `` split so — a test-suite convention, not a spelling the simulators agree on.
- *The reproducer pair.* `` `define checkh(gotv, `` ⏎ `` expv) do … while(0) `` reads `sv_2017=true sv_2023=false
  sv_2023_tolerant=true` (today, `1.0.9`: `sv_2023_tolerant=false`); the one-line list `true` under every profile; the
  backslash form and the comment-in-list form `false` under every profile, before and after.

**The shape: ONE gated rule, named for the closed list.** `formal_ws := (space_or_tab | formal_newline |
tolerated_formal_newline)*`, with `tolerated_formal_newline := /\r?\n/` under `@profiles: ["sv_2023_tolerant"]` alone;
`formal_newline` keeps its `["verilog_2005", "sv_2017"]` gate (the doctrine's arm 3 forbids the tolerant name on a strict
list, and its arm 2 names a tolerant-only rule `tolerated_…`). **Pre-screened 2026-10-26 in scratch before any tracked
grammar byte moved** (the interpreter, `ast_pipeline <scratch>.ebnf --interpret-parse <form> --grammar-profile <p>`,
`rust/target/debug/ast_pipeline`; the scratch grammar `svpp_tolerated_formals.ebnf`): `--lint-grammar` with the tracked
grammar's two notes and nothing else; the two-line list, the OpenTitan header's define, `dimensions.v:13`,
`t_preproc_def09.v:61` and `t_property_until.v:8` read `sv_2017=true sv_2023=false sv_2023_tolerant=true`; the one-line
list `true` under all four profiles; the backslash and the comment forms `false` under all four; every other two-line
directive unchanged (`sv_2023_tolerant=false`); `verilog_2005` unchanged on every row; `check_sv_tolerant_profile.sh` on
the scratch grammar `OK (29 of 42 @profiles lists name sv_2023 and every one names sv_2023_tolerant; tolerant-only
rules=1: tolerated_formal_newline)`, on the tracked grammar `tolerant-only rules=0`.

**What "sota, signoff and production-grade" binds the admission to** — each a check, not a sentence:

1. **The boundary is the formal list and nothing else**: newlines between formals under the tolerant profile; a
   backslash inside the list, a comment inside it, and every other directive's argument on a following line stay refused
   under both 2023 profiles, each a reproducer in the svpp census bank.
2. **The strict profiles move on no instrument**: the svpp corpus census against `1.0.9` moves no `sv_2017` /
   `sv_2023` / `verilog_2005` row; the raw lanes and both strict pipeline readings `moved=0`; the parse-cost ratchet
   unmoved (one gated rule, asked for nothing where the gate is off — `.43`'s lesson).
3. **The closed list is greppable in BOTH of the family's grammars**: `SV-TOLERANT-PROFILE-SUPERSET` runs on
   `grammars/systemverilog_preprocessor.ebnf` as well (today `tolerant-only rules=0`, passing), with the tolerated rule
   under an ordinary name as its RED control.
4. **Two-sided reproducers in the svpp bank**: the pair above; the strict refusal keeps its §22.2 clause under
   `sv_2023`, and the tree's `define` arm names the tolerant profile as the reading that admits it (the stage, which
   admits the form under every edition today, is retired at the switch).
5. **The full release ceremony and the tolerant reading re-run, the prediction stated BEFORE the measurement**: the
   `1.0.10` tolerant tree reading differs from the `1.0.9` one on exactly the eight rows the `1.0.9` reading refused —
   `cip_base_pkg.sv`, `cip_base_vseq.sv`, `cip_base_vseq__tl_errors.svh`, `cip_seq_list.sv`, `dimensions.v`,
   `t_array_pattern_concat.v`, `t_preproc_def09.v`, `t_property_until.v` — each returning to the stage's tracked tolerant
   verdict: 4 `pass` (`cip_base_pkg.sv`, `dimensions.v`, `t_array_pattern_concat.v`, `t_property_until.v`) and 4 `fail` at
   the stage's positions (`cip_base_vseq.sv:21:47`, `cip_base_vseq__tl_errors.svh:32:64`, `cip_tl_seq_item.sv:6:42` for
   `cip_seq_list.sv`, `t_preproc_def09.v:12:1`); a further barrier behind the construct is reported, not hidden. The
   sampled identity sweeps' half (`PGEN-SVPP-EXPANSION-0067`, 2026-10-26): the `1.0.10` sv_2023_tolerant sweep reads the
   sample's four rows of the class (`dimensions.v`, `t_array_pattern_concat.v`, `t_preproc_def09.v`, `t_property_until.v`)
   `same` and sv2v `lex/macro.sv` refused by both readers at `:100`, no other row moves, and the sv_2023 sweep's line
   stays `1.0.9`'s.
6. **The books, the contract and this record's list change in the release commit** ("five" becomes "six"; the
   preprocessor book's profile table and the preprocessor contract's row stop saying *"no directive is tolerated beyond
   1800-2023"*); until then those surfaces carry a dated forward note, written with this addendum. ✅ DONE in release
   `1.0.10` (PGEN-SV-CORPUS-GRAD-0476, 2026-11-04; ledger `SVPP-0016`): every check above measured — the strict censuses: 0 transitions and 0 moved trees in each reading, read like for like: 16,248, 16,241 and 2,887 accepted files byte-identical, every rejection table byte-identical;
   the bank: 141 cases — 85 accept, 56 reject, 27 under a named profile, 0 failures — the three new cases among them; the eight rows: 4 pass (`cip_base_pkg.sv`, `dimensions.v`, `t_array_pattern_concat.v`, `t_property_until.v`) and 4 fail at the stage's own positions (`cip_base_vseq.sv:21:47`, `cip_base_vseq__tl_errors.svh:32:64`, `cip_tl_seq_item.sv:6:42` reached from `cip_seq_list.sv`, `t_preproc_def09.v:12:1`), the stage and the tree agreeing on all eight, while under `sv_2023` the tree refuses all eight by §22.2.

**What this does not do.** It does not open the list to "what a file needs": the backslash-continued list and the split
directives were candidates by the same measurement and are refused on the tools' disagreement and the corpus's silence;
the next candidate still needs its own ruling of the `.41` kind. The tolerant lane reading running at the time of this
call (measured 16:28 the same day, `PGEN-SVPP-EXPANSION-0066`) reads `1.0.9`'s grammar and refuses exactly the eight
rows, each naming the formal list's continuation; `1.0.10`'s re-run is the measurement check 5 names.

**A seventh candidate, ruled the same day — NOT admitted** (`SVPP-EXPANSION.9.3`(d) part 3 (iii); `.5`(ad)): a backslash
that begins an escaped identifier inside a macro ACTUAL, sv2v `test/lex/macro_arg_escape.sv:4` `` `PRINT(\\) ``. By
1800-2017 / 1800-2023 §22.5.1 (*"… outside matched pairs of … double quotes "", or an escaped identifier"*) and §5.6.1
(a backslash, then any printable characters, to white space), `\\)` is one escaped identifier and the list never closes;
the preprocessor refuses it under every profile, as it did `-0062`'s RED `` `M(\x) ) ``. Verilator 5.050 and Icarus 13.0
print `$display("\\");` — by applying NO escaped-identifier rule inside an actual (`` `TWO(\x,y z, w) `` is "too many
arguments" in both; `` `PRINT(\a)) `` closes at the first `)`), a lexer that also refuses Surelog's conforming
`SimpleIncludeAndMacros/top_4.v:50` `` `TOTO(…, \escaped,here ) ``. Yosys 0.68+post, asked the same question
(`read_verilog -sv`), never answered: 165 CPU-minutes on the four-line file before it was stopped (2026-10-26,
`PGEN-SVPP-EXPANSION-0067`) — a hang, not a reading. There is no tolerated rule to write: admitting `\\)`
means dropping the sentence, and a rule for `\\` alone has no text and no tool behind it; the corpus writes the form in
that one lexer test. What is owed is the refusal's message — the escaped identifier, where it ends, the conforming
`` `PRINT(\\ ) `` — `SVPP-EXPANSION.5`(ad), delivered 2026-10-26 (`PGEN-SVPP-EXPANSION-0068`: the refusal names the escaped identifier, where it
ends, and the conforming spelling, under both readers; no verdict moved).
