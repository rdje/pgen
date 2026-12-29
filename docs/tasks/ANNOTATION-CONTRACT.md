# ANNOTATION-CONTRACT: one normative contract for return and semantic annotations

## Metadata

- Tree ID: `ANNOTATION-CONTRACT`
- Status: ⏳ `active`: `.19` open, for the first session after SystemVerilog `1.0.257`'s commit (opened 2026-12-22 from GRAMORPH's report)
- Roadmap lane: the annotation surface's documentation (`docs/reference/PGEN_ANNOTATION_NORMATIVE_SPEC.md`, the
  return-annotation, semantic-annotation, EBNF and platform books, `docs/RETURN_ANNOTATIONS_REFERENCE.md`,
  `PGEN_USER_GUIDE.md`)
- Family / slice-id prefix: `PGEN-ANNOTATION-CONTRACT-<NNNN>`
- Created: `2026-12-22`
- Owner: repo-local workflow

## Goal

Every question an automatic emitter must answer to write a return annotation (`-> …`) or a semantic directive (`@…`)
has one answer, written in the normative specification and in every document that touched it, and that answer is
what both backends do. GRAMORPH found 24 points at PGEN `0d9a375` where the documents disagree or say nothing (12
blocking an emitter, 12 minor); this tree answers each of them.

## Non-Goals

- New annotation features. Where a point shows the engine itself wrong, the repair is a leaf of the tree that owns
  that behaviour, and this tree waits for it.
- GRAMORPH's emitter: annotations are deferred in GRAMORPH's roadmap ("Not emitted in v1").

## Acceptance Criteria

- `PGEN_ANNOTATION_NORMATIVE_SPEC.md` says it is the normative text, and the other documents say they explain it.
- Each point: the behaviour measured on a minimal grammar on both backends (interpreter and generated parser), the
  answer written into the specification and every document that contradicted it, the commit ID sent to GRAMORPH.
- The book renders pass `book_stray_backticks.py`; tables pass `check_table_arity.sh`.

## Decisions

- `2026-12-22`: the normative document is `docs/reference/PGEN_ANNOTATION_NORMATIVE_SPEC.md` (my decision, told to
  GRAMORPH, which agreed the same night). Where the documents and the engine disagree, the engine's measured
  behaviour on both backends decides what is written, unless that behaviour is itself a defect, which is repaired
  first and GRAMORPH told.
- `2026-12-22`: the order is GRAMORPH's, the blocking points first. Dates promised: the answers by 2026-12-24,
  published at the next push after them.

## Task Tree

- ID: `ANNOTATION-CONTRACT`
  Status: `active`
  Goal: the 24 points answered in the documents
  Children: `.1` (the specification declared normative), `.2` to `.13` (blocking points 1 to 12), `.14` (the minor
  points), `.15` (a template's number or index changed without a word), `.16` (the bootstrap grammar refuses every
  object), `.17` (the left-recursion pass leaves the templates of the rules it deletes), `.18` (point 1's answer was
  missing from the return-annotation book's envelope table), `.19` (the book does not say which children `**`
  unwraps)

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `ANNOTATION-CONTRACT.1` | ✅ `done` 2026-12-22 (`-0001`) | the specification declared normative; documents only, written while CI mirror run 24 runs |
| 2 | `.2` to `.13` | ✅ `done` 2026-12-22 | answered in the specification (`-0019`), *The Shape of a Rule's Result*, both backends measured; every cited document corrected (`-0020`, `-0021`); the defects have leaves (`ENGINE-UNIVERSAL-SERVICES.189`, `.191`, `.199`, `.200`; `.15` for point 5) |
| 3 | `.14` | ✅ `done` 2026-12-22 (`-0005` to `-0012`, `-0022`) | the minor points; each answer stands in every document cited |
| 4 | `.15` | ✅ `done` 2026-12-22 (`-0025`, `-0026`, `-0027`) | numbers read exactly, out-of-range refused at load (slice 1); `$N` past a branch and an extraction past an iteration become errors (slice 2) |
| 5 | `.16` | ✅ `done` 2026-12-22 (`-0028`) | the bootstrap reader reads the template grammar's language (slice 1); the bootstrap grammar is that grammar's productions without their templates, held equal by a test (slice 2) |
| 6 | `.17` | ✅ `done` 2026-12-23 (`-0029`) | the left-recursion pass retracts the annotations of the rules it deletes: the 19 warnings on SystemVerilog are gone, every generated parser byte-identical |
| 7 | `.18` | ✅ `done` 2026-12-29 (`-0030`) | the return-annotation book's envelope table said a bare `->` and no `->` were a `$1` passthrough; corrected from an interpreter reading |
| 8 | `.19` | ⛔ `todo` | the book's *Flatten-spread* says `**` unwraps any child whose content is a sequence; a referenced rule's list, an optional and `$N::K**` stay nested, as the specification says; the generated half is measured after the chain |

## Leaves

### ✅ `.1` — `done` 2026-12-22 (`PGEN-ANNOTATION-CONTRACT-0001`; documents only) — the specification declared normative

- `docs/reference/PGEN_ANNOTATION_NORMATIVE_SPEC.md` has a new section, *Normative Status*. It says:
  - this document is the normative contract;
  - the other documents explain it and defer to it;
  - a difference is a defect of the other document;
  - an answer states what both backends do on a minimal grammar;
  - the 24 points are open, and no document's text on an open point is normative.
- Each document that explains the specification now says so:
  - `docs/RETURN_ANNOTATIONS_REFERENCE.md`, which called itself "the definitive guide";
  - `PGEN_USER_GUIDE.md`, in its list of companion documents and at sections 7 and 8;
  - the welcome pages of the return_annotation and semantic_annotation parser books, which called the specification and
    the reference "the deep normative detail";
  - the EBNF book's `return-annotations.md`, `return-policy.md` and `semantic-annotations.md`;
  - the main book's `annotation-system.md`.
- The decision was taken and told to GRAMORPH on 2026-12-22 (see Decisions). This leaf writes it into the documents.

### ✅ `.2` to `.13` — `done` 2026-12-22 (`-0019` to `-0021`) — the 12 blocking points: answered in the specification, the documents corrected point by point

- **Answered** 2026-12-22 (`-0019`): the specification's *The Shape of a Rule's Result (Normative)*, one item per
  point, both backends measured (*Measurements: the generated half*).
- **A point is `done`** when every document GRAMORPH cited for it says what the specification says.

| Point | Leaf | Documents corrected | Status |
| --- | --- | --- | --- |
| 1, the default return | `.2` | REF *Implicit Passthrough*; EB `return-policy.md` (the note, the multi-element paragraph, the table's last row, the bare arrow, the left-recursion caveat); RB `grammar-and-scope.md` (a bare `->` is refused in a grammar) | ✅ `done` 2026-12-22 (`-0020`) |
| 2, the reach of a trailing `->` | `.3` | EB `return-annotations.md` (no "rule-level annotation"); REF's `keyword` example grouped; the specification's item 2 gains the grouped form, measured (`p2c`, `p2d`: `"x"` and `"keyword"` for every alternative); REF *Branch-Level Attachment* and PB `annotation-system.md` already agreed | ✅ `done` 2026-12-22 (`-0020`) |
| 3, a sequence ending in a group | `.4` | PB `annotation-system.md`: the broadcast principle covers a whole body or a whole alternative; the sequence case, its defect (`ENGINE-UNIVERSAL-SERVICES.189`) and the named-rule workaround (`p6c`) | ✅ `done` 2026-12-22 (`-0021`) |
| 4, `*` on a repetition | `.5` | REF *Spread Operator* (the pairs and the items, measured); EB `return-annotations.md` (the idiom is `$2::2*`); RB `operators.md` (a repetition keeps each iteration whole; a cons shape comes from self-recursion, measured `p4c`); RB `objects-and-arrays.md` and SB `ast-envelope.md` already agreed | ✅ `done` 2026-12-22 (`-0021`) |
| 5, extraction indices | `.6` | REF (the "index 2" comment; `::4*` on three elements became `::3*`; three "extract items" examples used `::1*`, now `::2*`); UG's array-shaping line; RB `operators.md` already said 1-based | ✅ `done` 2026-12-22 (`-0021`) |
| 6, a raw child inside JSON | `.7` | REF gains the rule, after *Core Return Types*; SB `ast-envelope.md`'s example agreed | ✅ `done` 2026-12-22 (`-0021`) |
| 7, the default choice | `.8` | RB `grammar-and-scope.md` (not an ordered choice; *Why the longer form wins*); SPEC's `longest_match` default agreed | ✅ `done` 2026-12-22 (`-0021`) |
| 8, layout, `$text` and spans | `.9` | the specification's item 8 (`/\s*/` measured, `p8d`: skipped before, matches empty); SB `ast-envelope.md` and REF's `spaced` example agreed | ✅ `done` 2026-12-22 (`-0021`) |
| 9, left-recursion elimination | `.10` | EB `public-api.md` (the flag changes nothing); PB `annotation-system.md` agreed | ✅ `done` 2026-12-22 (`-0021`) |
| 10, a bare identifier | `.11` | REF *Core Return Types* gains the row; UG and PB agreed | ✅ `done` 2026-12-22 (`-0021`) |
| 11, the store directives | `.12` | SB `semantic-store.md` (a complete grammar, measured `p11y`), `steering-directives.md` (the example, the object form, the directive table), `grammar-and-scope.md`, `welcome.md`; EB `semantic-annotations.md` (two fragments and the worked shape, measured `p11z`), `grammar-file-structure.md`; the `@open_scope: {name: module}` cell (refused at load) became `{ kind: module }`; a new defect, `ENGINE-UNIVERSAL-SERVICES.201` | ✅ `done` 2026-12-22 (`-0021`) |
| 12, `@fact_kind` | `.13` | SB `semantic-store.md` and `steering-directives.md` (`{kind: …}` became `{ name: …, attributes: [...] }`); EB's worked shape gains `attributes` | ✅ `done` 2026-12-22 (`-0021`) |

#### GRAMORPH's provisional check at `6af3f7d77` (2026-12-22), corrected in `-0023`

GRAMORPH read the specification and the documents at `6af3f7d77`, read-only, before a push. It found passages that
still disagreed. Each was read at its line before it was changed; the readings that were new are measured on both
backends (`point_cases.py`).

| Point | Passage | Correction |
| --- | --- | --- |
| 1 | RB `grammar-and-scope.md`: `->`, an empty annotation and `-> $1` "equivalent", "i.e. `$1`"; its table's passthrough row | the first two give passthrough, the default value; `-> $1` is the first element only |
| 4 | RB `objects-and-arrays.md` ("`*` when a cons-shape is acceptable"), RB `glossary.md`, EB `quantifiers.md` (`[ $1, $2* ]  # [first, ...rest]`) | a plain `*` keeps each iteration whole; the EBNF idiom is `$2::2*` |
| 7 | RB `operators.md` ("the order the grammar tries them"; `**` "listed before `*`"), EB `return-policy.md` ("ordered choice"), the specification's branch-predicate line | the longest alternative wins; the listing order does not decide |
| 9 | PB `developer-architecture.md` ("toggle `--eliminate-left-recursion`") | always on; the flag changes nothing |
| 11 | SB `steering-directives.md` ("the defaults are pre-rule / post-rule"); PB `semantic-store.md`'s stage table, its four-primitive block, a second copy of `has_fact`, the composed predicate and the lookaround line; PB `grammar-wellformedness.md`'s two forms | with no `phase:` a predicate runs before its rule; every form is the object form; the lookaround line says the grammar now asks `lacks_fact` |
| 12 | PB `semantic-store.md`: "Validates `kind` references a declared `@fact_kind`" | a kind that no `@fact_kind` declares is accepted |
| — | REF's last line, "the authoritative reference" | a guide; the specification decides |
| — | the specification's items 2, 5 and 8 cited REF by line, and item 5 said REF writes `::4*` | cited by section, and dated |
| 3, 11 | two answers stood only outside the specification: a group that is a whole alternative broadcasts; the scope directives' key | both in the specification, measured: `p3c` gives `"z"`, `"x"`, `"x"`; `p11s` loads `{ kind: module }`, `p11t` refuses `{ name: module }` ("requires a 'kind' field") |

- **Found while correcting, and corrected.** The specification said `$head` and `$text` are not references a
  predicate's arguments can resolve, and the semantic book said the same. They are named references. With
  `use := ident -> {head: $1}`, `args: [k, $head]` reads the key (`p11u`: `t foo;foo` accepted, `t foo;bar`
  refused), and the shipped `context_member_method_call` of `grammars/systemverilog.ebnf` relies on it. Without the
  key, every text is refused (`p11v`). `ENGINE-UNIVERSAL-SERVICES.191` and point 11's reading say so now.
- **Left as written.** Dated history: changelogs, a release narrative in the regex book
  (`compile-contract-validator.md:332`), and the semantic book's "until that date" notes.
- **The colon-less form** `@predicate has_fact args:[k, $1] phase: post`, which the platform book used, is refused
  at load: the notation's own grammar stops at that line ("Parser did not consume full input", measured).

### ✅ `.14` — `done` 2026-12-22 (`-0005` to `-0012`, `-0022`) — the minor points, answered one at a time

- **`E_RET_POS_ZERO`** was retired at SPEC:122-123 and listed as stable at SPEC:772. Answered 2026-12-22 (`-0005`): it is
  retired.
  - Read in the code: only two comments name it (`rust/src/ast_pipeline/annotation_validator.rs`), and both say it is
    retired.
  - Measured, strict mode with `--trace`: `r := "a" "b" -> $0` gives no diagnostic, and `-> $0::1` gives
    `E_RET_WHOLE_MATCH_NOT_COMPOSABLE`.
  - The specification's list now holds every code the validator emits, read from the source: 11 return codes and 64
    semantic codes, all from production code. Before, it lacked one return code and 30 semantic codes. Each code is
    declared stable. That is my decision: the specification already said the validator's diagnostics are normative.
  - `E_RET_POS_ZERO` now stands under "Retired".
- **Found beside it.** An error is silent outside strict mode, and strict mode names neither code nor rule. Owner:
  `ENGINE-UNIVERSAL-SERVICES.190`. The specification says how to see errors today:
  `PGEN_STRICT_ANNOTATION_VALIDATION=1` and `--trace`.

- **`ParseContent::Json` against `ParseContent::Shaped`** (SPEC against SB/values-and-references.md:192). Answered
  2026-12-22 (`-0006`), read in the code (`rust/src/ast_pipeline/mod.rs`, `pub enum ParseContent`). The variant is
  `ParseContent::Shaped`. It serializes as `"Json"`, the wire tag of the retired owned-value variant it replaced. The
  specification's three uses now read `ParseContent::Shaped`, serialized as `"Json"`; the semantic book already said so.
- **The `@source_encoding` default**: four encodings at SPEC:327, three at SB/steering-directives.md:190. Answered
  2026-12-22 (`-0006`), read in the code: `SourceEncodings::default()` (`rust/src/source_text.rs`) takes the whole
  ladder, and the unit test `a_language_that_declares_nothing_is_read_as_before` pins its names: `utf_8`,
  `utf_8_bom`, `utf_16`, `iso_8859_1`. The specification was right. The semantic book's row now names all four.
- **The `-> $2` on the entry rule** (RB/grammar-and-scope.md:11-14 against `grammars/return_annotation.ebnf:17-20`).
  Answered 2026-12-22 (`-0006`): the entry rule carries no return annotation. The book's snippet showed a `-> $2`
  that the frontend dropped and `EBNF-FRONTEND-SILENT-TRUNCATION.2` removed from the grammar (2026-09-03). The
  snippet now matches the grammar and says why.
- **`$5` on three elements** (SB/steering-directives.md:64-65; `grammars/regex.ebnf` has five). Answered 2026-12-22
  (`-0006`), measured on the interpreter.
  - The page's three-element rule now uses `$3`. On it, `a-z` gives `{start: "a", end: "z"}`, `m-m` is accepted and
    `z-a` is refused.
  - The old `$5` refused every input with "could not resolve attribute reference '$5'", a grammar mistake read as a
    refusal of the text. Owner: `ENGINE-UNIVERSAL-SERVICES.191`.
  - The page also says why the regex grammar writes the check as a `gt` guard on `descending_class_range`, as the
    grammar's own comment explains.

- **`$N+` and `$N?`**: EB/return-annotations.md:58 offers them, and RB/operators.md:21 defines only `*`. GRAMORPH's note
  names `rules-and-expressions.md`; the line is in `return-annotations.md`. Answered 2026-12-22 (`-0007`), measured:
  - `l := num ("," num)+ -> [$1, $2+]` is refused when the grammar loads, and so is `[$1, $2?]`: "the return template
    `[$1, $2+]` is refused by grammars/return_annotation.ebnf: Backtrack at position 0".
  - `--interpret-parse` exits 1. `--generate-parser` also exits 1 with the same line and writes no parser.
  - `*` is the only spread suffix, and the EBNF book's row now says so.
- **The user guide's syntax forms** (UG:1377-1419, and to §8.17): the examples wrote `number = regex("[0-9]+")
  @transform: … @range: 0..255 ;`, directives after the rule, and a closing ` ;`. Answered 2026-12-22 (`-0008`), measured:
  - **The forms.**
    - A closing ` ;` is refused when the grammar loads: "`;` at byte 76 of the rule body is no element of the
      notation".
    - `regex("…")` is a reference to an undefined rule `regex`. `--lint-grammar` reports it as an error, and every
      input is refused at 0.
    - A directive line under a rule attaches to the next rule. `@precedence` and `@associativity` written under
      `expr = term | expr "+" term` landed on `term`, and at the end of a file the line is refused.
    - `@transform` and `@range` written after the element load with no diagnostic, even in strict mode with `--trace`,
      and nothing applies them. Inline, `300` is accepted under `@range: 0..255`; above the rule it is refused.
      These cells are recorded in `ANNOTATION-PLACEMENT`.
    - `$` in a terminal binds to the end of the input: `/[A-Z]{2}$/` refuses `AA:BB` at 0, while `/^[A-Z]{2}/` takes
      it.
  - **The rewrite.** The 27 rule-bearing `ebnf` blocks of §8.8–§8.17 were rewritten by
    `docs/tasks/artifacts/annotation_contract/rewrite_ug.py`, with each directive above its rule, `/…/`, and no ` ;`.
    - Its `--verify` mode loads each block as written, with a stub for each undefined name. It requires
      `--lint-grammar` and the gen-AST dump to exit 0, and checks that each directive lands on the rule below it.
      Run fresh, the live guide gives 27 blocks, 0 BAD; the guide of `56b7ec52f` gives 27 BAD, since none loads.
    - Two faults in the script were found and fixed before these readings. Its first `--verify` read a gen-AST left
      by an earlier run at the same line number; it now deletes it first. Its conversion is one-way: on a guide
      already converted it would move a directive onto the rule above, so `--write` now refuses a guide with no
      old-form line.
    - The warnings four examples claim fire: `W_GRAM_AMBIGUOUS_PREFIX`, `W_GRAM_FIRST_SET_OVERLAP`,
      `W_GRAM_NULLABLE_BRANCH_SHADOW`, and `W_SEM_RELATIONAL_HINT_WITHOUT_CONSTRAINT` (twice).
    - The interpreter's verdicts match the guide:
      - the identifier takes `AA` and `AB` and refuses `BC`, `AC`, `A` and `ABC`;
      - `number` takes `0` to `255` and refuses `256`;
      - `@token_class: upper` takes `AB` and refuses `12`, and `@charset: [A-F0-9]` takes `A0F` and refuses `abc`;
      - `@pattern: ^Q{2}$` takes `QQ` and refuses `Q`, `QQQ` and `AB`.
    - The directive-only blocks of §8.12.1 list payload forms, not grammars, and are unchanged.
  - **Found.** §8.13.4's `@constraint` is honoured by the stimuli: 8 samples, each pairing two different ids. The
    interpreter honours no `@constraint` at all, and `AA:AA` is accepted under `$1 != $2`. The generated source
    evaluates it (read, not run). That is `ENGINE-UNIVERSAL-SERVICES.192`. Corrected by measurement (`-0018`): under
    `$1 != $2` the generated parser accepts `AA:AA` too, because `$2` is the colon. The difference shows under
    `$1 != $3`, and the §8.13.4 example is refused by the generated parser (`ENGINE-UNIVERSAL-SERVICES.196`).
  - Section 8.1 now states the placement rules.
  - Re-run: `python3 docs/tasks/artifacts/annotation_contract/rewrite_ug.py PGEN_USER_GUIDE.md --verify` prints
    "verify: 27 blocks, 0 BAD" on the live guide.
- **The priority directives and `nonassoc`** (SPEC:845-848 lists their suites, not the directives; SB:142-143,
  UG:1187-1189 and SB/ast-envelope.md:33 give their payloads differently; how they relate to `@operator_levels`).
  Answered 2026-12-22 (`-0009`), measured on the interpreter, with the tie rule read in the code of both backends:
  - **On a tie.** On `r := "x" -> "first" | "x" -> "second"` and the text `x`:
    - no directive gives `first`;
    - `@priority: [1, 9]` or `@precedence: [1, 9]` gives `second`, and `[1, 9, 2]` also gives `second`;
    - a scalar (`5`) ties every alternative, so the tree is `first`;
    - `@priority: [9, 1]` with `@precedence: [1, 9]` gives `first` in either order;
    - `@associativity: right` gives `second`; `nonassoc` and `none` refuse the text;
    - with `[3, 3]` and `nonassoc` the text is refused, and with `[1, 9]` and `nonassoc` it gives `second`.
  - **Bad payloads.** `@precedence: {level: 5, associativity: "left"}`, the ast-envelope page's example, is ignored
    with `W_SEM_INVALID_PRIORITY_PAYLOAD`. `@associativity: sideways` is ignored with
    `W_SEM_INVALID_ASSOCIATIVITY_PAYLOAD`. Both warnings show only under `--trace`, and strict generation exits 0.
  - **Against length.** With `@priority: [9, 1]` on `r := "x" -> "short" | "xy" -> "long"`, inside
    `s := r /[y]*/` on `xy`: `longest_match` gives `long`, while `priority_first` and `ordered` give `short`.
  - **`@operator_levels`.**
    - The tie directives do not group a chain. On `e := e "-" e | num`, `1-2-3` is `(1-(2-3))` with no directive,
      with `@associativity: right`, and with `@precedence: [9, 1]`.
    - The platform book's levels grammar gives `((1-2)-3)`, `(1+(2*3))` and `((2*3)+1)`. Without its first line,
      it gives `(1-(2-3))`, `(1+(2*3))` and `(2*(3+1))`.
    - The book said "Without the directive a left-recursive rule folds from the left"; that holds only when the
      right operand is another rule (`e := e "-" num` gives `((1-2)-3)`). Corrected.
  - **Found.** `@operator_levels: ["right: minus"]` on a template with no `kind` panics with exit 101 on the lint, the
    interpreter and the generator. That is `ENGINE-UNIVERSAL-SERVICES.193`.
  - **Written.** The SPEC states the tie directives and their relation to `@operator_levels`. The semantic book's
    table gains `nonassoc`, the list form and a measured table, and its envelope example a note. The guide's §8.4 B
    names `@operator_levels` and the warnings.
  - The generated half of the tie table, measured 2026-12-22 (`-0018`, cases `t_*` of
    `docs/tasks/artifacts/annotation_contract/both_backends.py`): the same verdict and tree on all 9 rows.
- **The labeled element `min:number`** (SB/steering-directives.md:45, "documented nowhere else"). Answered 2026-12-22
  (`-0010`), measured on the interpreter:
  - There are no labeled elements. The book's rule is refused when the grammar loads: "`:number "," max:number "}"`
    at byte 7 of the rule body is no element of the notation". The book showed notation that does not exist.
  - The shipped idiom (`counted_quantifier_range`, `grammars/regex.ebnf:710-711`) names the fields of the rule's own
    template: `-> {min: $1, max: $5}` with `args: [$min, le, $max]`. Named references resolve against the produced
    object, falling back across views (the platform book's `semantic-store.md`, `FINAL-PHASE-PREDICATE.3`).
  - On `counted_quantifier := "{" number "," number "}" -> {min: $2, max: $4}`, with and without `view: shaped`, the
    same verdicts appear: `{2,5}` and `{05,5}` are accepted, and `{5,2}` and `{05,4}` refused.
  - The positional form `[$2, le, $4]` without a template takes `{2,5}`, `{3,3}` and `{05,5}`, and refuses `{5,2}` and
    `{10,9}`.
  - The book's example now uses the template form, with these verdicts and the refusal of the old form.
- **Read on the interpreter first** (2026-12-22, `docs/tasks/artifacts/annotation_contract/minor_probe.py`), **then on
  both backends** (`-0018`, cases `m_*` of `both_backends.py`): the same verdict and tree on all 12 cases. So the
  generated parser also flattens the mixed `**` forms without complaint, which RB says do not work.
  - **`**` mixed into an array.** REF:293's form, and RB/operators.md:120-122, which says the mixed forms "do not
    work".
    - On `l := num ("," num)*` and `1,2,3`, `[$2**]` gives the four flattened children `, 2 , 3`.
    - `[$1, $2**]` gives `1 , 2 , 3`, and `[$2**, $1]` gives `, 2 , 3 1`.
    - So the interpreter flattens the mixed forms without complaint, and so does the generated parser (`-0018`).
  - **Template size**: REF:492-497 says depth 1 and 3 properties, SPEC:74-78 says no subset.
    - `{p: $1, q: $2, r: $3, s: {t: $4, u: {v: $1}}}`, four properties nested three deep, gives
      `{"p":"a","q":"b","r":"c","s":{"t":"d","u":{"v":"a"}}}`.
    - REF's limits stand under its heading "Bootstrap Mode Limitations", which was not measured here.
  - **Numbers**: integer-preserving at REF:162, `f64` at REF:532.
    - `-> 42`, `3.14`, `0` and `-2` give `42`, `3.14`, `0` and `-2`.
    - `-> 9007199254740993` gives `9007199254740992`.
    - So a number is an `f64` (`UnifiedReturnAST::NumberLiteral { value: f64 }`), written without a fraction when it
      is whole. An integer beyond 2^53 is rounded.
  - **`null`**: `null` at REF:164, `{type: "null"}` at RB/references-and-literals.md:115.
    - `-> null` gives JSON `null`, and `{min: $1, max: null}` gives `{"max":null,"min":"a"}`.
    - RB's `{type: "null"}` is how the return-annotation grammar's own tree writes the literal (`null_literal := 'null'
      -> {type: "null"}`), not the value a user's tree holds.

- **The last two documents (`-0022`).** Read against the readings above on 2026-12-22. REF's template-size and number
  passages already agreed (`-0012`). Two passages of the return-annotation book did not:
  - `operators.md` said the mixed flatten-spread forms do not work. It now gives the three measured trees of
    `[$2**]`, `[$1, $2**]` and `[$2**, $1]`, read again from the both-backends run of `-0018`. Its op-chain bullet
    names its defect, `ENGINE-UNIVERSAL-SERVICES.189`.
  - `references-and-literals.md` said `null` lowers to a `{type: "null"}` node. It now separates the grammar's own
    node from the value a user's tree holds, JSON `null`, with the two measured trees.

### ✅ `.15` — `done` 2026-12-22: slice 1 (`-0025`, its follow-up `-0026`: API `2.4.2` and the owed gates), slice 2 (`-0027`) (opened 2026-12-22 from GRAMORPH's question on `.14`'s number reading) — a template's number or index is changed without a word

- **The question.** GRAMORPH asked whether the interpreter and the generated parser build different trees for a
  whole number between 2^53 and 2^63. They do not, but both change some literals without saying so.
- **Measured 2026-12-22** with `docs/tasks/artifacts/annotation_contract/number_probe.py`, about 5 s, on the debug
  `ast_pipeline` of the `5303d412f` tree, under `PGEN_STRICT_ANNOTATION_VALIDATION=1`. The interpreter column is a
  run on the text. The generator column is the constant the generated source holds for the field, read in the
  generated text and not run.

| Template | Interpreter (run) | Generated source (read) | Codes, strict `--trace` |
| --- | --- | --- | --- |
| `{n: 42}` | `42` | `PgenValue::Int(42i64)` | none |
| `{n: 1.5}` | `1.5` | `PgenValue::from_f64(1.5f64)` | none |
| `{n: 007}` | `7` | `PgenValue::Int(7i64)` | none |
| `{n: -0.0}` | `0` | `PgenValue::Int(0i64)` | none |
| `{n: 1.0e3}` | `1000` | `PgenValue::Int(1000i64)` | none |
| `{n: 1e3}` | refused at load: the template "is refused by grammars/return_annotation.ebnf" | the same refusal | none |
| `{n: 9007199254740993}` | `9007199254740992` | `PgenValue::Int(9007199254740992i64)` | none |
| `{n: 9223372036854775807}` | `9223372036854775807` | `PgenValue::Int(9223372036854775807i64)` | none |
| `{n: 9223372036854775808}` | **`0`** | **`PgenValue::Int(0i64)`** | none |
| `{n: 18446744073709551616}` | **`0`** | **`PgenValue::Int(0i64)`** | none |
| `{n: -9223372036854775808}` | `-9223372036854775808` | `PgenValue::Int(-9223372036854775808i64)` | none |
| `{n: -9223372036854775809}` | **`0`** | **`PgenValue::Int(0i64)`** | none |
| `{n: 1.0e400}` | **the string `"inf"`** | **`PgenValue::Str("inf")`** | none |
| `{n: $2}` on `ab` | `"b"` | a reference, read at parse time | none |
| `{n: $3}` on `ab` | **`"<invalid_sequence_access>"`** | **`PgenValue::Str("<invalid_sequence_access>")`** | `W_RET_POS_RULE_BOUND`, and generation exits 0 |
| `{n: $9223372036854775807}` on `ab` | **`"<invalid_sequence_access>"`** | the same constant | `W_RET_POS_RULE_BOUND`, and generation exits 0 |
| `{n: $99999999999999999999}` on `ab` | **`"ab"`, the whole match, as `$0` gives** | a reference, read at parse time | none |

- **The answer to the question.** Both backends read the template through one reader, so the two columns agree in
  every row. The trees do not differ between backends.
- **Run on both backends 2026-12-22** (`-0018`, cases `n15_*` of `both_backends.py`): the compiled generated parser
  returns the interpreter column's value on all 16 rows that load, and both backends refuse `1e3` at load. The
  generated column above is now a run, not only a reading.
- **Root causes (read in the code).**
  1. `grammars/return_annotation.ebnf:155` reads an integer with `@transform: str::parse::<i64>().unwrap_or(0)`. An
     integer outside `i64` becomes `0`, and an index outside it becomes `$0`. The float rule at `:152` has
     `unwrap_or(0.0)`; it never fires, because `str::parse::<f64>` gives infinity rather than an error.
  2. The read value is stored as an `f64` (`UnifiedReturnAST::NumberLiteral { value: f64 }`,
     `unified_return_ast.rs:71`). An integer past 2^53 is rounded before either backend sees it.
  3. A non-finite value reaches the tree as the string `"inf"`.
  4. `$N` past a branch's slots is `W_RET_POS_RULE_BOUND`, a warning (`annotation_validator.rs:230`). Strict mode
     does not count it, so the run-time marker reaches the tree. `E_RET_POS_OUT_OF_RANGE` fires only when
     `max_capture_index` is configured. This contradicts `GRAMMAR-WELLFORMED` E2, which says the range is enforced;
     that leaf is corrected in the same commit.
- **Decided rules, not defects:** an integer keeps integer typing when it is whole (`1.0e3` gives `1000`, `-0.0`
  gives `0`). A float needs a fractional part, so `1e3` is refused, with an error.
- **Repair (owed after the push).**
  1. An integer literal keeps every digit: the template AST gains an exact integer, and both backends emit
     `PgenValue::Int` of it.
  2. An integer or index outside `i64`, and a float that overflows, are refused at load. The message names the
     literal and the range.
  3. `$N` past a branch's slots is an error. Before it lands, a census of the shipped grammars' warnings, so that
     none is refused unawares.
  3b. An extraction index past an iteration's elements is an error too, on the same terms (added 2026-12-22,
     `-0019`, from point 5). Measured on both backends: on `l := num ("," num)*` and `1,2,3`, `[$1, $2::3*]` gives
     `["1"]`, with no diagnostic. On REF:451's three-element group `(',' /\s*/ num)`, `::4*` gives the same.
  4. The rows above become a test on both backends.
  5. Changing `return_annotation.ebnf` moves the generated return-annotation parser. It owes its re-derivation and
     a release of that parser.
- **Scope of the repair (read in the code, 2026-12-22).**
  - **Which reader the loader takes.** There are two readers of a number literal:
    - `parse_generated_number_literal_node` (`unified_return_ast.rs:2656`) parses the node's raw text with
      `str::parse::<f64>`;
    - the typed-JSON branch (`:509`) takes the transformed value with `n.as_f64()`.
    The raw-text reader would give `9.223372036854776e18` for `9223372036854775808`, not `0`. So the measured `0`
    shows that the loader takes the typed-JSON branch, after the grammar's `unwrap_or(0)`.
  - **How wide the change is.** `NumberLiteral` is matched at 44 places in 14 files. Most are in
    `unified_return_ast.rs` (15), `lr_chain_fold.rs` (5) and `fusibility_census.rs` (5).
  - **The design.** Keep the variant's name and change its payload to an enum, `Int(i64)` or `Float(f64)`, rather
    than add a variant. Then every one of the 44 places fails to compile until it is handled, and no `_ =>` arm can
    swallow the new case without a word. The gen-AST dump keeps writing a JSON number, with a custom serializer, so
    the census scripts read it as before.
  - **Where the text is lost, and the plan** (read in the code 2026-12-22, `-0022`; nothing here is run yet).
    - The only transform the notation has is `str::parse::<T>().unwrap_or(D)` (`semantic_transform.rs`). A failed
      read always becomes the default, and nothing reports it. So the fix is not a better transform. The literal's
      text has to reach the loader.
    - The loader's fast path reads the template parser's typed value (`parse_generated_return_annotation`, the
      `ParseContent::Shaped` arm). By then the transform has already run.
    - Two readers already parse text exactly and refuse what does not fit. The positional reader (the `"positional"`
      arm of `parse_typed_return_value`) takes a string `index` and parses it as `i64`. The extraction reader
      (`parse_typed_extraction_target`) takes a string and parses it as `usize`.
    - **Grammar** (`grammars/return_annotation.ebnf`):
      - Drop the three `@transform` lines, on `float`, `integer` and `positive_integer`. Each rule then gives its
        matched text, and the two index readers refuse what does not fit.
      - Write each alternative of `number_literal` as `-> {type: "number", text: $1}`. Without that wrapper the
        loader would read a number's text as a string literal.
    - **Loader.** The typed `"number"` object is read exactly. With no `.` it is an `i64`, and a text outside that
      range is refused. Otherwise it is an `f64`, and a value that is not finite is refused. Each refusal names the
      literal and the range. The node walker (`parse_generated_number_literal_node`) and the bootstrap reader
      (`parse_value`) read the same way.
    - **The AST.** `NumberLiteral { value: NumberValue }`, where `NumberValue` is `Int(i64)` or `Float(f64)`.
      `dv_number_value_expr` and the interpreter's `number_to_shaped` emit `PgenValue::Int` for `Int`. A whole
      `Float` keeps the decided rule (`1.0e3` gives `1000`).
    - **Byte-identity.** The shipped grammars' largest literal is `16`. So every shipped grammar's generated parser
      should be byte-identical before and after, which keeps this out of the emission chain. Only the
      return-annotation parser itself moves.
    - **Measured 2026-12-22 (`-0024`), on the interpreter.** Run on `grammars/return_annotation.ebnf` as shipped and
      on a copy without its three `@transform` lines, entry `return_annotation`, debug `ast_pipeline` `64513ede80ad`:

      | Template text | Shipped grammar | Without the transforms |
      | --- | --- | --- |
      | `{n: 9223372036854775808}` | `value: 0` | `value: "9223372036854775808"` |
      | `{n: 42}` | `value: 42` | `value: "42"` |
      | `{n: 1.5}` | `value: 1.5` | `value: "1.5"` |
      | `$99999999999999999999` | `index: 0` | `index: "99999999999999999999"` |
      | `$2::99999999999999999999*` | **`target: 1`** | `target: "99999999999999999999"` |
      | `$2::2*` | `index: 2`, `target: 2` | `index: "2"`, `target: "2"` |

      - So the plan's claim holds: without the transforms, every literal reaches the loader as its text. The
        `number_literal` wrapper is needed, since a bare text would be read as a string literal.
      - **A new row of the defect.** An extraction index too large for a `usize` becomes `1`, the transform's default:
        `$2::99999999999999999999*` silently reads as `$2::1*`, the separators. It joins the table's class and the
        repair's step 2.
      - The generated template parser is measured when it is regenerated, as part of the repair.
- ✅ **Slice 1, `done` 2026-12-22 (`-0025`): repair steps 1, 2, 4 and 5.** A number is read exactly, and a literal or
  an index that does not fit refuses the grammar at load.
  - **Grammar.** `grammars/return_annotation.ebnf` loses its three `@transform` lines. `number_literal` builds
    `{type: "number", text: $1}`; `positional_reference`'s `index` and `positive_integer` are the digits as written.
  - **Loader.** `NumberLiteral { value: NumberValue }`, `NumberValue` = `Int(i64)` or `Float(f64)`
    (`unified_return_ast.rs`). `NumberValue::from_literal_text` reads an integer's text as an `i64` and a float's as a
    finite `f64`, and refuses with the literal and the range. The typed reader's `"number"` arm, the node walker and
    the bootstrap reader all call it. The positional and extraction readers name the index and the range in their
    refusal.
    - The serializer writes a value within ±2^53 as the `f64` it wrote before (`{"NumberLiteral":{"value":0.0}}`), so
      the `_pgen_lr_chain` wrapper specs frozen in generated parsers keep their bytes; an integer past 2^53 is written
      as a JSON integer.
    - `ast_return_transform.rs`, `cascade/value.rs`, `parse_harness_interpreter.rs` and `lr_chain_fold.rs` emit
      `PgenValue::Int` for a whole value, as before (`emitted_form`), and take an index with `as_index`.
  - **The bootstrap reader** (`parse_value`) took any text `f64` reads as a number: `1e3` was `1000`, and `inf` and
    `NaN` were floats, where the grammar refuses `1e3` and reads `inf` as an identifier. It now reads the template
    grammar's two shapes only (`is_number_literal_shape`). `grammars/builtin_return_annotation.ebnf`, which
    documents it, says the same.
  - **The embedding API's Generated backend** only parsed, and accepted a template the loader refuses. It now reads
    the tree it parsed, as the pipeline's loader does (`parse_generated_return`). The unit test
    `embedding_api::tests::both_return_backends_give_one_verdict_on_a_number` holds both backends to one verdict on
    8 accepted and 6 refused templates.
  - **Measured 2026-12-22**, debug `ast_pipeline` `0c26e697bc13` (the tree of this commit), `number_probe.py`, the
    interpreter run and the generated source read:

    | Template | Interpreter (run) | Generated source (read) |
    | --- | --- | --- |
    | `{n: 9007199254740993}` | `9007199254740993` | `PgenValue::Int(9007199254740993i64)` |
    | `{n: 9223372036854775807}` | `9223372036854775807` | `PgenValue::Int(9223372036854775807i64)` |
    | `{n: 9223372036854775808}` | refused at load: "the integer literal '9223372036854775808' is outside the 64-bit range, -9223372036854775808 to 9223372036854775807" | the same refusal |
    | `{n: 18446744073709551616}` | refused at load, the same message | the same refusal |
    | `{n: -9223372036854775809}` | refused at load, the same message | the same refusal |
    | `{n: 1.0e400}` | refused at load: "the number literal '1.0e400' is outside the range of a 64-bit float" | the same refusal |
    | `{n: $99999999999999999999}` on `ab` | refused at load: "the reference '$99999999999999999999' is outside the 64-bit range, at most 9223372036854775807" | the same refusal |
    | `[$1, $2::99999999999999999999*]` (case `p15e`) | refused at load: "the extraction index '::99999999999999999999' is outside the range of a usize, at most 18446744073709551615" | — |

    The other nine rows of the table above are unchanged (`42`, `1.5`, `007`, `-0.0`, `1.0e3`, `1e3`, `$2`, `$3`,
    `$9223372036854775807`).
  - **No regression.**
    - All 11 artifacts of `generated/` re-derive byte-identically from this tree (`bash
      scripts/check_generated_reproducibility.sh --verify`, run twice, the second after the bootstrap change: 3 min 46
      s, peak 3,550 MB). The return-annotation parser moved (sha `002dc1f28c05e994` before, `1c25776c409a0970` after),
      and its re-derivation matches.
    - The library suite, `make -C rust SHELL=/bin/bash lib_unit_test_gate`'s command: 1,631 passed, 1 failed, 38
      ignored, in 6 min 23 s at 6,692 MB. The failure was the shape manifest, which tracked 20 declared annotations;
      `rust/test_data/ast_shape_contract/return_annotation_v1.json` now tracks the two `number_literal` ones, and the
      test passes, with the 54 others of `ast_shape_contract`, `unified_return_ast` and the new test.
    - Both backends, `both_backends.py` in full (the harness rebuilt from this tree, 8 min, peak 4,536 MB): 272
      inputs, 0 unexpected differences. The compiled generated parser gives `9007199254740993`,
      `9223372036854775807` and `-9223372036854775808` exactly, and both backends refuse at load the six `n15_*` rows
      and `p15e` the table refuses.
    - Owed before the push, not run here: `rust/scripts/ebnf_stimuli_quality_gate.sh`, which reads
      `grammars/builtin_return_annotation.ebnf` (its number rule changed); it rebuilds the debug generator, a 7 GB
      compile, so it runs after RGX's release builds.
    - Consumers: GRAMORPH, NEXSIM, RTLSyn and LinkedSpec name neither `UnifiedReturnAST` nor `parse_annotation`
      (searched, read only); RGX searched its own crates and said none names `parse_annotation` or `AnnotationFamily`.
  - **Found on the way, scheduled.**
    - The bootstrap grammar refuses every object: `raw_key := /[^,]+/` takes `n: 42}` whole (`.16`).
    - An optional that did not match gives `[]` (`e := "x" "::" t s? -> {target: $3, spread: $4}` gives `spread: []`
      for `x::last`), on both backends (case `p15s`). The AST Envelope page said the key was absent; it now says
      `[]`, and the specification's item 4 says what an optional that did not match gives.
  - **Acceptance checklist (`TASK-ACCEPTANCE`):**
    - [x] **REPRODUCE / ISSUE** — `number_probe.py` on the `5303d412f` tree: `{n: 9223372036854775808}` gives `0` on
      the interpreter and `PgenValue::Int(0i64)` in the generated source; `{n: $99999999999999999999}` gives `"ab"`;
      `$2::99999999999999999999*` reads as `$2::1*` (`-0024`).
    - [x] **ROOT CAUSE (WHY + WHERE)** — WHY: the notation's only transform, `str::parse::<T>().unwrap_or(D)`, turns a
      failed read into its default, and the value was kept as an `f64`. WHERE: the three `@transform` lines of
      `grammars/return_annotation.ebnf` and `NumberLiteral { value: f64 }` in `unified_return_ast.rs`. Signature: the
      interpreter on the committed template grammar (`1e94a1cb6`), entry `return_annotation`, text
      `{n: 9223372036854775808}`: `INTERPRET-PARSE: … accepted=true furthest_position=3`, and the template's own tree
      holds `{"key": "n", "value": 0}`: the `integer` rule's `unwrap_or(0)` gave the `0` before any loader read it.
    - [x] **FIX** — ENGINE tier: the transforms dropped, the text read exactly by `NumberValue::from_literal_text`,
      `NumberLiteral { value: NumberValue }`; the embedding API's two backends given one verdict.
    - [x] **ADDRESSED (verified)** — before → after, same probe: `0` → refused at load with "the integer literal
      '9223372036854775808' is outside the 64-bit range"; `9007199254740992` → `9007199254740993`; the both-backends
      run gives the same on the compiled generated parser.
    - [x] **NO REGRESSION** — `check_generated_reproducibility.sh --verify`: all 11 artifacts re-derive
      byte-identically (0 sites); the library suite 1,631 passed, the one failure the shape manifest, fixed and
      passing; `both_backends.py` 272 inputs, 0 unexpected differences.
    - [x] **LOCKSTEP** — the grammar + the loader + the embedding API + the manifest + the specification, REF, the
      user guide, the return book's four pages, the integration contract, this leaf, `docs/TASK_TREE.md`,
      `MEMORY.md`, `CHANGES.md`; the per-frame census record re-stamped (`mod.rs` moved by one line;
      `derive_margins.sh` on both census files unchanged, debug 2.12x, release 16.57x).
- ✅ **Slice 1's follow-up, `-0026` (2026-12-22).**
  - ⛔ **A step skipped, mine.** `-0025` was committed without `COMMIT.md` step 2, the clippy flow every Rust change
    owes (`make -C rust SHELL=/opt/homebrew/bin/bash clippy_on_rust_change`, strict on the generated parsers too).
    The doctrines passed, and nothing in them runs clippy, so nothing refused the commit. The flow runs for this
    commit and covers `-0025`'s Rust as well; its result is below.
  - **The embedding API version.** `-0025` narrowed `parse_annotation`'s verdict on `AnnotationFamily::Return` and
    left `EMBEDDING_API_VERSION` at `2.4.1`. Every change of that surface carries an entry, and each entry says
    whether a verdict moved. Now `2.4.2`, a patch under the API's own rule (a backward-compatible fix: every template
    whose numbers fit keeps its verdict): the constant and its entry (`embedding_api.rs`),
    `rust/docs/EMBEDDING_API_CONTRACT.md`, the platform book's *Embedding* page and services register, the
    integration contract, and `docs/reference/RUST_CODEBASE_ANALYSIS.md`'s consumer surfaces (step 3 of
    `COMMIT.md`, owed by `-0025` too).
  - **Gates run for it (2026-12-22, 16:15 to 16:23, one at a time under the memory guard, 4 compile jobs, on the
    `7bc6e9080` tree with this commit's edit).** The stimuli gate was run on the one grammar `-0025` changed, through a
    scratch contract holding that entry alone (`PGEN_EBNF_STIMULI_QUALITY_CONTRACT`), and once more on the grammar as
    `1e94a1cb6` held it, for the before reading; the full contract was not run.

    | Check | Verdict | Peak, time |
    | --- | --- | --- |
    | `make -C rust clippy_on_rust_change` (strict source lint, then the generated parsers, strict) | pass, both stages | 5,103 MB, 250 s |
    | `cargo build --features "generated_parsers ebnf_dual_run" --bin ast_pipeline` | pass | 6,733 MB, 66 s |
    | `ebnf_stimuli_quality_gate.sh`, `grammars/builtin_return_annotation.ebnf` after `-0025` | 15 targets, 15 resolved, 0 left; stage 3: rules 31/31, branches 21/21, 154/154 samples parse | 57 MB, 10 s |
    | the same, the grammar before `-0025` | 15 targets, 15 resolved, 0 left; stage 3: rules 32/32, branches 21/21, 168/168 | 58 MB, 16 s |
    | `cargo test --features "generated_parsers ebnf_dual_run" --lib embedding_api` | 72 passed, 0 failed, 19 ignored (the regex trace-of-parse-path tests, ignored by design), `both_return_backends_give_one_verdict_on_a_number` among the passes | 4,987 MB, 76 s |
    | `cargo test --lib embedding_api` (no features) | 22 passed, 0 failed | 1,781 MB, 25 s |

    The rule count falls by one because `-0025` removed `rust_f64_number`; the samples include `-56.4` and `+2`, the
    two shapes of the new `number_literal`. The first launch of the stimuli step stopped on my scratch copy of the old
    grammar, named `builtin_return_annotation_before.ebnf`: the gate takes the grammar's name from the file's, and
    refused the mismatch. Named as the original, it passed. During clippy the host stood at 88 % used, with other
    sessions' jobs beside mine; the guard did not stop.
  - **A third owed step, found by this commit's hook.** `GRAMMAR-CERT-CURRENCY` (and `SV-CEREMONY-INSTRUMENTS`, which
    runs it) refused the first attempt: `grammars/return_annotation.ebnf` led the published certification table by
    59 commits, against a budget of 10. The check counts COMMITTED history, so `-0025`'s own hook could not see its
    grammar change; this one could. `bash scripts/check_grammar_certification.sh --restamp` (152 s, 136 MB, no
    compile): "the published table equals a fresh derivation, 1754 bytes"; one line appended to
    `docs/tasks/artifacts/grammar_cert_status/derivations.tsv`. The table does not move.
  - **Acceptance checklist (`TASK-ACCEPTANCE`), for `-0026`:**
    - [x] **REPRODUCE / ISSUE** — `7bc6e9080`'s `rust/src/embedding_api.rs` holds `EMBEDDING_API_VERSION = "2.4.1"`
      with `parse_annotation`'s verdict narrowed; `COMMIT.md` step 2 did not run between the code edit and that commit
      (my omission; its logs were since overwritten by this run, so the absence is my record, not a file).
    - [x] **ROOT CAUSE (WHY + WHERE)** — WHY: I worked from the doctrines' verdict, and no doctrine runs clippy or
      reads the API version against a verdict change. WHERE: `COMMIT.md` step 2, and the version history above
      `EMBEDDING_API_VERSION`. Signature: `make -n -C rust clippy_on_rust_change` names `./scripts/clippy_on_rust_change.sh`,
      the step's one command, which no doctrine script calls; `git ls-files rust/target/clippy_gate` is empty, as a
      generated output's should be.
    - [x] **FIX** — the version `2.4.2` with its entry in every document that states it; the owed gates run.
    - [x] **ADDRESSED (verified)** — `clippy` pass on both stages; the API tests pass with and without features.
    - [x] **NO REGRESSION** — `clippy` strict pass; the stimuli gate on the changed grammar resolves 15/15 with
      `sample_parse_failures=0` (154/154) against 15/15 and 168/168 before; no generated artifact moves (the edit is
      a constant and comments).
    - [x] **LOCKSTEP** — `embedding_api.rs`, `rust/docs/EMBEDDING_API_CONTRACT.md`, the platform book's *Embedding*
      page and services register, the integration contract, `RUST_CODEBASE_ANALYSIS.md`, this leaf, `CHANGES.md`.
- ✅ **Slice 2, `-0027` (2026-12-22): repair steps 3 and 3b.** `$N` past a branch's slots, and an extraction index past
  an iteration's elements, refuse the grammar at load, on both backends.
  - **What changed.**
    - `grammar_wellformedness::template_slot_overreach` lists every template that names a part its alternative lacks.
      An alternative that is a sequence has one part per top-level element; any other alternative is one part, `$1`.
      Two readings: the largest `$N`, through `annotation_validator::max_positional_ref`, the number the validator's
      `W_RET_POS_RULE_BOUND` reads (that method now calls this one function); and `$N::K*` with `K` past the parts of
      the group at `$N`, through the lint's own `collect_template_slot_refs` and `repeated_group_children` (its
      `slice_arity` kind). The engine's `_pgen_lr_chain_synthetic` records are skipped.
    - `RustASTPipeline::transform_from_raw_ast` refuses the grammar when that list is not empty, after the
      left-recursion pass, so the interpreter and the generator refuse alike.
    - `grammars/ebnf.ebnf`'s `import_statement` reads `alias: $3::2*`, not `$4`. The plan said `$3`, measured first:
      `$3` gives the whole group, `["as", "ns"]`, and `$3::2*` gives `["ns"]`, the grammar's own `X (sep X)*` form;
      `[]` without `as` either way. `generated/ebnf.rs` reseeded as `rust/Makefile` spells it.
    - `posbound_census.sh` reads the trace at `PGEN_TRACE_VERBOSITY=low`: json's trace falls from 50 MB to 17.7 MB
      with the same row.
    - Two unit tests in `ast_pipeline::tests` (under `ebnf_dual_run`, which compiles the frontend they read through);
      four both-backends cases `p15b_*`.
  - **Measured (debug `ast_pipeline` `18157052467b`; chain `rust/target/eng171/ac0027/`, one step at a time under the
    guard, 17:45 to 18:51).**

    | Check | Verdict | Peak, time |
    | --- | --- | --- |
    | `4eecca533`'s `ebnf.ebnf` on the new binary, `--interpret-parse` and `--generate-parser` | both refused: "the return template `{type: "import", path: $2, alias: $4}` of rule 'import_statement', alternative 1, reads $4, and that alternative has 3 parts, `$1` to `$3`" | 8 s each |
    | the library suite (`lib_unit_test_gate`'s command) | 1,634 passed, 0 failed, 38 ignored (first run: one failure, below) | 7,768 MB, 422 s |
    | `parse_harness_combinator_suite::gate` | pass | 1,999 MB, 278 s |
    | `parse_harness_semantic_suite::gate` | pass | 2,153 MB, 1,434 s |
    | `check_generated_reproducibility.sh --verify` | all 11 artifacts re-derive byte-identically (0 sites), `ebnf` among them | 5,383 MB, 182 s |
    | `ebnf_stimuli_quality_gate.sh`, `grammars/ebnf.ebnf` | 73 targets, 73 resolved, 0 left; stage 3: 177 of 177 samples parse | 5,298 MB, 65 s |
    | `both_backends.py` | 277 inputs, 0 unexpected differences; the three `p15b` refusals both refused at load, one message | 4,714 MB, 268 s |
    | `check_grammar_certification.sh --restamp` | the table equals a fresh derivation; nothing to record | 134 MB, 86 s |
    | `make -C rust clippy_on_rust_change` | pass, both stages | 9,883 MB, 143 s |

  - **The one failing test, and what it was.** `whole_body_group_per_branch_annotations_keep_their_branches` built
    `lit := ("a" -> $1 | "b" -> $2)` to show that each alternative keeps its own template; its `$2` was a label, and
    it reads past a one-part alternative. The load refused it, as it should. The label is now `$0`, the whole match.
  - **Two runs the guard stopped.** Clippy's first two attempts were stopped by my own `--used-stop-pct 80`, at 86 % and
    84 % used with my tree at 2.0 and 4.5 GB; the third, at the guard's default, passed at 89 % used. The first chain
    launch stopped at compile on my own error (an object's values are `Box`es); the clippy source stage stopped once on
    the tests reading `ebnf_frontend` without `ebnf_dual_run`, now gated.
  - **The first commit attempt was refused** by `GENERATED-REPRODUCIBILITY`: "the EMISSION SOURCES moved". Tier 2 had
    rewritten the record at 18:37, and the `#[cfg]` on the two tests landed in `mod.rs` after it. Re-recorded with
    `make -C rust SHELL=/bin/bash generated_reproducibility_rebaseline` (147 s, 1,474 MB): all 11 artifacts re-derive
    byte-identically (0 sites), and the record is rewritten.
  - **Acceptance checklist (`TASK-ACCEPTANCE`), for `-0027`:**
    - [x] **REPRODUCE / ISSUE** — `r := "a" -> $2` and `import_statement`'s `$4` give `"<invalid_sequence_access>"`
      with a warning shown only under `--trace` (measured earlier in this leaf).
    - [x] **ROOT CAUSE (WHY + WHERE)** — WHY: the bound is a warning of the validator, which refuses only in strict
      mode and only when generating, and which never checked an alternative of one part. WHERE:
      `annotation_validator.rs`'s `bound == 0` arm and the load, which had no check. Signature: the pinned debug binary
      `048cecc13aa5` on `4eecca533`'s `ebnf.ebnf`, entry `import_statement`, text `import "g.ebnf" as ns`:
      `INTERPRET-PARSE: … accepted=true furthest_position=18`, tree `"alias": "<invalid_sequence_access>"`.
    - [x] **FIX** — ENGINE tier: one refusal at the shared load; the meta-grammar's one site corrected.
    - [x] **ADDRESSED (verified)** — the old grammar refused on both paths with the message above; the new binary on the
      changed grammar: `INTERPRET-PARSE: … accepted=true furthest_position=18`, `"alias": [{"name": "ns", "type":
      "identifier"}]`.
    - [x] **NO REGRESSION** — `check_generated_reproducibility.sh --verify`: all 11 artifacts byte-identical (0 sites);
      the library suite and both harness suites pass; `clippy` strict pass; both backends 277 inputs, 0 unexpected;
      the EBNF stimuli gate 73/73 with `sample_parse_failures=0` (177/177).
    - [x] **LOCKSTEP** — the loader, the validator, the well-formedness module, the meta-grammar, the specification, the
      reference, the user guide, the return book's two pages, the integration contract, the census script, the case
      list, this leaf (and `.17`, opened from the census), `docs/TASK_TREE.md`, `CHANGES.md`, `MEMORY.md`; the
      per-frame census record re-stamped (`mod.rs` moved; `derive_margins.sh` on both census files unchanged, debug
      2.12x, release 16.57x, separations 5.55x and 7.32x).
  - **The plan as it was written, kept for its census and its reading of the code:**
  - **A second population, measured 2026-12-22.** A branch of one element is not checked against the bound: the
    validator reports `W_RET_BRANCH_NOT_SEQUENCE` and goes on (`annotation_validator.rs`, the `bound == 0` arm). So `r
    := "a" -> $2` gives the marker `"<invalid_sequence_access>"` for `a`, with that warning only, and so does `[$1,
    $3]`. Step 3 covers it: on a branch of one element, `$2` and above are past the bound.
  - **Census of that population.** The nine traces of `posbound_census.sh` (07:01 to 07:05; no grammar committed
    since) hold 581 `W_RET_BRANCH_NOT_SEQUENCE`, and every one reads `up to $1`: ebnf 93, json 4, regex 97,
    rtl_const_expr 7, rtl_frontend 49, semantic_annotation 123, systemverilog_preprocessor 96, vhdl 112. None would
    become an error. SystemVerilog's census is owed before the slice lands (a heavy run under the guard).
  - **Where the refusal goes (read in the code, 2026-12-22).** Not in the annotation validator: its errors refuse only
    under strict mode (`PGEN_STRICT_ANNOTATION_VALIDATION`, CI's default), and only on the generation path
    (`ast_generator_direct.rs`). Not in `detect_lookahead_slot_templates` either: it runs under `--lint-grammar` alone
    (`run_grammar_lint`). The one load path both backends share is `RustASTPipeline::transform_from_raw_ast`, called
    by the interpreter's loader (`load_normalized_gen_ast_for_interpret`) and by the generator (`main.rs`); slice 1's
    refusals are raised inside it. The plan: the validator's bound computation (`positional_capture_bound`, one slot
    for a branch of one element) becomes one function, called by the validator and by a check at the end of
    `transform_from_raw_ast` that refuses, naming the rule, the branch, `$N` and the bound. Engine records
    (`_pgen_lr_chain_synthetic`) are skipped, as the lookahead check skips them.
  - **Step 3b's check exists already (read in the code, 2026-12-22).** `detect_lookahead_slot_templates`
    (`grammar_wellformedness.rs`) reports an extraction past its group as kind `slice_arity` ("`$N::K*` extracts child
    K of the repeated group at slot N, which has only M child(ren)"), and skips a slot past the branch ("W_RET_POS_RULE_BOUND's
    population, not this arm's"). It runs under `--lint-grammar` alone. So slice 2 raises `slice_arity` and the
    branch bound at load, from the same functions, rather than writing a third reading; the other kinds of that arm
    (`la_slot`, `slice_child`, `slice_base`, `raw_guarded`) stay lint findings, outside this leaf.
- **The documents** say what the table says from `PGEN-ANNOTATION-CONTRACT-0013`: the SPEC numbers row, the reference,
  the user guide §7, and the return-annotation book's *Number literals* and *AST Envelope*.
- **Consumers.**
  - GRAMORPH, 2026-12-22: its seeds write no return templates yet, so nothing there is affected. When they start
    writing typed trees, integers will stay source text in tokens until the exact integer ships. Its report (gramorph
    `e0a1ddb`) withdraws its "they differ above 2^53" line. It lists this leaf with the workaround: keep whole literals
    within ±2^53 and every `$N` within its branch. At the push it will check the four documents against the table.
  - **The shipped grammars, read 2026-12-22 (`-0015`):**
    - **Number literals.** The nine non-SystemVerilog gen-AST dumps of `ENGINE-UNIVERSAL-SERVICES.189` hold 20
      number literals in return templates: regex 10, semantic-annotation 8, return-annotation 2. The largest is
      `16`. No template line of the ten shipped grammars, SystemVerilog included, has a run of 16 digits or more.
      So the number defects reach no shipped grammar.
    - **`$N` past a branch.**
      - How: `bash docs/tasks/artifacts/annotation_contract/posbound_census.sh`, the debug `ast_pipeline` under
        `--trace`, one grammar at a time under the guard. The nine grammars took 4 min (07:01 to 07:05); the
        tracked script was checked on `ebnf` and `json`, with the same lines.
      - Result: one `W_RET_POS_RULE_BOUND`, at `grammars/ebnf.ebnf:563`: `import_statement := "import"
        quoted_string ("as" identifier_literal)? -> {type: "import", path: $2, alias: $4}`. The body has three
        top-level elements.
      - The released EBNF parser (`parseability_probe`, entry rule `import_statement`) and the interpreter both give
        `alias: "<invalid_sequence_access>"` for `import "g.ebnf" as ns`. The alias is lost, and the text without
        `as ns` gives the same tree.
      - **The rule is dead.** Nothing in `ebnf.ebnf` references `import_statement`, and no other rule matches
        `import`. A file holding `import "g.ebnf" as ns` is refused at position 0, and no book page names the rule.
        So no text read from the entry rule meets the marker.
      - Before step 3 makes the bound an error, this rule is fixed (`alias: $3`, the optional group) or removed;
        otherwise the error would refuse `ebnf.ebnf`. Either is a grammar change, and the EBNF parser's release
        carries it.
    - `W_RET_BRANCH_NOT_SEQUENCE`, `$1` on a branch with one element, appears 581 times across eight grammars, regex 97
      among them. It is not part of this leaf.
    - ⛔ **Corrected 2026-12-22 (`-0016`).** The first reading gave regex no `W_RET_` line and this count as 484 across
      seven grammars. Regex's trace holds bytes that are not UTF-8, so GNU grep printed no line, only "binary file
      matches" on standard error, into the guard log. Read again with `grep -a`, regex has 97
      `W_RET_BRANCH_NOT_SEQUENCE` and still no `W_RET_POS_RULE_BOUND`, so the one bound hit stands. The other eight
      guard logs hold no such notice. `posbound_census.sh` now reads with `grep -a`, and it says when a row is not
      measured.

### `.16` — ✅ `done` 2026-12-22 (`-0028`; opened 2026-12-22, found in `.15`) — the bootstrap grammar refuses every object, and the bootstrap reader is another language

- **Measured 2026-12-22**, the interpreter on `grammars/builtin_return_annotation.ebnf`, entry
  `bootstrap_return_annotation`, debug `ast_pipeline` `0c26e697bc13`, the committed copy and the changed one alike:
  `{n: 42}` and `{"n": 42}` are refused; `42`, `-2.5`, `[42, $1]` and `$12` are accepted.
- **Root cause (read in the grammar).** `raw_key := non_empty_raw_key`, `non_empty_raw_key := /[^,]+/`: the regex
  takes `n: 42}` whole, and a choice takes the longest alternative, so `quoted_key` loses to it too. `property_text :=
  /.+/` has the same form.
- **Why it matters.** The grammar documents the bootstrap reader (`ParserBackend::Bootstrap`); a reader of it is
  told every object is refused, which the reader accepts. `rust/test_data/grammar_quality/ebnf_stimuli_contract.json`
  requires its parseability.
- **Repair, as first planned.** A key and a property name end where the reader ends them; then the grammar is read on
  the bootstrap reader's own test templates. Scheduled after `.15` slice 2.
- **Measured 2026-12-22, second reading** (debug `ast_pipeline` `18157052467b`, a build of `d01dc240a`). The grammar
  misses more than objects. On the interpreter, entry `bootstrap_return_annotation`, it also refuses every string
  (`"abc"`, `""`), `null`, an identifier, `$text`, `( $1 )`, `$1[0].a`, `$1**` and a property access inside an object or an
  array. Three rules run past their end: `non_empty_raw_key := /[^,]+/`, `property_text := /.+/`, `dq_char := /./` (it
  takes the closing quote); `positional_suffix?` allows one suffix where the reader chains them; `return_value` lists
  neither `null`, identifiers, `$text` nor parentheses.
- **Why no gate saw it.** `ebnf_stimuli_quality_gate.sh` parses this grammar's samples with "the matching generated
  parser", and `parser_registry.rs` aliases `builtin_return_annotation` to the generated `return_annotation` row ("a
  strict subset of the generated return_annotation parser"). So the grammar's own verdict is never read. The gate
  also keeps only the samples it accepts: in `-0026`'s run, 12 of 17 were accepted and the 5 it dropped all held an
  object or a string.
- **The reader is not that subset either: a backend divergence.** One template on three readings: the reader (a
  grammar `r := "a" "b" "c" -> T` loaded with `--bootstrap-mode`), the template grammar's parser (the same, loaded
  normally), and the bootstrap grammar on the interpreter. Over 110 templates the reader and the template grammar
  disagreed in both directions:

  | Kind | Templates | Reader | Template grammar |
  | --- | --- | --- | --- |
  | a key that is neither an identifier nor a string | `{a-b: 1}`, `{mT>L: true}`, `{1: 2}`, `{a b: 1}` | accepts | refuses |
  | an accessor after an extraction or a spread | `$2::first.x`, `$1::2*.a`, `$1**.a` | accepts | refuses |
  | an extraction after an accessor or a parenthesis | `$1.a::2`, `$1[0]::2`, `($1)::2` | accepts | refuses |
  | a `\` before a quote; `::01` | `"a\"b"`, `$1::01` | accepts | refuses |
  | white space inside a reference | `$ 1`, `$1 :: 2`, `$1 *`, `$1 [ 0 ]`, `$1 . a`, `$ text` | refuses | accepts |
  | three stars after an extraction | `$1::2***` | refuses | accepts |

  Of the 64 templates both accepted, 63 emitted byte-identical parsers in the two modes; `$1::2**` did not.
  `--interpret-parse` on `r := ("(" val+ ")")+ -> [$1::2**]`, `val := "x" -> "x"`, input `(xx)(x)`: both modes print
  `INTERPRET-PARSE: … accepted=true`, and the trees differ (sha `89a8e11d` normally, as for `[$1::2*]` and
  `[$1::2* *]`; `e80ac342` with `--bootstrap-mode`, as for `[$1::2***]`). The template grammar reads the first `*` as the
  extraction's own (`spread_suffix`), so `$1::2**` is a spread of `$1::2*`; the reader read a flat spread of `$1::2`.
  Comments do not reach either reader from a grammar file (the EBNF frontend drops `//` and `#`, and refuses `/*` in a
  template); through `parse_annotation` they do.
- **Root cause (read in the code).** `UnifiedReturnAST::parse_bootstrap` read a value as a whole trimmed string: a
  reference by a suffix loop that took `::`, `*`, `**`, `.name` and `[…]` in any order and no white space between
  them; an object key as any text before the first lone `:`; an array element's trailing `*` off any element; a string
  as the text between a first and a last quote, with `\` as an escape in the splitters.
- **Plan.** Slice 1: the reader reads the template grammar's productions. Slice 2: the bootstrap grammar describes that
  language. Both land in `-0028`, under one chain of gates.
- **Slice 1 (`-0028`), the reader follows the template grammar.**
  - **What changed.** `unified_return_ast.rs`: one function, `parse_reference_expression`, reads a reference by the
    grammar's productions (a base `$N`, `$text` or `( expression )`; the accessors of `accessor_base`; the extraction on
    a bare `$N` with its own `*`; one `*` or `**`, then nothing), with the grammar's layout between tokens. A comment
    stands for a space (`blank_template_comments`, over `TEMPLATE_COMMENT_FORMS`, the grammar's `@comments` copied). A
    key is an identifier or a quoted string. An array element is an expression. A string has no escapes. The layout
    trim is ` \t\n\r`, not Unicode white space. The two functions it replaces (`parse_positional_ref`,
    `parse_postfix_chain`) are gone. Embedding API `2.4.3`: the bootstrap backend's verdicts move toward the generated
    backend's, which is unchanged.
  - **Tests.** `the_bootstrap_reader_reads_the_template_grammars_language`: 196 templates of the language's edges, same
    verdict and same tree on both readers. `every_template_of_every_tracked_grammar_reads_the_same_on_both_readers`:
    every template of the grammars under `grammars/`, `tests/`, `test/` and `docs/tasks/`.
    `the_bootstrap_comment_forms_are_the_template_grammars` (`mod.rs`): the copied comment table equals the directive.
    `both_return_backends_give_one_verdict_on_the_template_language` (`embedding_api.rs`): 9 accepted, 11 refused, on
    both backends.
  - **Before and after, measured 2026-12-22** (`rust/target/eng171/ac0028/phase_a.sh`; the new tests compiled on the
    reader of `d01dc240a`, then on the repair; 96 s at 3,811 MB, 91 s at 4,403 MB). Before: the corpus test failed, "the
    two readers disagree on 49 of 196 templates", and the census test passed. So no template of a tracked grammar was
    read differently by the old reader, and none moves. After: 5 tests passed, 0 failed.
- **Slice 2 (`-0028`), the bootstrap grammar names that language.**
  - **The choice.** The reader's language is now the template grammar's, so the file holds that grammar's productions
    without their templates. Retiring the file was weighed and not taken: the name is public (the embedding API's
    grammar list, the registry, the stimuli contract, the done-bar, neutrality and equivalence registers, two audit
    scripts), and the copy is held equal by a test, so it cannot drift.
  - **What changed.** `grammars/builtin_return_annotation.ebnf`: 33 rules, those of `grammars/return_annotation.ebnf`,
    with its `@comments` and `@glued` directives, and a header that says why the file exists and what holds it. The new
    test `the_bootstrap_grammar_is_the_template_grammar_without_its_templates` (`mod.rs`) compares the two raw trees with
    every `return_object`, `return_array` and `return_scalar` taken out. `parser_registry.rs`: the comment said "a strict
    subset"; it is the same language.
  - **Measured 2026-12-22** (`rust/target/debug/ast_pipeline` `65a0a04f278d`, built 18:56 local, `--interpret-parse`,
    one process per template, under the guard: 288 s, 46 MB). The new file and `grammars/return_annotation.ebnf` give the same verdict on all 196 corpus
    templates and all 2,393 census templates. The two raw trees, templates taken out, are equal (33 rules each).
  - **Why no gate changes.** The stimuli gate parses this grammar's samples with the template parser, through the
    registry's alias; that was the blind spot while the two languages differed. With the files held equal by the test,
    the alias is the grammar's own parser.
- **The first gates run stopped on two tests that encoded the old behaviour** (`rust/target/eng171/ac0028/phase_b.sh`,
  21:11 to 21:23). The build (127 s, 5,035 MB), the stimuli gate on the new grammar (31 targets, 31 resolved; 198 of 198
  samples parse; 15 s) and the census test ("template census: 134 grammars read, 4 refused, 2393 distinct templates";
  117 s, 4,462 MB) passed. The library suite gave 1,637 passed, 2 failed, 38 ignored (452 s, 6,333 MB):
  - `test_parse_extraction_operators`: "Expected FlattenSpread" for `$2::1**`. `SV-EXH-PROOF.3.3.4.b.6.2.36.5`
    (`PGEN-RGX-0077`, 2026-05-25) made the reader give `FlattenSpread(QuantifiedExtraction)` there, saying the generated
    parser did. That holds for `$N**` on a bare `$N`, the form the regex grammar uses, and not for an extraction, which
    takes its own `*` first: the generated parser gives `Spread(Spread(QuantifiedExtraction))` (the corpus test compares
    the two readers' typed trees on `$1::2**`). The test asserts that tree again; the old leaf carries a correction.
  - `tracked_grammars_expose_parseable_standalone_return_annotations`: "grammars missing standalone return
    annotations: ["builtin_return_annotation.ebnf"]". The test wants a `->` template in every grammar under
    `grammars/`; the bootstrap grammar has none by construction, and joins the two annotation grammars the test
    excludes, with the reason in the code.
  - Phase A ran only the five new tests, so it could not see either.
- **The suites that read templates with the bootstrap reader, run after the fix** (each under the guard):
  `test_runner --parser return`, every return suite under `rust/test_data/return_annotation/`, 107 of 107 on the
  bootstrap reader (20 s, 1,401 MB) and 107 of 107 with `generated_parsers` (192 s, 5,812 MB); the differential gate's
  return half (`differential_regression_gate`'s command) compared 117 cases, matched 117, mismatched 0, against a
  baseline that allows none (allowed 0, new 0, resolved 0). The fixed-point gate (CI `fixed-point-gate.yml`), which
  regenerates both annotation parsers through the reader and compares the cycles (two locally, three in CI), joins
  the restarted chain.
- **Measured 2026-12-22, the restarted chain** (`rust/target/eng171/ac0028/phase_b2.sh`, 21:31 to 22:28, one step at a
  time under the guard; the debug `ast_pipeline` the suites read built at 21:32, `00fb3b7bdc26`).

  | Check | Verdict | Peak, time |
  | --- | --- | --- |
  | the library suite (`lib_unit_test_gate`'s command; the five new tests and the two corrected ones among them) | 1,639 passed, 0 failed, 38 ignored | 7,083 MB, 733 s |
  | `cargo test --lib embedding_api`, with `generated_parsers ebnf_dual_run` and without | 73 passed (19 ignored); 22 passed | 1,074 MB, 15 s |
  | `parse_harness_combinator_suite::gate` | pass | 1,326 MB, 248 s |
  | `parse_harness_semantic_suite::gate` | pass | 1,329 MB, 1,657 s |
  | `both_backends.py` | 277 inputs, 0 unexpected differences | 5,010 MB, 346 s |
  | `make -C rust fixed_point_gate` (two cycles) | "all compared bootstrap artifacts are byte-identical" | 1,716 MB, 35 s |
  | `make -C rust clippy_on_rust_change` | pass, both stages | 5,608 MB, 132 s |
  | `check_generated_reproducibility.sh --verify` | all 11 artifacts re-derive byte-identically (0 sites), `return_annotation` and `semantic_annotation` among them | 1,656 MB, 151 s |

  With the first run's build, stimuli gate and census test, and the test runner's suites and the differential gate
  above.
- **Acceptance checklist (`TASK-ACCEPTANCE`), for `-0028`:**
  - [x] **REPRODUCE / ISSUE** — the bootstrap grammar refused `{n: 42}` and `"abc"` on the interpreter; the reader and
    the template grammar disagreed on 49 of the 196 corpus templates (`readers_disagree_on`, phase A before).
  - [x] **ROOT CAUSE (WHY + WHERE)** — WHY: the reader was written as a string splitter, not from the template grammar,
    and the bootstrap grammar was a sketch of it that no gate read. WHERE: `UnifiedReturnAST::parse_bootstrap`'s
    `parse_positional_ref` and `parse_postfix_chain`, `split_object_property` and the splitters' escapes;
    `builtin_return_annotation.ebnf`'s `non_empty_raw_key`, `property_text` and `dq_char`. Signature:
    `--interpret-parse` on `r := ("(" val+ ")")+ -> [$1::2**]`, input `(xx)(x)`: `INTERPRET-PARSE: … accepted=true` in
    both modes, tree sha `89a8e11d` normally and `e80ac342` with `--bootstrap-mode`.
  - [x] **FIX** — ENGINE tier: one reader function for a reference by the grammar's productions, the object, array and
    string readers narrowed to the grammar's, the comment and layout forms of its directive; the bootstrap grammar
    replaced by the template grammar's productions.
  - [x] **ADDRESSED (verified)** — 196 of 196 corpus templates and all 2,393 census templates read the same on both
    readers; the new grammar and the template grammar give one verdict on all of them on the interpreter.
  - [x] **NO REGRESSION** — `check_generated_reproducibility.sh --verify`: all 11 artifacts byte-identical (0 sites);
    the fixed-point gate byte-identical; the library suite and both harness suites pass; `clippy` strict pass; both
    backends 277 inputs, 0 unexpected; the stimuli gate on the new grammar 31/31 with `sample_parse_failures=0`
    (198/198); the return suites 107/107 on each reader; the differential gate 117/117.
  - [x] **LOCKSTEP** — the reader, the bootstrap grammar, the registry's comments and test, the embedding API (`2.4.3`)
    and its contract, the specification, the codebase analysis, the user guide, the return book's four pages, the
    EBNF book's bootstrap page, the regex book's glossary, the platform book's *Embedding* page and services register,
    the knowledge card, the integration contract, `SV-EXH-PROOF.3.3.4.b.6.2.36.5`'s correction, this leaf,
    `docs/TASK_TREE.md`, `CHANGES.md`, `MEMORY.md`; the per-frame census record re-stamped (`mod.rs` moved;
    `derive_margins.sh` on both census files unchanged, debug 2.12x, release 16.57x, separations 5.55x and 7.32x).

### `.17` — ✅ `done` 2026-12-23 (`-0029`; opened 2026-12-22, found in `.15` slice 2's census) — the left-recursion pass leaves the templates of the rules it deletes

- **Measured 2026-12-22**, the debug `ast_pipeline` `289dfc7f9a5e` on `grammars/systemverilog.ebnf`, `--generate-parser
  --trace` at `PGEN_TRACE_VERBOSITY=low`, under the guard (459 s, 1,797 MB): 19 `W_RET_RULE_NOT_FOUND`, each on a rule
  named `<rule>_lr_alt<N>` (`expression_lr_alt1` to `_alt5`, `constant_expression_lr_alt1` and `_alt2`, 12 more). The
  other nine grammars of the census have none.
- **Root cause (read in the code).** The direct-left-recursion normalization creates `<rule>_lr_alt<N>` rules with
  templates; `retract_consumed_normalization_rules` (`ast_pipeline/mod.rs`, `GRAMMAR-WELLFORMED.A2.5`) deletes those
  rules from the tree and the rule order once the plan has baked their templates into the base rule, and leaves their
  entries in `branch_return_annotations`. The validator then reports each as a template of a missing rule.
- **Why it matters.** The warning names a rule no author wrote, so it cannot be acted on, and 19 of them stand
  beside any `W_RET_RULE_NOT_FOUND` an author's own grammar would earn.
- **Repair.** Retract the entries with the rules, then show the generated parsers byte-identical and the warning gone.
- **The change (`-0029`).** `retract_consumed_normalization_rules` takes the pass's annotations and, for each rule it
  deletes, removes its entries from the five per-rule maps: `branch_return_annotations`, `branch_semantic_annotations`,
  `branch_mid_sequence_semantic_annotations`, `semantic_annotations`, `lexical_follow_restrictions`. The snapshot
  `pre_lr_elim_branch_return_annotations` is taken before the normalization creates any `_lr_alt` rule (read in the
  code, `eliminate_left_recursive_patterns`), so it holds none and stays as it is.
- **The test.** `the_left_recursion_pass_retracts_the_annotations_of_the_rules_it_deletes` (`mod.rs`, under
  `ebnf_dual_run`) loads `e := e "+" id -> {l: $1, r: $3} | e "*" id -> {m: $1, r: $3} | id -> $1` and asserts that
  no `_lr_alt` rule survives, that no annotation map names a rule the grammar lacks, and that the validator gives no
  `W_RET_RULE_NOT_FOUND`.
- **The proof, planned** (`rust/target/eng171/ac0029/chain.sh`, one step at a time under the guard): the test on
  HEAD's `mod.rs` plus the test only (it must fail), then on the change; `posbound_census.sh systemverilog` (before:
  19 `W_RET_RULE_NOT_FOUND` and 1,055 `W_RET_BRANCH_NOT_SEQUENCE`, measured in `.15`) and over the nine other
  grammars; the library suite, both harness suites, both backends, clippy, and tier 2 last (every generated parser
  byte-identical, `systemverilog` among them). It runs when the host has a slot (about 01:50 local).
- **Measured 2026-12-23** (`rust/target/eng171/ac0029/chain.sh`, 01:32 to 02:34, one step at a time under the guard;
  the debug `ast_pipeline` built at 01:37, `45036aedd8ea`).

  | Check | Verdict | Peak, time |
  | --- | --- | --- |
  | the new test on HEAD's `mod.rs` plus the test only | fails, as it must: "annotations of rules the grammar lacks: ["e_lr_alt1", "e_lr_alt2"]" | 4,526 MB, 122 s |
  | the new test on the change | passes | 5,068 MB, 88 s |
  | `posbound_census.sh systemverilog` | 0 `W_RET_RULE_NOT_FOUND` (19 before); 1,055 `W_RET_BRANCH_NOT_SEQUENCE`, as before | 245 s |
  | `posbound_census.sh`, the nine other grammars | no `W_RET_RULE_NOT_FOUND` (none before); `W_RET_BRANCH_NOT_SEQUENCE` as `.15` counted it on eight (ebnf 93, json 4, regex 97, rtl_const_expr 7, rtl_frontend 49, semantic_annotation 123, systemverilog_preprocessor 96, vhdl 112), and 2 on `return_annotation`'s `number_literal`, whose two one-element branches gained `-> {type: "number", text: $1}` in `-0025` (14:50), after `.15`'s census (07:01) | 268 s |
  | the library suite (`lib_unit_test_gate`'s command) | 1,640 passed, 0 failed, 38 ignored | 6,608 MB, 403 s |
  | `parse_harness_combinator_suite::gate` | pass | 945 MB, 314 s |
  | `parse_harness_semantic_suite::gate` | pass | 1,491 MB, 1,533 s |
  | `both_backends.py` | 277 inputs, 0 unexpected differences | 4,946 MB, 356 s |
  | `make -C rust clippy_on_rust_change` | pass, both stages | 4,328 MB, 131 s |
  | `check_generated_reproducibility.sh --verify` | all 11 artifacts re-derive byte-identically (0 sites), `systemverilog` among them | 1,633 MB, 131 s |

- **Acceptance checklist (`TASK-ACCEPTANCE`), for `-0029`:**
  - [x] **REPRODUCE / ISSUE** — `posbound_census.sh systemverilog` gave 19 `W_RET_RULE_NOT_FOUND`, each on a rule named
    `<rule>_lr_alt<N>` (measured in `.15`); the new test on the old code: "annotations of rules the grammar lacks:
    ["e_lr_alt1", "e_lr_alt2"]".
  - [x] **ROOT CAUSE (WHY + WHERE)** — WHY: the retraction deleted the normalized rules from the tree and the rule order
    and left their entries in the annotation maps. WHERE: `retract_consumed_normalization_rules` (`ast_pipeline/mod.rs`).
    Signature: `PGEN_TRACE_VERBOSITY=debug ast_pipeline lr.ebnf --generate-parser --trace` on the test's grammar
    (with `@entry: true`): the pinned debug binary `048cecc13aa5` (2026-12-18) prints
    `[annotation-validator][warning][W_RET_RULE_NOT_FOUND][return][rule='e_lr_alt2']` and the same for `e_lr_alt1`;
    on SystemVerilog the 19 name `expression_lr_alt1` to `_alt5`, `constant_expression_lr_alt1` and `_alt2`, and 12 more.
  - [x] **FIX** — ENGINE tier: the retraction takes the pass's annotations and removes the retracted rules' entries
    from the five per-rule maps.
  - [x] **ADDRESSED (verified)** — 0 `W_RET_RULE_NOT_FOUND` on SystemVerilog and on the nine other grammars; the new
    test passes; the change's `45036aedd8ea` prints no warning on the test's grammar, and its emitted parser is
    byte-identical to `048cecc13aa5`'s.
  - [x] **NO REGRESSION** — `check_generated_reproducibility.sh --verify`: all 11 artifacts byte-identical (0 sites),
    `systemverilog` among them; the library suite and both harness suites pass; `clippy` strict pass; both backends
    277 inputs, 0 unexpected; `W_RET_BRANCH_NOT_SEQUENCE` as before on SystemVerilog and on eight of the nine others,
    the ninth's 2 coming from `-0025`'s templates (the table).
  - [x] **LOCKSTEP** — the pass, its test, the platform book's *Parse harness* page, this leaf, `docs/TASK_TREE.md`,
    `CHANGES.md`, `MEMORY.md`; the per-frame census record re-stamped (`mod.rs` moved; `derive_margins.sh` on both
    census files unchanged, debug 2.12x, release 16.57x, separations 5.55x and 7.32x).

### `.18` — ✅ `done` 2026-12-29 (`-0030`, with `PGEN-SV-AST-SHAPE-FIDELITY-0019`; opened 2026-12-24) — point 1's answer was missing from one more page: the return-annotation book's envelope table

- **Found 2026-12-24**, while I answered GRAMORPH's question on the conventions a complete grammar should follow. The
  table *Node shapes* of `docs/return_annotation_parser_book/src/ast-envelope.md` ends with the row "`->` /
  *(empty)* | passthrough (equivalent to `$1`)". Point 1 (`.2`) corrected the same book's `grammar-and-scope.md`
  and did not list this page.
- **Measured 2026-12-24** on the interpreter (`rust/target/rel257/bin/debug/ast_pipeline`, `--interpret-parse`):
  - `r := "a" "b" ->` is refused at load: "no return template follows `->`";
  - `r := "a" "b"`, no `->`, accepts `ab` (`INTERPRET-PARSE: … input_bytes=2 accepted=true`), and its tree holds
    both children, not `$1`. That is the specification's item 1.
- **The repair.** The row now says what each of the two forms does and points to the specification's item 1.
  Nothing else on the page names a default. GRAMORPH was told the same day, with the reading above.
- [x] **ROOT CAUSE** — the `.2` list of pages for point 1 did not include `ast-envelope.md`; the row predates the
  answer (`--interpret-parse` readings above).
- [x] **ADDRESSED** — the row.
- [x] **NO REGRESSION** — documents only: no source, grammar or generated file is touched; the book builds and
  its render has no stray backtick.

### `.19` — ⛔ `todo` (after SystemVerilog `1.0.257`'s commit; opened 2026-12-24 from GRAMORPH's note) — the return-annotation book does not say which children `**` unwraps

- **Found 2026-12-24** from GRAMORPH's note, measured at its pin `69e394208`: `[$2**]` flattens a rule's own
  repetition, but a list from an optional rule (`x?`), from a plain reference, or from a part of a group (`$2::1**`)
  stays a list in the list. GRAMORPH asked whether the specification means something else. It writes its grammars
  around it and asks for nothing.
- **Read on the interpreter here 2026-12-24** (`rust/target/rel257_try2/bin/debug/ast_pipeline G --interpret-parse F
  --interpret-parse-ast-json`, grammars and trees in `rust/target/eng171/eus206/flat/`; every reading
  `accepted=true`). With `items := num ("," num)* -> [$1, $2::2*]`, `bare := num ("," num)*`, `num := /[0-9]/`:

  | Template on `top` | Text | Result |
  | --- | --- | --- |
  | `"a" items "b" -> [$2**]` and `-> [$2*]` | `a 1,2,3 b` | `[["1", "2", "3"]]` |
  | `"a" items? "b" -> [$2**]` and `-> [$2*]` | `a 1,2,3 b` | `[["1", "2", "3"]]` |
  | `"a" bare "b" -> [$2**]` and `-> [$2*]` | `a 1,2,3 b` | `bare`'s value as one element |
  | `"a" (items ";")* "b" -> [$2::1**]` | `a 1,2; 3; b` | `[["1", "2"], ["3"]]` |
  | `"a" (items ";")* "b" -> [$2::1***]` | `a 1,2; 3; b` | `["1", "2", "3"]` |
  | `l := num ("," num)* -> [$2**]` (the book's own case) | `1,2,3` | `[",", "2", ",", "3"]` |
  | `"a" items+ "b" -> [$2*]` | `a 1,2 3,4 b` | `[["1", "2"], ["3", "4"]]` |
  | `"a" items+ "b" -> [$2**]` | `a 1,2 3,4 b` | `["1", "2", "3", "4"]` |

- **So:** a spread takes the iterations of a repetition, and `**` also unwraps each iteration whose value is a list (a
  repeated rule that returns a list, as `items+` above, or the regex grammar's `piece`). A spread of one value (a
  referenced rule's result, an optional's match) gives that value as one element, under `*` and `**` alike.
- **The behaviour is the specification's.** Point 4 keeps a referenced rule's value whole under a spread
  (`l := num "," l -> [$1, $3*] | num` gives `["1", ["2", "3"]]`), and the grammar of templates makes `$N::K**` a
  spread of `$N::K*`, its flat spread being `$N::K***`
  (`docs/reference/PGEN_ANNOTATION_NORMATIVE_SPEC.md`: point 4 in *The Shape of a Rule's Result*, and *Bootstrap Return
  Annotation Contract*). The book's *Flatten-spread* section
  (`docs/return_annotation_parser_book/src/operators.md`) and its glossary say only that `**` unwraps "any pushed
  child whose own content is a `Sequence`/`Quantified`", which reads as any list.
- **The repair:** the section and the glossary say which children `**` unwraps (the iterations of a repetition or
  group of the rule's own body), that a referenced rule's value and an optional's match stay whole, and that
  `$N::K**` is a spread of the extraction and `$N::K***` its flat spread. The rows above become cases of
  `point_cases.py` read on both backends; the generated half is read after the SystemVerilog `1.0.257` chain (the
  script builds a tool, and no compile runs beside the chain).
- **Moved 2026-12-29 to the first session after `1.0.257`'s commit.** `both_backends.py` builds a tool crate on the
  library and then compiles each case's generated parser. The director asked for a clean stop after that commit, so
  these compiles wait. The book text is drafted (`rust/target/eng171/eus206/flat/book_draft.md`), and it lands with
  the generated half's reading, not before it.

## Measurements: the interpreter half (2026-12-22)

These readings are from the interpreter only, with one minimal grammar per question:
`ast_pipeline G.ebnf --interpret-entry-rule R --interpret-parse IN --interpret-parse-ast-json OUT`, run on the debug binary of
the `5303d412f` tree. No point is answered until the generated parser's tree is read as well. That needs a build, which
comes after the push. The probe scripts will be tracked with the first answer. A "candidate defect" is not yet called a
defect; the generated half and the code are read first.

- **Point 1 (`.2`).**
  - `r := "a" "b"` with no annotation returns the raw sequence of both children. It is neither `$1` nor the last
    capture.
  - A one-element body returns its element.
  - A bare `->` is refused when the grammar loads: "no return template follows `->`".
- **Point 2 (`.3`).** In `r := "a" | "b" | "c" -> "x"` the annotation binds the last alternative only. REF:593's
  `'class' | 'function' -> "keyword"` gives "class" for `class` and "keyword" for `function`.
- **Point 3 (`.4`), a candidate defect.**
  - Grammar: `x := "a" ("b" | "c") -> {f: $1, g: $2}`.
  - On `ac` it gives `{f: "a", g: "c"}`.
  - On `ab` it gives `{f: "a", g: {f: "b", g: "<invalid_sequence_access>"}}`, so an internal marker reaches the tree.
  - The generation-input dump (`--dump-gen-ast`) files the annotation once, as branch 0 of `x`. From the interpreter's
    output, it is applied a second time, inside the group's first alternative.
  - **The generated parser, read in its source, not run** (2026-12-22, `--generate-parser` on the same grammar, code
    generation only). `cascade_build_x` builds `{f: $1, g: $2}` over the sequence. Inside it, the inline group's
    alternative 0 is wrapped in `{f: "b", g: "<invalid_sequence_access>"}`, and alternative 1 is `"c"` bare. That is
    the interpreter's tree.
  - **Why, read in the code, not run.** The interpreter's `parse_or` serves both a rule's own alternatives and an
    inline group's alternatives (`parse_node` → `parse_or`). Both call `resolve_branch_annotation(rule_name, idx, …)`,
    a lookup keyed only by the rule's name and the alternative's index.
    - `x` has one top-level branch, so its list holds one template, at index 0.
    - The group's alternative 0 picks that template up.
    - Alternative 1 finds nothing at index 1, so it falls back to the one-element passthrough.
    - The interpreter calls itself a mirror of the codegen, and the generated source shows the same.
  - **What the documents say.** The main book's "Parens-grouped Or with trailing annotation" section has two cases:
    - a group that is the whole body broadcasts the annotation to its alternatives (`BRANCH-BROADCAST-FIX.2`);
    - a group inside a longer sequence keeps the 2026-05-14 outer remap (`docs/decisions/feedback_codegen_outer_branch_remap.md`),
      so the annotation belongs to the outer branch.
  - **So the answer to point 3 is: annotated as a whole.** The second application inside the group's first
    alternative is a defect shared by both backends.
    - Owner: `ENGINE-UNIVERSAL-SERVICES.189`.
    - Its class is the one `INLINE-ALT-FIX` (2026-05-16) worked around in four grammars by lifting each inline
      alternation into a named rule, without repairing the engine.
    - **Repaired 2026-12-23** (`ENGINE-UNIVERSAL-SERVICES.189`, both backends and the census that plans the generated
      code): an inline group's alternatives take none of their rule's templates, only the default. `ab` gives `{"f":
      "a", "g": "b"}` (`p3a`); a group in the middle of a sequence, in a later alternative or under a quantifier is
      read the same way (`p189a` to `p189d`), and a named rule still gives an alternative a template of its own
      (`p189e`). Measured on both backends 2026-12-23 (`both_backends.py`, `inputs=288 unexpected_differences=0`;
      `p3a` and `p189a` to `p189e` give the same value on the interpreter and the generated parser on every input).
      An emitter no longer needs to lift a group for the template's sake. The answer goes to GRAMORPH
      with the SHA of the push that carries the repair.
- **Point 4 (`.5`).** `l := num ("," num)* -> [$1, $2*]` on `1,2,3` gives `["1", [",", "2"], [",", "3"]]`: pairs that
  keep their separators.
- **Point 5 (`.6`).**
  - Indices are 1-based. On a quantified group, `::1*` gives the separators and `::2*` the items.
  - An index past the group's length is dropped without a word: `::3*` on a two-element group gives `["1"]`.
  - REF:451's `::4*` on a three-element group gives `["1"]`, not the four items REF shows.
  - `::2` without `*` gives `["1", ["2", "3"]]`.
- **Point 6 (`.7`).** A child with no annotation appears inside JSON as its folded value. `{x: $2}`, where `$2` is
  `pair := "b" "c"`, gives `{"x": ["b", "c"]}`; when `$2` is a terminal, it gives `"b"`.
- **Point 7 (`.8`).** The default is the longest match in all three places measured: in a rule (`"a" | "a" "b"` takes
  `ab`), in an inline group, and in a quantified group.
- **Point 8 (`.9`).**
  - `$text` and the rule's span include leading layout and layout between tokens: ` a b` gives ` a b`, span 0..4.
  - `"a" /\s+/ "b"` accepts `a b` and captures the space, so no implicit skip ran before the regex. It refuses `ab`.
  - `!"b"` skips layout first, so `a b` is refused.
  - A candidate defect: the wrapper of a nonterminal child, and every quantified node, has span 0..0. A terminal
    child's wrapper has the right span.
- **Point 9 (`.10`), a candidate defect.**
  - Where left-recursion elimination runs with no flag, as far as it is read:
    - `--lint-grammar`: on `e := e "+" num | num`, with no flag, it reads `left_recursion_eliminated=1` (read again
      2026-12-22 on the same binary).
    - The interpreter: its loader's documentation says "LR-elimination on" (`load_normalized_gen_ast_for_interpret`,
      `rust/src/parse_harness_interpreter.rs`; read in the code, not run).
    - The parse harness's generated side: it passes `--eliminate-left-recursion` unless told not to
      (`CompileAndParseOptions::eliminate_left_recursion`, default `true`; read in the code).
    - `ast_pipeline --generate-parser` without the flag: measured 2026-12-22 05:0x on the same binary, code generation
      only. On `e := e "+" num | num`, the parser source written without `--eliminate-left-recursion` and the one
      written with it are byte-identical: 217,235 bytes each, sha256 `d842c54f2321dea3…`. Both hold the eliminated
      shape, `parse_e_lr_base` and `parse_e_lr_suffix`.
    - Read in the code, not run: `PipelineConfig::default()` sets `eliminate_left_recursion: true`
      (`rust/src/ast_pipeline/mod.rs`), and the CLI flag can only set it to `true` (`rust/src/main.rs`, "Only override
      left recursion elimination if explicitly specified"). The flag therefore changes nothing. Its help text, "Enable
      left recursion elimination", says otherwise; the CLI has no switch that turns direct elimination off.
    - So elimination is on with no flag on every path read here. The open half of point 9 is the tree: what the
      generated parser returns for `1+2+3`. That needs a build.
  - Corrected 2026-12-22 (`-0002`): `-0001` said "elimination is on by default" in general, which only the lint
    measured.
  - The interpreter accepts `1`, `1+2` and `1+2+3`, and the tree of `1+2+3` is `"1"`: the operator and the operands
    after the first are lost.
  - A rule with no left recursion, `"a" "b" | "c"`, returns the raw sequence. The elimination is therefore a candidate
    cause, not yet read in the code.
- **Point 10 (`.11`).** A bare identifier is a string: `-> node_kind` gives `"node_kind"`, and `{kind: node_kind}` gives
  `{"kind": "node_kind"}`.
- **Point 11 (`.12`).** The books' forms are refused when the grammar loads:
  - `@emit_fact: type_name` is refused: "Directive '@emit_fact' expects an object payload." The form that works, as in
    `grammars/systemverilog.ebnf` and `grammars/regex.ebnf`, is `@emit_fact: { kind: K, name: $2 }`.
  - `@predicate: has_fact(K, $head)` is refused: "Directive '@predicate' expects a predicate name or structured object
    payload." The form that works is `@predicate: { name: has_fact, args: [K, $1], phase: post }`.
  - `@predicate has_fact(K, $1)`, with no colon, is refused: "is no annotation: it is written `@name: payload`".
  - With the forms that work, `decl := "t" ident ";"` emits `name: $2`, and `use := ident` queries it. `t foo;foo` is
    accepted and `t foo;bar` refused, so the fact holds `$2`'s text.
  - Candidate defects, of `ENGINE-UNIVERSAL-SERVICES.176`'s class: a grammar mistake is read as a refusal of the text.
    Owner: `ENGINE-UNIVERSAL-SERVICES.191` (opened `-0006`).
    - `$head` or `$text` among a predicate's arguments gives "could not resolve attribute reference", and every input
      is refused. Corrected 2026-12-22 (`-0023`): that holds only on a rule whose template has no such key. Each is
      a named reference, and with `-> {head: $1}` the predicate reads it (`p11u`, `p11v`, both backends).
    - With no `phase:`, the predicate runs before the rule. `$1` cannot resolve there, and every input is refused with
      no message.
- **Point 12 (`.13`).**
  - The key is `name`. `{kind: …}` is refused: "@fact_kind: unknown field 'kind' (accepted: name, attributes, required,
    indexes, scope_kind, exportable, artefact_kind, description, visibility)".
  - `attributes` must be non-empty (V-DECL-2).
  - `@fact_kind` is not required before `@emit_fact`. A grammar with none works, and an emitted kind that no
    `@fact_kind` declares is accepted.

## Measurements: the generated half (2026-12-22)

Both backends were run through the library, on the debug `ast_pipeline` `64513ede80ad` (the `-0236` tree):
`interpret_parse` for the interpreter, and `compile_and_parse` for the generated parser, which the parse harness compiles
for each case. The driver is `docs/tasks/artifacts/annotation_contract/both_backends.py`. The 52 cases of points 1 to
12 are `point_cases.py`, the interpreter half's cases unchanged. The run took 152 s under the memory guard (peak
646 MB) and printed `BOTH-BACKENDS: inputs=237 unexpected_differences=0`. A row counts as the same when the verdict and
the typed tree, as JSON, are byte-identical. It counts as both refused when both backends refuse the grammar before
reading the text.

| Point | Leaf | Inputs | Same verdict and tree | Both refused at load | Differ |
| --- | --- | --- | --- | --- | --- |
| 1 | `.2` | 9 | 8 | 1 | 0 |
| 2 | `.3` | 5 | 5 | 0 | 0 |
| 3 | `.4` | 4 | 4 | 0 | 0 |
| 4 | `.5` | 4 | 4 | 0 | 0 |
| 5 | `.6` | 6 | 6 | 0 | 0 |
| 6 | `.7` | 3 | 3 | 0 | 0 |
| 7 | `.8` | 6 | 6 | 0 | 0 |
| 8 | `.9` | 8 | 8 | 0 | 0 |
| 9 | `.10` | 3 | 3 | 0 | 0 |
| 10 | `.11` | 2 | 2 | 0 | 0 |
| 11 | `.12` | 56 | 24 | 32 | 0 |
| 12 | `.13` | 12 | 6 | 6 | 0 |
| the minor points | `.14` | 12 | 12 | 0 | 0 |
| the tie table | `.14` | 9 | 9 | 0 | 0 |
| the labeled element | `.14` | 4 | 4 | 0 | 0 |
| numbers and indices | `.15` | 17 | 16 | 1 | 0 |

- **Every reading of the interpreter half holds for the generated parser.** No point has a backend difference, so the
  candidate defects above are shared by both backends:
  - point 3's second application of the template inside the group: `ENGINE-UNIVERSAL-SERVICES.189`;
  - point 8's span 0..0 on the node of each quantifier iteration and on the nodes a list template builds: read in
    the code `-0019`, owned by `ENGINE-UNIVERSAL-SERVICES.200`;
  - point 9: the generated parser also returns `"1"` for `1+2` (span 0..3) and for `1+2+3` (span 0..5), so the
    operator and the later operands are lost on both backends. This was point 9's open half. Read in the code `-0019`,
    owned by `ENGINE-UNIVERSAL-SERVICES.199`;
  - point 11's unresolvable arguments: `ENGINE-UNIVERSAL-SERVICES.191`.
- **Two findings of the run, each with its own leaf.**
  - The interpreter library's refusal of a bare `->` (point 1) reads "EBNF frontend: rule 'r'", without its cause.
    The generated side's refusal carries "no return template follows `->`". Owner: `ENGINE-UNIVERSAL-SERVICES.198`.
  - On `p11b_name_key` and `p11c_no_fact_kind`, two grammars with several mistakes, the backends named different
    rules. Run again, each backend names one of the three rules at random. Owner: `ENGINE-UNIVERSAL-SERVICES.197`.
    On the other 12 grammars that both refuse, the generated parser's cause appears in the interpreter's message, apart
    from `p1d` above.
- **The relational rows** (`c192_*`, 10 inputs, 7 different) are recorded in `ENGINE-UNIVERSAL-SERVICES.192` and
  `.196`. The regex rows (`c194_*`, 29) are in `.194`, and the Lua rows (`c195_*`, 38) in `.195`.

## The points (GRAMORPH's report, verbatim)

Copied from GRAMORPH's `upstream-bug-reports/pgen/annotation-references/README.md` at gramorph `2388bba`
(2026-12-22), on its request. Line numbers are those of PGEN `0d9a375311ef79a8e56d7dfa4b8cace68340a018`.

### Blocking

1. **Default return.** REF:60 gives every rule without an annotation, "or when using
   branch alternatives", an implicit `-> $1`. EB/return-policy.md:14-16 limits that to
   a single-element body. EB/return-policy.md:41-43 passes a longer body's raw capture
   through, while its table at 73-77 says "N captures → the last capture". Is a bare
   `->` (RB/grammar-and-scope.md:27-33) the same as none?
2. **Reach of a trailing `->`.** REF:88-89 and PB/annotation-system.md:787 bind
   `A | B | C -> x` to C alone. EB/rules-and-expressions.md:74-75 calls it the
   rule-level annotation. What does REF:593 `keyword := 'class' | 'function' -> "keyword"` mean?
3. **A sequence ending in a group.** Per PB/annotation-system.md:789-791 an annotation
   reaches into a group "ONLY when it directly follows the group's close". Is
   `x := a (b|c) -> {…}` annotated as a whole, or for b and c with group-local positions?
4. **`*` on a repetition.** It is flat in REF:265-266 and EB/rules-and-expressions.md:65,
   nested `[head, [next, …]]` in RB/operators.md:49-51, nested only under
   self-recursion in RB/objects-and-arrays.md:79-81, and pairs that keep their separators
   in SB/ast-envelope.md:67-70. For `item ("," item)*`, does `[$1, $2*]` give items or pairs?
5. **Extraction indices.** They are 1-based (RB/operators.md:24-28), but REF:414-415 says
   "index 2" beside `::3`, REF:451-454 applies `::4` to three elements, and REF:606 and
   609-611 "extract items" with `::1`, which selects the separator. UG:906 is ambiguous.
6. **Raw children inside JSON.** How is a child without `->` written inside a JSON
   value? It is shown only by example, in SB/ast-envelope.md:46-58.
7. **Default choice.** RB/grammar-and-scope.md:42-43 and 73-77 call
   `grammars/return_annotation.ebnf` ordered, but that grammar declares no
   `@branch_policy` and the default is `longest_match` (SPEC:495). Does the default also
   govern inline groups and choices inside quantifiers?
8. **Layout, `$text` and spans.** Do `$text` and `span` include skipped layout, before
   and between tokens? Since an explicit `/\s*/` always matches empty after the implicit
   skip (SB/ast-envelope.md:24-25), can REF:192's `/\s+/` match? Does `!X` skip layout first?
9. **Left-recursion elimination by default.** EB/public-api.md:22 lists
   `--eliminate-left-recursion` as a flag; PB/annotation-system.md:590 says users never
   write around it.
10. **A bare identifier.** UG:910-911 and PB/annotation-system.md:221-233 use one as a
    value; REF:156-166 lists no such type. What does it produce?
11. **Store directives.** Which text becomes the fact in `@emit_fact: type_name`
    (SB/semantic-store.md:29)? What is `$head` (SB/steering-directives.md:20)? Which
    phase does the call form of `@predicate` default to (SB/steering-directives.md:75-76),
    and how does `$1` resolve before the rule (EB/semantic-annotations.md:79-80)?
12. **`@fact_kind` keys.** `{kind: …}` (SB/semantic-store.md:26) or `{name: …}`
    (EB/semantic-annotations.md:72)? It is absent from SPEC. Is it required before `@emit_fact`?

### Minor

- SB/steering-directives.md:64-65 uses `$5` on three elements; `grammars/regex.ebnf:1563` has five.
- EB/rules-and-expressions.md:58 offers `$N+` and `$N?`; RB/operators.md:21 defines only `*`.
- REF:293 mixes `**` into an array; RB/operators.md:120-122 says that does not work.
  Is it refused, or silently wrong?
- REF:492-497 limits templates to 3 properties and depth 1; SPEC:74-78 says there is no subset.
- UG:1377-1419 writes `regex("…")`, inline `@`, `;` and trailing directives, against
  EB/grammar-file-structure.md:202, 215 and SB/grammar-and-scope.md:15-16.
- SPEC:845-848 lists suites for the priority directives but not the directives. Their
  payloads differ in SB/steering-directives.md:142-143, UG:1187-1189 and
  SB/ast-envelope.md:33; `nonassoc` appears only at UG:1191. How do they relate to `@operator_levels`?
- Numbers are integer-preserving at REF:162 but f64 at REF:532; null is `null` at
  REF:164 but `{type:"null"}` at RB/references-and-literals.md:115.
- `E_RET_POS_ZERO` is retired at SPEC:122-123 but stable at SPEC:772.
- `ParseContent::Json` (SPEC:718) versus `ParseContent::Shaped` (SB/values-and-references.md:192).
- The `@source_encoding` default names four encodings at SPEC:327 and three at SB/steering-directives.md:190.
- RB/grammar-and-scope.md:11-14 shows a `-> $2` that `grammars/return_annotation.ebnf:17-20` says was dropped.
- The labeled element `min:number` (SB/steering-directives.md:45) is documented nowhere else.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-22` | tree | opened from GRAMORPH's report | `todo` |
| `2026-12-22` | `.1` | `mdbook build` of `book`, `ebnf_parser_book`, `return_annotation_parser_book`, `semantic_annotation_parser_book`: rc 0 each; `book_stray_backticks.py` on each render: `backticks_outside_code=0` (33, 18, 14, 14 pages); the new text found in each rendered page; `check_table_arity.sh` on the nine staged documents: OK | `done` |
| `2026-12-22` | `.2` to `.13` | the interpreter half, one minimal grammar per question (above) | measured; the generated half owed |
| `2026-12-22` | `.2` to `.15` | `both_backends.py` on the debug `ast_pipeline` `64513ede80ad`: 237 inputs, `unexpected_differences=0`, guard `peak_tree_rss=646MB elapsed=152s`; the reported rule of `p11b` repeated (interpreter 8 runs, generator 6) | measured: no backend difference outside `.192`'s 7 inputs; `ENGINE-UNIVERSAL-SERVICES.196` to `.198` opened |
| `2026-12-22` | `.10` | `ast_pipeline g.ebnf --generate-parser -o without.rs`, then the same with `--eliminate-left-recursion -o with.rs`; `cmp`: identical; sha256 `d842c54f2321dea3…` both | measured (code generation only) |
| `2026-12-22` | `.14` | the codes emitted outside test modules counted from `rust/src/` (75: 11 return, 64 semantic); `$0` and `$0::1` generated under `PGEN_STRICT_ANNOTATION_VALIDATION=1 --trace`, without it, and strict without the trace: rc 0, rc 1 with the code under the trace, rc 0 silent, rc 1 counts only | measured |
| `2026-12-22` | `.14` | the semantic book's range example on the interpreter with `$3` (`a-z`, `m-m` accepted; `z-a` refused) and with the old `$5` (every input refused, "could not resolve attribute reference '$5'"); the variant and the encodings read in the code | measured / read |
| `2026-12-22` | `.14` | `minor_probe.py`, 14 cases on the interpreter; `--generate-parser` on the `$2+` grammar: rc 1, the same refusal, no parser written | measured |
| `2026-12-22` | `.14` | `rewrite_ug.py --verify`: 27 blocks, 0 BAD; four claimed warnings under `--trace`; the interpreter on 21 inputs of five examples; the §8.13.4 stimuli, 8 with `--seed 1` | measured |
| `2026-12-22` | `.14` | 18 tie grammars, 3 length grammars, 10 chain readings and the panicking levels grammar on the interpreter; strict `--generate-parser --trace` on 9 payloads | measured |
| `2026-12-22` | `.14` | the book's labeled rule (refused at load, 3 texts); the template form with and without `view: shaped`, 4 texts each; the positional form, 5 texts | measured |
| `2026-12-22` | `.16` | `rust/target/eng171/ac0028/phase_b.sh` and `phase_b2.sh` (the table in `.16`): tier 2 11/11 byte-identical, the fixed-point gate, the library suite 1,639 passed, both harness suites, clippy, both backends 277/0, the return suites 107/107 on each reader | measured |
| `2026-12-23` | `.17` | `rust/target/eng171/ac0029/chain.sh` (the table in `.17`): the new test fails before and passes after; SystemVerilog 0 `W_RET_RULE_NOT_FOUND` (19 before); tier 2 11/11 byte-identical; the library suite 1,640 passed; both harness suites, clippy, both backends 277/0 | measured |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| tree | `PGEN-ENGINE-UNIVERSAL-SERVICES-0236` | opened with `.177`'s commit |
| `.1` | `PGEN-ANNOTATION-CONTRACT-0001` | the specification declared normative; the interpreter half recorded |
| `.10` | `PGEN-ANNOTATION-CONTRACT-0002` | point 9's reading narrowed to what was read: the lint, the interpreter's loader, the harness's default |
| `.10` | `PGEN-ANNOTATION-CONTRACT-0003` | `--generate-parser` with and without the flag: byte-identical source, the eliminated shape in both |
| `.4` | `PGEN-ANNOTATION-CONTRACT-0004` | point 3: the generated source read, the cause read in the code; the answer is "as a whole", the second application a defect, `ENGINE-UNIVERSAL-SERVICES.189` opened |
| `.14` | `PGEN-ANNOTATION-CONTRACT-0005` | `E_RET_POS_ZERO` retired; the specification's code list made whole (11 return, 64 semantic) and stable; `ENGINE-UNIVERSAL-SERVICES.190` opened |
| `.14` | `PGEN-ANNOTATION-CONTRACT-0006` | four minor points answered (`ParseContent::Shaped`, the `@source_encoding` default, the dropped `-> $2`, `$5` on three elements); `ENGINE-UNIVERSAL-SERVICES.191` opened |
| `.14` | `PGEN-ANNOTATION-CONTRACT-0007` | `$N+` and `$N?` refused at load on both paths; the EBNF book's row corrected; four more points read on the interpreter |
| `.14` | `PGEN-ANNOTATION-CONTRACT-0008` | the user guide's syntax forms answered; 27 example blocks rewritten and each loaded; `ANNOTATION-PLACEMENT` cells and `ENGINE-UNIVERSAL-SERVICES.192` opened |
| `.14` | `PGEN-ANNOTATION-CONTRACT-0009` | the priority directives and `nonassoc` answered; the platform book's left-fold sentence corrected; `ENGINE-UNIVERSAL-SERVICES.193` opened |
| `.14` | `PGEN-ANNOTATION-CONTRACT-0010` | the labeled element answered: it does not exist; the semantic book's example rewritten in the shipped template form |
| `.2` to `.15` | `PGEN-ANNOTATION-CONTRACT-0018` | the generated half measured: no backend difference on points 1 to 12, the minor points, the tie table or the numbers; `ENGINE-UNIVERSAL-SERVICES.196` to `.198` opened; the user guide's §8.13.4 corrected |
| `.2` to `.13` | `PGEN-ANNOTATION-CONTRACT-0019` | the 12 blocking points answered in the specification, *The Shape of a Rule's Result*; points 8 and 9 read in the code; `ENGINE-UNIVERSAL-SERVICES.199` and `.200` opened; `.15` takes the extraction index |
| `.2`, `.3` | `PGEN-ANNOTATION-CONTRACT-0020` | points 1 and 2 corrected in REF, the EBNF book and the return book; the grouped choice measured on both backends |
| `.4` to `.13` | `PGEN-ANNOTATION-CONTRACT-0021` | points 3 to 12 corrected in every document cited; the books' store examples rewritten as complete grammars, measured; `ENGINE-UNIVERSAL-SERVICES.201` opened |
| `.14`, `.15` | `PGEN-ANNOTATION-CONTRACT-0022` | the last two documents of the minor points corrected (the return book's mixed `**` and `null`); `.14` done; `.15`'s repair planned, read in the code |
| `.2` to `.13` | `PGEN-ANNOTATION-CONTRACT-0023` | GRAMORPH's provisional check at `6af3f7d77`: the passages still in disagreement corrected; two answers added to the specification; `$head` corrected to a named reference |
| `.15` | `PGEN-ANNOTATION-CONTRACT-0024` | the repair's one claim measured on the interpreter: without the transforms every literal reaches the loader as its text; a new row, an extraction index past `usize` read as `1` |

## Changelog

- `2026-12-22`: Created task tree from GRAMORPH's report of 24 points.
- `2026-12-22`: `.1` done: the specification declared normative in every document that explains it; the interpreter
  half of points 1 to 12 recorded.
- `2026-12-22`: point 9 corrected (`-0002`): `-0001` said left-recursion elimination is on by default in general;
  only the lint measured that. The interpreter's loader and the harness's default are read in the code, and
  `--generate-parser` without the flag is not yet read.
- `2026-12-22`: point 9 (`-0003`): `--generate-parser` writes byte-identical source with and without
  `--eliminate-left-recursion`, the eliminated shape in both; the flag changes nothing, against its help text.
- `2026-12-22`: point 3 (`-0004`): the generated source builds the interpreter's tree; the lookup keyed by rule and
  index gives an inline alternative its rule's template. Answer: annotated as a whole; the defect is
  `ENGINE-UNIVERSAL-SERVICES.189`.
- `2026-12-22`: `.14`, `E_RET_POS_ZERO` (`-0005`): retired; the specification lists every emitted code as stable;
  an error silent outside strict mode is `ENGINE-UNIVERSAL-SERVICES.190`.
- `2026-12-22`: `.14` (`-0006`): four more minor points answered; a predicate argument that cannot resolve is
  `ENGINE-UNIVERSAL-SERVICES.191`.
- `2026-12-22`: `.14` (`-0007`): `$N+` and `$N?` answered (refused at load); `**` mixed, template size, numbers and
  `null` read on the interpreter.
- `2026-12-22`: `.14` (`-0008`): the user guide's syntax forms answered, its examples rewritten; `@transform`/`@range`
  after an element dropped (`ANNOTATION-PLACEMENT`); the interpreter ignores `@constraint` (`ENGINE-UNIVERSAL-SERVICES.192`).
- `2026-12-22`: `.14` (`-0009`): the priority directives answered; they break ties and do not group chains;
  an `@operator_levels` refusal is a panic (`ENGINE-UNIVERSAL-SERVICES.193`).
- `2026-12-22`: `.14` (`-0010`): `min:number` answered: no labeled elements exist; the example uses the template form.
- `2026-12-22`: interim answers sent to GRAMORPH by message, before the push: the `.14` points of `-0007` to `-0010`,
  and the defects `ENGINE-UNIVERSAL-SERVICES.189`, `.192` and `.193` with how to avoid each while emitting. The SHA
  follows with the push.
- `2026-12-22`: `.14` (`-0012`): at GRAMORPH's request, the answers stand in PGEN's own reference documents too.
  - The annotation reference (`docs/RETURN_ANNOTATIONS_REFERENCE.md`): the number and null rows, the only spread
    suffixes, no labeled elements, the bootstrap limits as the bootstrap parser's, and the tie directives beside
    `@operator_levels`.
  - The user guide's section 7: the same.
  - The specification: a new section, *The Notation's Edges (Normative)*.
  - Measured before writing, on code generation as well: `$2?`, `[...$1, ...$2]` and `min:number` are each refused,
    rc 1, with no parser written.
- `2026-12-22`: `.2` to `.15` (`-0018`): the generated half measured with the tracked driver `both_backends.py`; every
  interpreter reading holds on the generated parser; point 9's open half answered (`"1"` for `1+2+3` on both).
- `2026-12-22`: `.2` to `.13` (`-0019`): the 12 blocking points answered in the specification; the defects of points 8
  and 9 located in the code and owned by `ENGINE-UNIVERSAL-SERVICES.200` and `.199`.
- `2026-12-22`: `.2` and `.3` done (`-0020`): points 1 and 2 say the same in every document cited.
- `2026-12-22`: `.4` to `.13` done (`-0021`): points 3 to 12 say the same in every document cited; the 12 blocking points
  are closed.
- `2026-12-22`: `.14` done (`-0022`): the return book's mixed `**` and `null` passages say what was measured; every
  minor point now stands in the documents cited. Left: `.15`, a code repair.
- `2026-12-22`: GRAMORPH's provisional check at `6af3f7d77` (`-0023`): every passage it named corrected, and two
  answers written into the specification; `$head` and `$text` are named references, corrected where the documents
  said they cannot resolve.
- `2026-12-22`: `.15` (`-0024`): the plan's claim measured; an extraction index past `usize` becomes `1` without a word.
- `2026-12-22`: `.15` done (`-0025` to `-0027`): a template's number is read exactly and one that does not fit is refused
  at load; a template that reads past its alternative refuses the grammar; embedding API `2.4.2`.
- `2026-12-22`: `.16` done (`-0028`): the bootstrap reader reads the template grammar's language, and
  `builtin_return_annotation.ebnf` is that grammar's productions without their templates; embedding API `2.4.3`.
- `2026-12-23`: `.17` done (`-0029`): the left-recursion pass retracts the annotations of the rules it deletes; the 19
  `W_RET_RULE_NOT_FOUND` on SystemVerilog are gone. The tree is done.
