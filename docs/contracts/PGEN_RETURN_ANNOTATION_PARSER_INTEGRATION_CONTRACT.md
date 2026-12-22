# docs/contracts/PGEN_RETURN_ANNOTATION_PARSER_INTEGRATION_CONTRACT.md

## Purpose
Define the current downstream integration contract for PGEN's `return_annotation` parser family.

## Source Of Truth
- Main grammar source:
  - `grammars/return_annotation.ebnf`
- Bootstrap-safe grammar source:
  - `grammars/builtin_return_annotation.ebnf`
- Generated artifacts (not tracked; `make -C rust SHELL=/bin/bash return_annotation_parser` writes them from the grammar):
  - `generated/return_annotation.json`
  - `generated/return_annotation_parser.rs`
- Public host API:
  - `rust/src/embedding_api.rs`
- Normative semantic/contract doc:
  - `docs/reference/PGEN_ANNOTATION_NORMATIVE_SPEC.md`

## Stable Integration Surface
- Annotation family:
  - `return`
- Stable host entry points:
  - `parse_annotation(...)`
  - `parse_annotation_result(...)`
  - `parse_annotation_named(...)`
- Stable family selector:
  - `AnnotationFamily::Return`
- Stable backend selectors:
  - `ParserBackend::Bootstrap`
  - `ParserBackend::Generated`
- Stable diagnostics:
  - `E_BACKEND_UNAVAILABLE`
  - `E_PARSE_FAILURE`
  - `E_INPUT_TOO_LARGE`
  - `E_INVALID_LIMITS`
  - `E_INVALID_ARGUMENT`

## Build / Availability Requirements
- Bootstrap backend is part of the published contract.
- Generated backend is also part of the published contract when `generated_parsers` support is present.
- Downstream consumers should use the embedding API surface rather than linking directly to generated parser modules.

## Validation / Release Gates
- `make -C rust SHELL=/bin/bash annotation_contract_gate`
- `make -C rust SHELL=/bin/bash return_runtime_semantics_gate`
- `make -C rust SHELL=/bin/bash return_annotation_support_gate`

## Scope / Non-Goals
- The downstream contract is parser acceptance, diagnostics, and the annotation family/backend selection surface.
- Internal typed AST conversion logic in the Rust AST pipeline is not itself the generic downstream parser contract.
- `return_annotation` is currently a `Done` family for the tracked claim, but that claim is still defined by the repo’s current grammar and proof stack, not by informal future expectations.
- When reporting downstream bugs, follow `docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md`; accepted released-parser bugs should then be logged in `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`.

## Notable Recent Shape Changes

### 2026-12-22 — the bootstrap backend reads the template grammar's language (`ANNOTATION-CONTRACT.16`, `PGEN-ANNOTATION-CONTRACT-0028`)
- **The generated parser does not move.** `grammars/return_annotation.ebnf` is unchanged; `ParserBackend::Generated`
  gives the verdict and the tree it gave.
- **The bootstrap backend now gives the same verdict and tree** (embedding API `2.4.2` → `2.4.3`, a patch). It refuses
  what the grammar refuses: a key that is neither an identifier nor a string (`{a-b: 1}`, `{1: 2}`), an accessor after an
  extraction or a spread (`$2::first.x`, `$1**.a`), an extraction after an accessor or a parenthesis (`$1.a::2`,
  `($1)::2`), `"a\"b"`, a spread of a literal (`[1*]`, `[{a: 1}*]`), `$1::01`. It accepts what the grammar accepts:
  white space and comments between the tokens of a reference (`$1 . a`, `$ 1`, `$ text`, `$1 /* c */`), `$1::2***`,
  `["a\", $1]`. It reads `$1::2**` as a spread of `$1::2*`, as the grammar does, where it read a flat spread of `$1::2`.
- **Shipped grammars.** None moves. Measured before the repair: every template of the 134 grammars the frontend reads
  under `grammars/`, `tests/`, `test/` and `docs/tasks/` (2,393 distinct) already read the same on both readers; the
  differences lay at the edges no tracked grammar writes. Every shipped artifact re-derives byte-identically
  (`check_generated_reproducibility.sh --verify`), and the fixed-point gate's two cycles of the annotation pair match.
- **`grammars/builtin_return_annotation.ebnf`** refused every object and every string the bootstrap backend accepted. It
  now holds the template grammar's 33 productions without their templates, and a test holds the two raw trees equal.
  Its name and its registry row (an alias of `return_annotation`'s) are unchanged.
- **Consumers.** A caller of `parse_annotation` that pins `ParserBackend::Bootstrap` sees the verdicts above change; one
  that uses the default or `Generated` sees nothing. A grammar loaded with `--bootstrap-mode` reads its templates as a
  normal load does.

### 2026-12-22 — a grammar whose template reads past its alternative is refused at load (`ANNOTATION-CONTRACT.15`, slice 2)
- **This parser does not move.** `grammars/return_annotation.ebnf` is unchanged, so every template parses to the tree it
  parsed to before; `parse_annotation` reads a template without a grammar and gives the verdict it gave.
- **What narrows is the load of a grammar,** on both backends: a template that reads `$N` past the parts of its own
  alternative (one per top-level element of a sequence, one for any other alternative), or `$N::K*` past the parts of
  the repeated group at `$N`, refuses the grammar, naming the rule, the alternative and the count. Until this change the
  tree held `"<invalid_sequence_access>"`. `docs/reference/PGEN_ANNOTATION_NORMATIVE_SPEC.md`, *The Notation's Edges*, item *Numbers and null*, states the rule and quotes its messages.
- **Shipped grammars.** One template read past its alternative: `grammars/ebnf.ebnf`'s `import_statement` read `$4` of
  three parts, and now reads `$3::2*`. The rule is reachable from no other rule, so no text read from the EBNF parser's
  entry meets it. The census of ten shipped grammars finds no other: that was the one `W_RET_POS_RULE_BOUND`, every
  `W_RET_BRANCH_NOT_SEQUENCE` names `$1` only (SystemVerilog 1,055, eight others 581), and `--lint-grammar` finds no
  extraction past its group in any grammar it reads. The load itself is the last proof: every shipped artifact
  re-derives byte-identically through it (`check_generated_reproducibility.sh --verify`, all 11).
- **Consumers.** A grammar written outside this repository with such a template is refused at load where it used to
  build. GRAMORPH, which writes grammars for PGEN, was told and searched its own writers: none writes a return
  template, and its two hand-written probe fixtures read within their alternatives.

### 2026-12-22 — a number keeps its text, and the loader reads it exactly (`ANNOTATION-CONTRACT.15`)
- **What was wrong.** Three `@transform` lines read a template's numbers with `str::parse::<T>().unwrap_or(D)`: an
  integer past `i64` became `0`, `1.0e400` became infinity, an index `$99999999999999999999` became `$0` (the whole
  match), and an extraction index past `usize` became `::1`. None of them said a word. An integer past 2^53 also lost
  its last digits, because the value was kept as an `f64`.
- **What it is now.** The transforms are gone. `number_literal` builds `{type: "number", text: "<the literal>"}`;
  `positional_reference`'s `index` and `extraction_target`'s index are the literal's text. The template loader reads
  that text exactly: an integer as an `i64`, a float as a finite `f64`, an index as an `i64` or a `usize`. A literal or
  an index that does not fit refuses the grammar at load, naming the literal and the range.
- ⛔ **Published-surface impact: a narrowing, the same on both backends; embedding API `2.4.1` → `2.4.2`.** `parse_annotation` (and `_result`,
  `_named`) on `AnnotationFamily::Return` refuses, with `E_PARSE_FAILURE`, a template whose number literal or index
  does not fit: `{n: 9223372036854775808}`, `{n: 1.0e400}`, `$99999999999999999999`, `$1::99999999999999999999*`.
  - The Generated backend now reads the tree it parsed, as the pipeline's template loader does. Until this change it
    only parsed, so it accepted all four (read in the code, not run).
  - The Bootstrap backend reads the template grammar's two number shapes only. Until this change any text an `f64`
    reads was a number there: `1e3`, which the grammar refuses, was `1000`, and `inf` and `NaN`, which the grammar
    reads as identifiers, were floats (read in the code, not run). Now `1e3` is refused and `inf` is an identifier, on
    both backends.
  - A template whose numbers fit gives the verdict it gave before. The unit test
    `embedding_api::tests::both_return_backends_give_one_verdict_on_a_number` holds the rows above on both backends.
  - No consumer calls `parse_annotation` on this family: GRAMORPH, NEXSIM, RTLSyn and LinkedSpec were searched, read
    only, and RGX searched its own crates and said none names it.
- **Generated parsers: unchanged.** Every shipped grammar's literals fit. All 11 artifacts of `generated/`
  re-derive byte-identically from the changed tree (`bash scripts/check_generated_reproducibility.sh --verify`).
- **Regression locks.** The shape manifest `rust/test_data/ast_shape_contract/return_annotation_v1.json` tracks the
  two new `number_literal` annotations (22, was 20).

### 2026-08-11 — LR-eliminated rules now return the DECLARED AST (`ENGINE-UNIVERSAL-SERVICES.8`)
- **What was wrong.** `accessor_base` is left-recursive (`property_access_expression := accessor_base '.' identifier`, plus its array-access sibling), so PGEN eliminates the recursion. Until now the elimination's own internal record — `{initial, suffixes, type: "_pgen_lr_chain", wrapper_specs}` — was published *as the rule's typed AST*, instead of the declared `{type: "property_access", base: …, property: …}`. Measured on `$1.a.b`: the record carried `.a` inside its `initial` field and **never applied `.b` at all**.
- **What it is now.** The engine folds the chain back through the author's annotations, left-associatively, so `$1.a.b` yields the left-nested `{type: "property_access", base: {type: "property_access", base: {type: "positional", index: 1}, property: "a"}, property: "b"}`. An LR-eliminated rule is indistinguishable from a hand-written one.
- ⭐ **Published-surface impact: NONE.** This family's stable surface (`parse_annotation` / `parse_annotation_result` / `parse_annotation_named`) returns a verdict plus diagnostics and carries no AST, and the PGEN-internal consumer already folded the record on read (`unified_return_ast::parse_typed_lr_chain`) to the same `UnifiedReturnAST`. Only a consumer walking the **raw typed-AST JSON** of an LR-eliminated rule sees a difference — and for such a consumer this is a buggy→correct fix, not a versioned evolution: the previous value was never a declared shape.
- **Regression locks.** The annotation-shape gate now FAILS any emitted value whose `type:` carries the engine-reserved `_pgen_` prefix (proven to fire by a RED probe feeding the exact pre-fix value); the combinator suite gained `left_recursion_folded_ast`, which asserts the exact left-nested value against the declaration rather than merely against a second implementation.

### 2026-06-10 — `string_literal` single-quoted shape RESTORED (regression window 2026-05-14 → 2026-06-10; ledger `RETANN-0001`)
- A 2026-05-14 engine refinement (the inner→outer branch-index remap for groups inside sequences/quantifiers) accidentally re-broke the task #38 broadcast below for WHOLE-BODY parens groups: between 2026-05-14 and 2026-06-10, regenerated `return_annotation` parsers again produced a raw `Sequence` for single-quoted strings (`'x'`) while double-quoted strings stayed typed.
- Fixed by `BRANCH-BROADCAST-FIX.2` (`PGEN-BRANCH-BROADCAST-FIX-0002`): the engine now keeps group-local branch indices when the rule body is exactly one top-level parens group, so the trailing annotation broadcasts to every runtime branch again. Both quote forms produce `Json({"type":"string","value":"..."})` — the #38 contract shape.
- Consumers that adopted a parser regenerated inside the regression window and special-cased the single-quoted `Sequence` shape must drop that workaround. Consumers on pre-2026-05-14 artifacts are unaffected.
- Regression locks: the AST shape-contract manifest's `single_quoted_string_literal_typed` runtime sample (`'x'` → `json_object` with `value:"x"`), the declared-annotation inventory (19→20 rows, both artifact and raw-IR crosscheck comparisons), and focused engine unit tests for the whole-body/mixed/trailing-group/patterns-(A)–(D) shapes.
- Companion fix in the same wave (`BRANCH-BROADCAST-FIX.3`): a branch-level `$text` (MatchedText) inside a multi-branch rule returned the EMPTY string (the tournament arm rolled the position back before evaluating the transform); it now returns the exact matched span. No shipped `return_annotation` shape used branch-level `$text`, so this is engine hardening for this family.

### 2026-05-01 — `string_literal` shape correction (task #38)
- The `string_literal := ('"' string_content_double '"' | "'" string_content_single "'") -> {type:"string", value:$2}` rule had a long-standing internal bug: the trailing return annotation broadcasted only to branch 0 of the parens-grouped Or, leaving branch 1 (single-quoted strings) with raw passthrough. Empirically: double-quoted strings produced `Json({"type":"string", "value":"..."})` while single-quoted strings produced raw `Sequence([Terminal("'"), Alternative(Terminal("...")), Terminal("'")])`.
- The fix lands in two extractors that need to agree: `extract_rule_annotations` in `rust/src/ast_pipeline/mod.rs` and the cross-checker `extract_declared_annotations_from_json` in `rust/src/ast_shape_contract.rs`. Both now broadcast the trailing annotation to every branch that was inside the just-closed group.
- Post-fix: both quote forms produce `Json({"type":"string", "value":"..."})`. This is the shape consumers should expect from the published return-annotation parser going forward.
- This is a buggy→correct fix, not a versioned-consumer-impacting evolution. Downstream consumers of the inventory artifact (the PGEN-internal ast_pipeline) are unaffected. Downstream consumers of the raw parse output that previously special-cased the single-quoted Sequence shape need to update their walking code.
- Cross-grammar effect: any grammar using `(A | B | C) -> ann` with a single trailing annotation now correctly broadcasts to every alternative. The same fix is therefore relevant to any future return_annotation grammar use of the parens-grouped-Or pattern.
