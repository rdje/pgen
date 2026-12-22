# ANNOTATION-CONTRACT: one normative contract for return and semantic annotations

## Metadata

- Tree ID: `ANNOTATION-CONTRACT`
- Status: `active` (opened 2026-12-22 from GRAMORPH's report)
- Roadmap lane: the annotation surface's documentation (`docs/reference/PGEN_ANNOTATION_NORMATIVE_SPEC.md`, the
  return-annotation, semantic-annotation, EBNF and platform books, `docs/RETURN_ANNOTATIONS_REFERENCE.md`,
  `PGEN_USER_GUIDE.md`)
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
  points)

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `ANNOTATION-CONTRACT.1` | `todo` | after the push carrying `ENGINE-UNIVERSAL-SERVICES.177` (new work never preempts a push) |
| 2 | `.2` to `.13` | `todo` | in GRAMORPH's order, each measured first |
| 3 | `.14` | `todo` | the minor points |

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

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| tree | `PGEN-ENGINE-UNIVERSAL-SERVICES-0236` | opened with `.177`'s commit |

## Changelog

- `2026-12-22`: Created task tree from GRAMORPH's report of 24 points.
