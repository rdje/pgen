# ANNOTATION-PLACEMENT: every semantic annotation accepted in BOTH placements, and NEVER silently dropped

## Metadata

- Tree ID: `ANNOTATION-PLACEMENT`
- Status: `active` (opened 2026-07-26, session #208, by **direct director directive**)
  — **design-first; no code until `.1` is adjudicated.**
- Family / slice-id prefix: `PGEN-ANNOTATION-PLACEMENT-<NNNN>`
- Roadmap lane: cross-cutting **EBNF expressiveness** — the meta-capability that
  gates every other capability axis
  ([[project_ebnf_steers_the_engine_at_full_granularity]],
  [[project_horizon_universal_parser]]).
- Created: `2026-07-26`
- Owner: repo-local workflow
- Parser-AGNOSTIC ([[feedback_ast_pipeline_parser_agnostic]]).

## The directive (director, 2026-07-26, session #208, verbatim)

> *"By default semantic annotations are rule-based, that is defined just before a
> rule. some semantic annotations, if not all (can't say) are also accept in-line,
> intra-sequence of rule's references. What I want and what future languages parser
> will need is the for any semantic annotation to be accepted before-rule and
> intra-sequence in branches or in-branch. They shall all be accepted in these 2
> places. PGEN engine may support their occurrence in either locations or places,
> but syntaxically both locations shall be fully supported. If PGEN doesn't know to
> deal with a particular semantic annotation in one type of location, it can either
> emit a warning message and continue or balk and stop with a clear message of why
> it stop."*

Two separable requirements:

1. **UNIVERSAL SYNTACTIC ACCEPTANCE.** *Every* semantic annotation is accepted in
   *both* placements — before-rule and intra-sequence (in-branch / mid-sequence).
   No annotation is placement-restricted at the syntax level.
2. **NO SILENT DROP (the diagnostic contract).** The engine need not *implement*
   every (annotation × placement) cell. But where it does not, it must **either
   warn and continue, or halt with a clear message naming why** — never accept the
   grammar, report success, and do nothing.

Requirement 2 is the safety-critical half: a silently-ignored annotation makes a
grammar *look* like it enforces something it does not.

## The measured current state (`.1`, session #208)

Re-run: `bash docs/tasks/artifacts/annotation_placement/run_placement_probe.sh`
(read-only, debug `ast_pipeline` only). The probe puts the **same** `@emit_fact` in
all three placements.

| placement | syntactically accepted | reaches the generated parser | fires at parse time | diagnostic when it does not |
|---|---|---|---|---|
| **before-rule** | ✅ | ✅ | ✅ | n/a |
| **branch-start (in-branch)** | ✅ | ✅ | ✅ — landed by `INLINE-ACTIONS.2` (`PGEN-INLINE-ACTIONS-0002`) | n/a |
| **mid-sequence (intra-sequence)** | ✅ | ⛔ **ABSENT** (`marker_mid` → **0** occurrences) | ⛔ no | ⛔ **NONE — lint exit 0, generate exit 0, zero output** |

⇒ **Requirement 1 is already satisfied for `@emit_fact`** (the meta-grammar
`grammars/ebnf.ebnf:117-130` admits all three, and the frontend parses them).
⇒ **Requirement 2 is VIOLATED**, in exactly the shape the director named: the
mid-sequence directive is extracted into `branch_mid_sequence_semantic_annotations`
and then never compiled by `compile_semantic_runtime_annotations`, so it is
**silently discarded with a success exit code**.

⚠️ **Scope honesty — the matrix is measured for ONE annotation, not all.** The probe
covers `@emit_fact`. Whether every *other* annotation (`@predicate`, `@open_scope`,
`@close_scope`, `@transform`, `@sample`, `@profiles`, `@branch_policy`, `@priority`,
`@associativity`, `@quantified_separator`, `@whitespace_sensitive`,
`@default_profile`, `@profile_alias`, `@import_from_library`, …) is accepted and
honoured in both placements is **UNMEASURED**. Enumerating that matrix is `.1`'s
job — and per this session's standing lesson, it must be *measured*, not inferred
from prose.

⭐ **Two more cells measured, 2026-12-22** (opened from `ANNOTATION-CONTRACT.14`, a user-guide example; debug
`ast_pipeline` of the `5303d412f` tree; a control with the same directives above the rule):

| grammar | `--generate-parser` | the generated source | interpreter on `42` | interpreter on `300` | diagnostic |
|---|---|---|---|---|---|
| `@transform: str::parse::<i64>().unwrap_or(0)` and `@range: 0..255` **above** `number = /[0-9]+/` | rc 0, 147,459 bytes | holds `255` twice | `TransformedTerminal "42"` | refused | n/a |
| the same two written **after** the element, `number = /[0-9]+/ @transform: … @range: 0..255` | rc 0, 144,355 bytes | holds `255` **0** times | `Terminal "42"` | ⛔ **accepted** | ⛔ **none**: lint rc 0, and strict generation (`PGEN_STRICT_ANNOTATION_VALIDATION=1 --trace`) rc 0 and silent |

⇒ `@transform` and `@range` at mid-sequence are **dropped**, in the shape of the `@emit_fact` cell above. The gen-AST
dump puts both in `branch_mid_sequence_semantic_annotations` at `syntax_position` 1. A directive written on the line
**under** a rule is a third case. It is not dropped, but it attaches to the next rule: `@precedence` and
`@associativity` written under `expr = term | expr "+" term` landed on `term`. At the end of a file the same line is
refused ("no rule follows the annotation …"). The user guide's §8.8–§8.17 examples were written in both forms, and
they were rewritten in `PGEN-ANNOTATION-CONTRACT-0008`. These cells are `.1`'s evidence, and `.2`'s contract must
cover them.

## ⭐ The whole matrix, measured 2026-12-22 (`.1`'s measured half)

Re-run: `python3 docs/tasks/artifacts/annotation_placement/placement_matrix.py` from the repo root. It takes about 75 s,
uses the debug `ast_pipeline` of the `5303d412f` tree, and writes only under `rust/target/annotation_placement/`.

- **Method.**
  - **Cells.** Every one of the registry's 56 directives gets one valid payload, written in three placements on one
    grammar (`item := "a" /[a-z]+/ -> {k: $2} | "b" word`): above the rule, at the start of the first alternative,
    and between `"a"` and the regex atom.
  - **The placebo.** Each cell is compared with a placebo in the same placement, the metadata directive
    `@type: "x_type"`. Any annotation on a rule changes the generated source, because the rule is no longer inlined,
    so the grammar without one is no baseline. `@type`, `@category` and `@effect` give byte-identical output at each
    placement.
  - **What is compared.** The generated source (sha256), 20 samples at `--seed 1`, and the codes printed under
    `--trace`.
  - **Companions.** A directive that needs one (`@recover` for the budgets and the recovery hints, `@constraint` for
    `@requires` and `@implies`, `@coverage_target`, `@invalid_case`, `@deterministic_group`, `@profiles`) has it above
    the rule, in its cells and in its own placebo.
- **Verdicts.**
  - **reaches:** the source or the samples differ from the placebo's.
  - **warned:** nothing differs, and a new code is printed.
  - **rejected:** generation exits non-zero.
  - **SILENT:** nothing differs and nothing is said.
  - "reaches" is not "honoured correctly": it says the directive changes something there.
- **The counts.** 50 directives were judged.
  - Above the rule: 48 reach and 2 are SILENT.
  - At branch start: 21 reach, 10 warn, 1 is rejected and **18 are SILENT**.
  - Mid-sequence: **all 50 are SILENT**.

| Directive | Registry capability | Above the rule | Branch start | Mid-sequence |
| --- | --- | --- | --- | --- |
| `@transform` | parser+stimuli | reaches | reaches | SILENT |
| `@type` | validated | placebo | | |
| `@category` | validated | placebo | | |
| `@effect` | validated | placebo | | |
| `@deprecated` | validated | SILENT | SILENT | SILENT |
| `@sample` | stimuli | reaches | reaches | SILENT |
| `@precedence` | parser+stimuli | reaches | SILENT | SILENT |
| `@associativity` | parser+stimuli | reaches | SILENT | SILENT |
| `@priority` | parser+stimuli | reaches | SILENT | SILENT |
| `@weight` | stimuli | SILENT | SILENT | SILENT |
| `@operator_levels` | parser | measured elsewhere | | |
| `@branch_policy` | parser+stimuli | reaches | SILENT | SILENT |
| `@recover` | parser+stimuli | reaches | SILENT | SILENT |
| `@recover_budget` | parser | reaches | warned | SILENT |
| `@recover_parse_budget` | parser | reaches | warned | SILENT |
| `@recover_global_budget` | parser | reaches | warned | SILENT |
| `@sync` | parser+stimuli | reaches | warned | SILENT |
| `@panic_until` | parser+stimuli | reaches | warned | SILENT |
| `@range` | parser+stimuli | reaches | SILENT | SILENT |
| `@enum` | parser+stimuli | reaches | SILENT | SILENT |
| `@regex` | parser+stimuli | reaches | SILENT | SILENT |
| `@len` | parser+stimuli | reaches | SILENT | SILENT |
| `@constraint` | parser+stimuli | reaches | SILENT | SILENT |
| `@requires` | parser+stimuli | reaches | warned | SILENT |
| `@implies` | parser+stimuli | reaches | warned | SILENT |
| `@token_class` | parser+stimuli | reaches | SILENT | SILENT |
| `@charset` | parser+stimuli | reaches | SILENT | SILENT |
| `@pattern` | parser+stimuli | reaches | SILENT | SILENT |
| `@coverage_target` | parser+stimuli | reaches | SILENT | SILENT |
| `@critical_path` | parser+stimuli | reaches | warned | SILENT |
| `@invalid_case` | parser+stimuli | reaches | SILENT | SILENT |
| `@negative` | parser+stimuli | reaches | warned | SILENT |
| `@seed_group` | parser+stimuli | reaches | warned | SILENT |
| `@deterministic_group` | parser+stimuli | reaches | SILENT | SILENT |
| `@profiles` | parser+stimuli | reaches | reaches | SILENT |
| `@emit_fact` | validated | reaches | reaches | SILENT |
| `@open_scope` | validated | reaches | reaches | SILENT |
| `@close_scope` | validated | reaches | reaches | SILENT |
| `@predicate` | validated | reaches | reaches | SILENT |
| `@gen_emit_fact` | stimuli | reaches | reaches | SILENT |
| `@gen_predicate` | stimuli | reaches | reaches | SILENT |
| `@literal` | stimuli | reaches | reaches | SILENT |
| `@example` | stimuli | reaches | reaches | SILENT |
| `@whitespace_sensitive` | parser | reaches | reaches | SILENT |
| `@whitespace_characters` | parser | reaches | reaches | SILENT |
| `@comments` | parser | reaches | reaches | SILENT |
| `@character_spellings` | parser | reaches | reaches | SILENT |
| `@source_encoding` | parser | reaches | reaches | SILENT |
| `@default_profile` | parser | reaches | reaches | SILENT |
| `@entry` | parser | measured elsewhere | | |
| `@profile_alias` | parser | reaches | reaches | SILENT |
| `@profile_includes` | parser | reaches | reaches | SILENT |
| `@tree_measure` | parser | measured elsewhere | | |
| `@quantified_separator` | stimuli | reaches | reaches | SILENT |
| `@refusal` | parser | reaches | rejected | SILENT |
| `@witness` | validated | reaches | reaches | SILENT |

- **Read from it.**
  - **Mid-sequence drops every directive.** All 50 load, change nothing, and print nothing. `@emit_fact`'s cell of
    July was one case of a rule with no exception. The gen-AST keeps them in `branch_mid_sequence_semantic_annotations`,
    which `compile_semantic_runtime_annotations` never reads (the root cause above).
  - **Branch start drops 18**, with no word: `@precedence`, `@associativity`, `@priority`, `@weight`,
    `@branch_policy`, `@recover`, `@range`, `@enum`, `@regex`, `@len`, `@constraint`, `@token_class`, `@charset`,
    `@pattern`, `@coverage_target`, `@invalid_case` and `@deterministic_group`, plus the metadata `@deprecated`.
  - **The 10 warned branch cells are inert too, and their warning names the wrong cause.** For example,
    `@recover_budget` warns `W_SEM_RECOVER_BUDGET_WITHOUT_RECOVER` while `@recover: true` stands above the rule; the
    validator reads the branch's own directives only.
  - **One cell already meets the contract:** `@refusal` at branch start is refused with "rule 'item' attaches the
    directive to a branch; it is rule-level". That names the directive, the placement and the reason.
  - **Above the rule, two are SILENT.**
    - `@deprecated` is metadata.
    - `@weight` is in the registry, but no code reads it: a search of `rust/src` finds the name only in the
      registry. Weighted sampling uses the `@30%` prefix on a branch. This is the converse of
      `ENGINE-UNIVERSAL-SERVICES.169`'s class, a registry name that nothing reads, and it joins that leaf's first
      repair item.
  - **Measured elsewhere:**
    - `@entry`: an inline one is an error naming the placement (`QUANT-PLUS-ITER`, Step A);
    - `@operator_levels`: it acts on a left-recursive rule only, and its refusals are
      `ENGINE-UNIVERSAL-SERVICES.193`;
    - `@tree_measure`: refused at load until complete and asked by a rule, and each refusal names what is missing.
- **The contract proposed for `.2`** (the director's rule allows a warning or a halt; this is my proposal, to be
  measured on the shipped grammars before it lands):
  - A steering directive in a placement where it does not act is a **load error**. The error names the directive,
    the placement and the reason, with `@refusal`'s message as the model: "rule 'R' writes @range in the middle of
    an alternative; it acts only above the rule". The fix it suggests is a placement that acts.
  - A halt, not a warning, because a dropped steering directive makes a grammar look as if it enforces something it
    does not, and warnings print only under `--trace` today (`ENGINE-UNIVERSAL-SERVICES.190`).
  - Metadata (`@type`, `@category`, `@effect`, `@deprecated`, `@witness`) stays accepted anywhere.
  - The 10 misleading companion warnings are replaced by the placement error.
  - Before it lands, a census of the shipped grammars' mid-sequence and branch-start directives, so that no shipped
    grammar is refused unawares. The census of `.189` (`c189_inline_or_census.py`) reads the same dumps.
- **The census, 2026-12-22, nine of the ten shipped grammars** (`PGEN-ANNOTATION-PLACEMENT-0005`):
  - **How.** `python3 docs/tasks/artifacts/annotation_placement/inbody_census.py rust/target/eus189/*.gen.json`
    reads the gen-AST dumps that `.189`'s census made today. No grammar has changed since (`git log d0a53ebb8..HEAD
    -- grammars/` is empty).
  - **Where in-body directives land.** A directive at the start of a rule's own alternative lands in
    `branch_semantic_annotations`. One in the middle of an alternative, or anywhere inside a nested group, lands in
    `branch_mid_sequence_semantic_annotations` with its `group_depth`. Measured on `item := "a" ("x" | @range: 0..255
    /[0-9]+/)`, `("x" | "y" @range: …)` and `(@range: … /[0-9]+/)+`, each `group_depth` 1. So the census sees nested
    placements too.
  - **Result.**
    - Mid-sequence or nested directives: **none**.
    - Branch start: **one**, `@sample` on the second alternative of `macro_block_comment_line` in
      `grammars/systemverilog_preprocessor.ebnf`. The matrix says `@sample` acts there.
    - The other eight grammars (EBNF, JSON, regex, return-annotation, rtl_const_expr, rtl_frontend,
      semantic-annotation and VHDL) hold none.
    - So the proposed load error would refuse none of these nine grammars.
  - **Left:** SystemVerilog. Its dump is the heavy one, and it runs with `.189`'s `systemverilog` census after the
    push, under the guard.

⛔ **A stale-claim correction this leaf makes:** earlier in session #208 (commit
`3b8ac3e8`) I stated that branch-start `EmitFact` "hits a no-op arm
(`ast_based_generator.rs:3092-3099`)". That was true at `INLINE-ACTIONS.1` (2026-06-09)
and was **fixed by `INLINE-ACTIONS.2`**; I quoted the tree's `.1`-era table instead of
re-measuring. Corrected here and in the affected records. (Third instance in one
session of repeating a doc claim without re-running it — see the Decisions section.)

## ⭐ A SECOND annotation family with the same placement question — LEXICAL annotations

The directive says "semantic annotations", but PGEN has a **second** annotation
family with an identical placement story: the **lexical** annotations
`[> … ]` / `[>! … ]` ([[project_lexical_annotations_fourth_pillar]], the 4th pillar).
Measured this session
(`artifacts/annotation_placement/lexical_annotation_reach.sh`):

| | finding |
|---|---|
| **consumption** | ⛔ **GENERATOR-ONLY** — parser codegen `ast_based_generator.rs` = **0** hits vs stimuli generator = **17**. The constraint shapes rendered output; it does not *enforce* anything at parse time. |
| **inline form** | ⛔ **designed 2026-06-06 (with the director), never implemented** — an inline lexical annotation binds the **PRECEDING** item (mirroring inline semantic, which binds the following one). This is the per-seam placement the #208 directive asks for. |
| **meta-grammar** | ⛔ **absent from `grammars/ebnf.ebnf`** — `annotation_list := semantic_annotation+` (`:74`) admits only `@`-forms, so PGEN's own meta-grammar cannot describe a grammar using a feature PGEN ships. `systemverilog_preprocessor.ebnf` (12 uses) is not parseable by `ebnf.ebnf`. |

⇒ **This tree's matrix must cover BOTH families** (semantic × lexical) × (before-rule
× intra-sequence). The lexical family is the one with a real, shipped consumer and a
designed-but-unbuilt inline form, so it is the more urgent column.

⇒ The meta-grammar gap is a **self-hosting defect** — a notation PGEN ships but
cannot describe in its own EBNF — and is called out for director routing rather than
silently absorbed here.

### ⚠️ ROOT-CAUSED (same session, after the director flagged the result as surprising)

The claim was first derived structurally (no `[>` production in `ebnf.ebnf`). Run to
ground in `rust/src/ebnf_frontend.rs:37-43`, it is **confirmed and ALREADY KNOWN to
the code** — and it is *less* alarming than the bare statement implies. Verbatim:

> *"LEXICAL-ANNOTATIONS.3c — when a grammar declares before-rule lexical
> follow-restriction directives (`[> …]` / `[>! …]`), the generated `EbnfParser`
> (built from the seed `grammars/ebnf.ebnf`) **does not yet know the construct, so
> its cross-check would spuriously fail.** Gate the soft cross-check on their
> presence, exactly as `has_inline_semantic_annotations` already does for inline
> semantic annotations."*

**Correct severity, stated honestly:**

- ✅ **Production parsing is NOT broken.** The authoritative path is the hand-written
  `scan_top_level_rules` + `convert_scanned_rule`; the generated `EbnfParser` is only
  a **soft cross-check** (a verification step layered on top).
- ⛔ **But the cross-check DISABLES ITSELF exactly where it would be most valuable.**
  `ebnf_frontend.rs:61` — `if !has_inline_semantic_annotations && !has_lexical_annotations`
  — so self-hosting verification is skipped for **precisely the two newest, least-verified
  constructs**: inline semantic annotations and lexical annotations. Coverage is silently
  strongest where the language is oldest and absent where it is newest.
- ⛔ **`grammars/ebnf.ebnf` describes a STRICT SUBSET of the language PGEN accepts.**
  That matters beyond the cross-check, because the `ebnf` meta-grammar has its own
  shipped book billed as *"the grammar-author's reference for the EBNF input
  language"* — so the reference under-documents the real surface.

⭐ **Note the shape: this is the SAME failure pattern as the silent-drop finding above** —
a safety mechanism that quietly stands down rather than reporting. Both belong to this
tree'"'"'s diagnostic contract: *a check that cannot run must say so, not return green.*

## Relationship to `INLINE-ACTIONS`

[`INLINE-ACTIONS`](INLINE-ACTIONS.md) owns *making inline ACTION directives fire*:
`.2` landed branch-start, and `.3` (mid-sequence wiring) is `deferred`. **This tree
is not a duplicate** — it owns the *general contract* over the whole
(annotation × placement) matrix plus the **diagnostic guarantee**, which
`INLINE-ACTIONS` never covered (its Non-Goals explicitly park mid-sequence, and
nothing there requires a diagnostic when a placement is unsupported).

Division of labour:
- **`ANNOTATION-PLACEMENT`** — the matrix, the contract, and *"never silently drop"*.
- **`INLINE-ACTIONS.3`** — the mid-sequence *wiring* for action directives, one cell
  of that matrix.

⭐ The diagnostic contract is deliverable **independently of, and far more cheaply
than**, any wiring: it converts today's silent trap into a loud, actionable message
without implementing a single new cell.

## Leaves

### `.1` — Measure the full (annotation × placement) matrix + design the contract

- **Status: `active`.** The matrix is measured (2026-12-22, `PGEN-ANNOTATION-PLACEMENT-0004`; the section above) and
  the contract proposed. The census of nine shipped grammars found one in-body directive, and it acts
  (`-0005`). Left: the SystemVerilog census (with `.189`'s, after the push), and the director's review of the
  halt-or-warn choice.
- **Decided 2026-12-22 (`-0006`): the halt.**
  - The director's rule allows a warning or a halt, so the choice is a default and mine to set.
  - A steering directive in a placement where it does not act is a load error, on every reader: the lint, the
    interpreter's loader and the generator.
  - Why:
    - a dropped `@range` or `@constraint` makes a grammar look as if it enforces what it does not;
    - a warning prints only under `--trace` today (`ENGINE-UNIVERSAL-SERVICES.190`);
    - `@refusal` at branch start already halts, with the message the contract wants;
    - the census of nine shipped grammars finds no grammar the error would refuse.
  - Metadata stays free. The SystemVerilog census still runs before the code lands.
- Original scope: read-only + design.
- Enumerate every semantic annotation from `semantic_directive_registry.rs`
  (`DIRECTIVES`) and probe each in both placements. Output: a per-cell verdict —
  **honoured** / **accepted-but-inert** / **dropped** / **rejected**.
- ⚠️ The dangerous class is **accepted-but-inert** and **dropped**: both look like
  success today.
- Design the diagnostic contract: which cells warn-and-continue vs halt; the exact
  message shape (must name the annotation, the placement, and *why*); and where it
  lives (`--lint-grammar` finding, codegen diagnostic, or both — noting that
  `--lint-grammar` already has the severity vocabulary and is the natural home).
- Must respect [[project_capability_growth_is_zero_cost_and_neutral]]: the check is
  a **codegen/lint-time** diagnostic, so a bare parse pays nothing by construction.

### `.2` — Land the diagnostic contract (no silent drop)

- **Status: `todo`**, blocked on `.1`. The cheap, high-value half of the directive.
- Every unsupported cell produces a warning or a hard error naming annotation +
  placement + reason. Red-path verified (a probe grammar per class).
- Zero behaviour change for grammars whose annotations are all honoured
  (byte-identical parsers).

### `.2a` — Make a SKIPPED self-hosting cross-check LOUD (director-approved 2026-07-26)

- **Status: `todo`** — director ruled YES on this item. Small, concrete, and the
  cheapest instance of this tree's contract.
- **The defect (measured, `LEX-ADJACENCY`/`ANNOTATION-PLACEMENT` root-cause):**
  `rust/src/ebnf_frontend.rs:61` gates the generated-`EbnfParser` cross-check on
  `if !has_inline_semantic_annotations && !has_lexical_annotations`, so self-hosting
  verification **silently stands down for precisely the two newest, least-verified
  constructs** — and reports success either way.
- **The fix (tier: diagnostics, not engine semantics):** when the cross-check is
  skipped, say so — naming the grammar and the construct that caused the skip
  (e.g. `self-hosting cross-check SKIPPED for 'systemverilog_preprocessor': the
  seed ebnf.ebnf does not model lexical annotations`). Route through the shared
  trace/diagnostic surface at a severity that is **not maskable by verbosity**
  (the `DIAG-SEVERITY` doctrine already enforces that property).
- **Acceptance:** a grammar WITH the constructs emits the notice; a grammar without
  them is byte-identical and silent; the notice names grammar + construct + reason.
  Verify on `systemverilog_preprocessor.ebnf` (12 lexical annotations) as the
  positive control and any annotation-free grammar as the negative.
- **Cost model** ([[project_capability_growth_is_zero_cost_and_neutral]]): frontend
  diagnostic only — zero parse-time and zero generated-parser impact.
- ⚠️ Needs a debug `ast_pipeline` rebuild to verify; not a paper leaf.

### `.4` — Meta-grammar completeness: `ebnf.ebnf` must describe the language PGEN accepts (director-approved 2026-07-26)

- **Status: `todo`** — director ruled YES on this item.
- **The defect (measured):** `grammars/ebnf.ebnf` has **no** production for the
  lexical-annotation notation `[> … ]` / `[>! … ]`; `annotation_list :=
  semantic_annotation+` (`:74`) admits only `@`-forms. So PGEN's own meta-grammar
  **cannot describe a grammar that uses a feature PGEN ships** —
  `systemverilog_preprocessor.ebnf` uses it 12×.
- **Why it is worth doing (two payoffs, not one):**
  1. it **restores self-hosting verification** for those grammars — `.2a` makes the
     gap loud, this leaf makes it *go away*, so the cross-check runs again;
  2. it fixes the **`ebnf` book's under-documentation** — that book is billed as
     *"the grammar-author's reference for the EBNF input language"* while the
     meta-grammar it documents is a strict subset of the real surface.
- **Scope note:** the inline lexical form (binding the PRECEDING element) is part of
  the same surface and should be modelled here even if the engine does not yet honour
  it — with `.2`'s diagnostic contract making the unhonoured cell loud rather than
  silent. That is the correct order: **describe the language, then report honestly
  about what is wired.**
- **⛔ Do NOT confuse with the 27 unreachable productions** found by
  `LANG-CAPABILITY-AUDIT.1` — that is the inverse defect (declared-but-unwired) and
  is adjudicated there. This leaf is *shipped-but-undeclared*. Both are meta-grammar
  fidelity; they are opposite directions and must not be merged.

### `.3` — Close the matrix cells that should be honoured

- **Status: `todo`**, blocked on `.1`'s verdicts. Per-cell leaves, prioritized by
  what real languages need. Consumes / coordinates with `INLINE-ACTIONS.3`.
- ⭐ **Known first consumer:** the per-seam lexical-adjacency directive
  ([`LEX-ADJACENCY`](LEX-ADJACENCY.md)) — whose surface the director reopened
  precisely because it must be expressible intra-sequence.

## Acceptance Criteria (tree)

- Every semantic annotation is syntactically accepted before-rule and
  intra-sequence.
- **No annotation is ever silently ignored** — every unsupported cell warns or halts
  with a message naming the annotation, the placement, and the reason.
- The matrix is a *measured*, re-runnable artifact, not a prose claim.
- Diagnostics are codegen/lint-time ⇒ zero bare-parse cost; grammars using only
  honoured cells are byte-identical.

## Evidence

- `docs/tasks/artifacts/annotation_placement/run_placement_probe.sh` — re-runnable driver
- `docs/tasks/artifacts/annotation_placement/placement_measurement.txt` — captured output
- `docs/tasks/artifacts/annotation_placement/placement_probe.ebnf` — the 3-placement probe

## Decisions

- **The diagnostic contract ships before the wiring.** Making a silent failure loud
  is independent of implementing any cell, is far cheaper, and removes the
  correctness trap immediately. Wiring follows, per-cell, on demand.
- **Standing lesson reinforced (3rd instance in session #208).** A doc's description
  of engine behaviour goes stale; `INLINE-ACTIONS`' `.1`-era table said branch-start
  effects were inert, `.2` fixed it, and I repeated the stale line. **Re-measure
  before citing engine behaviour** — see [[project_ebnf_steers_the_engine_at_full_granularity]]
  and the retracted-simulator-claim precedent in
  [[feedback_sv_strict_lrm_compliance_default]].
