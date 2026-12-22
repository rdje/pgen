# Steering Directives

This is the catalog of `@`-directives PGEN's AST pipeline **interprets**. Their *syntax* is the value
language ([Grammar and Scope](grammar-and-scope.md)); their *meaning* — how each one steers the
generated parser and the stimuli generator — is summarized here and governed in full by
`docs/reference/PGEN_ANNOTATION_NORMATIVE_SPEC.md` and the steering control matrix
`docs/reference/PGEN_SEMANTIC_STEERING_CONTROL_MATRIX.md` (the SC-01…SC-13 control slices, each a
Tier-4 gate-enforced contract).

Every example uses PGEN's real surface: the directive is written **on its own line above** the rule it
governs.

## Predicate gating (store-aware parsing)

A `@predicate` gates whether a rule (or branch) may match, by querying the **semantic store** (see
[The Semantic Store](semantic-store.md)). This is what makes a PGEN parser context-aware — e.g. "only
treat this identifier as a type name if a `type_name` fact for it was already emitted."

```ebnf
@predicate: { name: has_fact, args: [type_name, $1], phase: post }
known_type_identifier := identifier
```

A predicate is written as an object: its `name`, its `args` and its `phase`. The call form
`has_fact(type_name, $head)` is refused when the grammar loads. `$head` is a named reference: it resolves only on a
rule whose template has a `head` key, which `known_type_identifier` has not,
and with no `phase:` a predicate runs before its rule, where `$1` does not exist yet (measured 2026-12-22 on both
backends, `ANNOTATION-CONTRACT.12`). [The Semantic Store](semantic-store.md) shows the whole loop.

Built-in predicate functions (the store-query vocabulary), each written `{ name: …, args: [...] }`:

| Function | True when… |
| --- | --- |
| `has_fact(kind, ref)` | a fact of `kind` exists for the resolved name |
| `lacks_fact(kind, ref)` | no fact of `kind` exists for the name |
| `fact_attribute_equals(kind, ref, attr, value)` | a `kind` fact exists whose `attr` equals `value` |
| `lacks_fact_attribute_equals(kind, ref, attr, value)` | no `kind` fact for the name has `attr == value` |
| `fact_count_at_least(kind, n)` | at least `n` facts of `kind` exist (up to this position) |
| `len_bounds(min, max)` | the matched text length is within `[min, max]` |
| `numeric_bounds(min, max)` | the matched numeric value is within `[min, max]` |
| `value_compare(lhs, op, rhs)` | the two resolved captures compare true under `op` (see below) |
| `value_compare_codepoint(lhs, op, rhs)` | like `value_compare`, but compares the operands' decoded Unicode **code points** (see below) |

**`value_compare` — a rule-span value comparison (not a store query).** Unlike the fact predicates
above, `value_compare` reads no store: it gates a rule on a comparison between **two of the rule's own
resolved captures**. `op` is a word form — `lt` · `le` · `gt` · `ge` · `eq` · `ne` — and both operands
are ordinary payload references (`$1`, `$name`, dotted/indexed):

```ebnf
@predicate: { name: value_compare, args: [$min, le, $max], phase: post }
counted_quantifier := "{" number "," number "}" -> {min: $2, max: $4}
number := /[0-9]+/
```

`$min` and `$max` name the fields of the rule's own template. A named reference resolves against the object the
`->` produces, as the platform book's *Semantic store* chapter describes (*Named-reference resolution falls back
across views*). The notation has no labeled elements: `min:number` in a rule body is refused when the grammar loads
("`:number "," max:number "}"` at byte 7 of the rule body is no element of the notation"). Until 2026-12-22 this page
showed that form. Measured on the interpreter (2026-12-22):

| Text | Verdict |
| --- | --- |
| `{2,5}` | accepted, `{min: "2", max: "5"}` |
| `{5,2}` | refused |
| `{05,5}` | accepted: `05` equals `5` |
| `{05,4}` | refused |

The positional form, `args: [$2, le, $4]` on the rule without a template, gives the same verdicts. The shipped
regex grammar writes the template form, with `view: shaped` (`counted_quantifier_range` in `grammars/regex.ebnf`).

The comparison is value-oriented: numeric for every op when both operands parse as integers (`05`
equals `5`, `05 < 4` is false), with a deterministic lexical/textual fallback otherwise. It lets a
grammar own a cross-capture accept/reject rule (e.g. a `{5,4}`-is-out-of-order reject) declaratively.
This is a **rule-span** constraint — distinct from the **atom-scoped** value guards
`@range`/`@len`/`@enum`/`@regex` (and `len_bounds`/`numeric_bounds` above), which each constrain a
*single* matched value against a constant. A malformed shape is inapplicable (non-blocking); an
unresolvable reference fails the rule loudly.

**`value_compare_codepoint` — the same shape, compared by code point.** When the operands are
character literals whose *code point* order matters (not their text), use `value_compare_codepoint`.
It reads each operand as a single character — one that stands for itself, or a spelling that the grammar declares with
`@character_spellings`, such as `{ open: "\\x{", close: "}", base: 16 }` for `\x{41}` — and compares the two code points
numerically:

```ebnf
# Reject a descending character-class range ([z-a], [\x{100}-a]):
@predicate: { name: value_compare_codepoint, args: [$1, le, $3], phase: post }
class_range := class_atom "-" class_atom -> { start: $1, end: $3 }
```

With `class_atom := /[a-z]/`, `a-z` gives `{start: "a", end: "z"}`, `m-m` is accepted and `z-a` is refused (measured on
the interpreter, 2026-12-22). The rule has three elements, so its end is `$3`. Until 2026-12-22 this page wrote `$5`,
the index in `grammars/regex.ebnf`, whose range has five elements (`class_atom class_zero_width* "-"
class_zero_width* class_atom`). With `$5` on three elements, every input is refused: "could not resolve attribute
reference '$5'" (`ENGINE-UNIVERSAL-SERVICES.191`).

The regex grammar writes the same check differently: a `gt` guard on its own rule, `descending_class_range`. There a
range the predicate refuses would fall back to being read as three class members; its comment explains why.

This matters where a textual comparison misleads — `"\x{100}"` sorts textually *before* `"\x{FF}"`
(`'1' < 'F'`) though the code points are `256 > 255`. An operand that is not a single decodable
character literal makes the comparison inapplicable (non-blocking). It decodes character literals, not
grammar constructs, so it is parser-agnostic like every other built-in.

Phasing and composition:

- `phase:` routes evaluation — `@predicate: {phase: branch, …}` makes the predicate **branch-local**
  (gates one OR alternative). With no `phase:`, a predicate runs before its rule (`pre`); `phase: post` runs it
  after the rule has matched. `phase: final` defers the
  check to **whole-input parse completion** (a deferred obligation discharged once the store is complete),
  so it can validate a **legal forward reference** — a reference whose definition appears *later* in the
  input than the reference — which `pre`/`branch`/`post` (all at the reference's own position) cannot. See
  [The Semantic Store → Phases](semantic-store.md) in the platform book.
- `@predicate_def:` defines a **named composed predicate** (a reusable boolean of the built-ins) that a
  later `@predicate` can invoke by name.

When a predicate rejects, the parser self-explains it in a trace as
`🚫 Rule '…' rejected by post predicate '…'` (see the platform book's debug toolbox).

## Fact and scope lifecycle

These directives write to the store. The lifecycle they drive is detailed in
[The Semantic Store](semantic-store.md).

| Directive | Purpose | Example |
| --- | --- | --- |
| `@emit_fact` | emit a fact into the store on a successful match | `@emit_fact: { kind: type_name, name: $3 }` above a `typedef` rule |
| `@fact_kind:` | declare a fact kind, its attributes (at least one) and options such as `exportable: true` | `@fact_kind: { name: type_name, attributes: [origin] }` |
| `@open_scope` / `@close_scope` | open / close a scope boundary | `@open_scope: { kind: module }` above a module rule (`{name: module}` is refused when the grammar loads, measured 2026-12-22) |
| `@export_to_library` / `@import_from_library` | export facts to / import facts from a cross-compilation-unit library artifact | `@export_to_library` above a package rule |

## Profiles

`@profiles` restricts a rule to one or more named grammar profiles; outside those profiles the rule
backtracks before normal parsing. This is how a single grammar serves multiple language editions (e.g.
SystemVerilog `sv_2017` vs `sv_2023`, or regex `pcre2` vs `relaxed`).

```ebnf
@profiles: ["sv_2023"]
sv_2023_only_construct := …
```

## Terminal transform

`@transform` attaches a canonical parse transform to a terminal, coercing the matched text to a typed
value. Only the canonical form steers code generation (SC-01):

```ebnf
@transform: str::parse::<i64>().unwrap_or(0)
integer := /[-+]?[0-9]+/
```

The canonical shape is `str::parse::<T>().unwrap_or(default)` (path-aware target type, e.g.
`std::primitive::i64`). Non-canonical transforms are validated but do not activate typed code paths.

## Generation steering — sample hints

These steer the stimuli generator's choice of literal for a rule. They do not affect parsing.

| Directive | Purpose |
| --- | --- |
| `@sample` / `@literal` / `@example` | explicit literal sample for the rule (bare quoted string ⇒ unquoted literal hint) |
| `@probe_sample` | probe-only hint — active **only** when the annotated rule is the generation entry, so target-driven replay can seed broad dependency rules without short-circuiting top-level generation |
| `@stimulus` | legacy named-routing alias; behaves like `@sample` |

## Branch selection and weighting

When a grammar is ambiguous, these make OR-branch selection (and weighted stimuli generation)
deterministic (SC-05/SC-06):

| Directive | Payload | Effect |
| --- | --- | --- |
| `@branch_policy` | `longest_match` (default) / `ordered` / `priority_first` | how OR branches are chosen |
| `@weight` | numeric | none: the registry lists it, but no code reads it (`ENGINE-UNIVERSAL-SERVICES.169`). Weighted sampling is written as a prefix on an alternative, `@30% a` |
| `@priority` | a number for every alternative, or a list by alternative (`[1, 9]`) | between alternatives of equal length, the higher wins; replaces `@precedence` |
| `@precedence` | the same | the same, when no `@priority` is given |
| `@associativity` | `left` (default) / `right` / `nonassoc` | the rest of a tie: the earlier alternative, the later one, or a refusal of the text |

Conflict policy: `@priority` > `@precedence`; duplicate directives are last-wins. Measured on the interpreter
(2026-12-22), on `r := "x" -> "first" | "x" -> "second"` and the text `x`:

| Directives above `r` | Tree |
| --- | --- |
| none | `first` |
| `@priority: [1, 9]`, or `@precedence: [1, 9]` | `second` |
| `@priority: [9, 1]` with `@precedence: [1, 9]`, in either order | `first` |
| `@associativity: right` | `second` |
| `@associativity: nonassoc` | refused |
| `@precedence: {level: 5, associativity: "left"}` | `first`: the payload is ignored, with `W_SEM_INVALID_PRIORITY_PAYLOAD` under `--trace` |

These directives choose between alternatives; they do not group an operator chain. A left-recursive operator rule is
grouped by `@operator_levels`, described in the platform book, *The annotation system*. Without it, `expr := expr op
expr | num` reads `1-2-3` as `(1-(2-3))`, and `@associativity: right` or `@precedence` changes nothing there.

## Error recovery and synchronization

Bound and steer recovery when all OR branches fail (SC-07):

| Directive | Purpose |
| --- | --- |
| `@recover` | enable/disable recovery for the rule |
| `@recover_budget` / `@recover_parse_budget` / `@recover_global_budget` | cap successful recoveries per-rule / per-parse / per-parser-lifetime (`0` disables) |
| `@sync` | configure a recovery marker token to scan to |
| `@panic_until` | recovery marker with precedence over `@sync` (or EOF fallback) |

## Value-domain constraints

Constrain the matched value's domain (SC-08); also drives in-domain stimuli synthesis:

| Directive | Purpose |
| --- | --- |
| `@range` | numeric range, e.g. `@range: "1..100"` |
| `@enum` | enumerated allowed values |
| `@regex` | regex pattern the value must satisfy |
| `@len` | length bounds on a string/array capture |

An unsatisfiable intersection of these emits `W_SEM_UNSATISFIABLE_VALUE_DOMAIN`.

## Cross-field / relational constraints

Relate captures to each other (SC-09):

| Directive | Purpose |
| --- | --- |
| `@constraint` | a relational expression over captures/references (positional `$1`, dotted `$a.b`, `.len`) |
| `@requires` | each listed reference must resolve to a non-empty capture |
| `@implies` | antecedent truth implies consequent truth |

> ⚠️ Measured 2026-12-22. The generated parser enforces the three directives, but it does not yet resolve a path that
> reaches a sub-rule and continues into that sub-rule's `->` template. For example, `lhs.id` where `lhs := … -> {id:
> $2}` is refused as "unresolved reference". Decided: such a path continues by key (`ENGINE-UNIVERSAL-SERVICES.196`).
> The interpreter enforces none of the three yet (`ENGINE-UNIVERSAL-SERVICES.192`). The user guide's §8.13.4 shows
> the example with both texts.

## What the language looks like: comments, character spellings, files

Three grammar-level directives say what the engine does not know (`ENGINE-UNIVERSAL-SERVICES.161`, `JSON-RFC8259.6`). Declare each once, by convention at the entry rule:

| Directive | Purpose |
| --- | --- |
| `@comments` | the comments the parser skips between two tokens, `[ { open: "//" }, { open: "/*", close: "*/" } ]`; without it, none |
| `@character_spellings` | the spellings that stand for one character, such as `\n` and `\x41`; read by `value_compare_codepoint` |
| `@source_encoding` | the encodings that a file of the language may have, such as `["utf_8"]`; without it, all four steps are taken: UTF-8, UTF-8 with a leading mark removed (`utf_8_bom`), UTF-16 and ISO 8859-1 |

They are described with their rules and examples in the platform book, *The annotation system*.

## Token steering (regex atom matching)

Steer how a regex-atom rule matches/generates (SC-04), precedence `@pattern` > `@charset` >
`@token_class`:

| Directive | Purpose |
| --- | --- |
| `@token_class` | a class of the character table: `digit`, `xdigit`, `word`, `alnum`, `lower`, `upper`, `printable` |
| `@charset` | a character-class payload, e.g. `"A-Za-z_"` |
| `@pattern` | an explicit regex payload (highest precedence) |

A token-steering directive on a rule with no regex atom warns `W_SEM_TOKEN_STEERING_WITHOUT_REGEX_ATOM`.

## Coverage, negative-case, and determinism hints

| Directive | Slice | Purpose |
| --- | --- | --- |
| `@coverage_target` | SC-10 | mark a rule/branch as a coverage target (optional weight); emits `CoverageTargetEvent` |
| `@critical_path` | SC-10 | path-criticality; warns if no effective `@coverage_target` |
| `@invalid_case` | SC-11 | mark an expected-failure path; emits `NegativeCaseEvent` on failure |
| `@negative` | SC-11 | stimuli negative-case marker; warns if no `@invalid_case` |
| `@seed_group` | SC-12 | explicit group key for deterministic partition routing |
| `@deterministic_group` | SC-12 | enable stable behavior partitions; emits `DeterministicPartitionEvent` |

## Metadata (parsed + validated, no active steering)

`@type`, `@category`, `@kind`, `@effect`, `@deprecated`, `@description`, `@version`, `@since`,
`@author`, … are parsed and validated by the annotation validator but carry no runtime steering — they
are documentation/metadata. (These are the predefined names listed in
[Grammar and Scope](grammar-and-scope.md).)

## Unknown-directive policy

An unrecognized directive is handled by a policy of `ignore` / `warn` / `strict`; strict-mode warning
promotion is selector-controlled (`PGEN_STRICT_SEMANTIC_WARNING_CODES`). The bootstrap backend never
hard-fails on an unknown payload — it falls back to a `Raw` classification (see
[Backends](backends.md)).
