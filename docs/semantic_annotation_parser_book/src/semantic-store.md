# The Semantic Store

The store is the parser's memory: a set of **facts** organized into **scopes**, written and queried by
the steering directives, and **transactional** so that backtracking never leaves stale state. This
chapter summarizes the lifecycle the directives drive; the platform book's *The Semantic Store: Parser
Memory* chapter is the full treatment.

## The seven-stage lifecycle

| Stage | Driven by | What happens |
| --- | --- | --- |
| **DECLARE** | `@fact_kind:` | declare a fact kind and its attribute schema (e.g. `exportable: true`) |
| **EMIT** | `@emit_fact` | on a successful match, write a fact (a name + attributes) into the current scope |
| **QUERY** | `@predicate` built-ins (`has_fact`, `fact_attribute_equals`, `lacks_fact`, …) | read the store to gate a rule/branch |
| **SCOPE** | `@open_scope` / `@close_scope` | push/pop scope boundaries; queries resolve along the scope path |
| **EXPORT** | `@export_to_library` | publish exportable facts to a cross-compilation-unit library artifact |
| **IMPORT** | `@import_from_library` | pull facts from a previously-exported library artifact (e.g. an imported package) |
| **ROLLBACK** | (automatic, transactional) | when a speculative parse backtracks, the facts it emitted are rolled back |

## Worked shape

A typical declare → emit → query loop (SystemVerilog-style typedef visibility), as a complete grammar:

```ebnf
@fact_kind: { name: type_name, attributes: [origin] }
@entry: true
prog := item+
item := type_declaration | variable_declaration
@emit_fact: { kind: type_name, name: $3, origin: typedef }
type_declaration := "typedef" data_type identifier ";"
variable_declaration := known_type_identifier identifier ";"
@predicate: { name: has_fact, args: [type_name, $1], phase: post }
known_type_identifier := identifier
data_type := "int" | "logic"
identifier := /[a-z_][a-z0-9_]*/
```

- **Declare.** `@fact_kind` names the kind with `name`, and lists its attributes, at least one.
- **Emit.** `@emit_fact` takes an object. Its `name` is the text of `$3`, the identifier the typedef declares.
- **Query.** `@predicate` takes an object too. `phase: post` runs it after `known_type_identifier` has matched, so
  `$1` is that rule's identifier. Without a phase, a predicate runs before its rule, where `$1` does not exist yet.

Measured 2026-12-22 on both backends (`docs/tasks/artifacts/annotation_contract/point_cases.py`,
`p11y_book_store_shape`): `typedef int my_t; my_t x;` is accepted, `my_t x;` is refused, and so is
`typedef int my_t; your_t x;`. Until that date this page showed `@fact_kind: {kind: …}`, `@emit_fact: type_name`
and `@predicate: has_fact(type_name, $head)`. Each is refused when the grammar loads (`ANNOTATION-CONTRACT.12` and
`.13`; the specification's *The Shape of a Rule's Result*, items 11 and 12).

Here the parser will only accept `my_t x;` as a typed declaration *after* it has seen
`typedef … my_t;` — the store carries that fact forward. This is the mechanism behind PGEN's
context-aware grammars; the platform book and the SystemVerilog parser book have deeper worked
examples.

**Name matching is textual.** A query's name argument matches a stored fact (or scope) name by its
**text**, case-sensitively — a quoted `"special"`, an unquoted `special`, and a `$ref` resolving to
`special` are all the same name. Kinds and attribute keys are case-insensitive; attribute values
match textually too. (Until FACT-NAME-MATCHING.2, 2026-07-06, name matching was variant-strict, so
a *quoted* name arg could never match a `$ref`-emitted name — the reason older grammars use
unquoted identifiers in `args:`. Both forms are now equivalent; the normative contract is the
*Fact & Scope Name Matching* section of `PGEN_ANNOTATION_NORMATIVE_SPEC.md`.)

## Scopes

`@open_scope` / `@close_scope` build a scope tree so that a fact emitted inside a module/package/class
is visible to queries within that scope and resolved along the scope path. This is what lets the same
name mean different things in different contexts.

## Cross-unit visibility: export / import

`@export_to_library` writes the **exportable** facts (those whose `@fact_kind:` declared
`exportable: true`) to a library artifact; `@import_from_library` reads them back in another
compilation unit. This is how, for example, an `import pkg::*;` can make a package's exported type
names visible in the importing file.

## Transactions and rollback

The store is transactional. PEG parsing speculatively tries alternatives and **backtracks**; when it
does, any facts emitted on the abandoned path are rolled back, and — critically — PGEN's packrat memo
replays the *semantic delta* on a cache hit, so a memoized result re-applies its fact emissions rather
than silently dropping them. The net effect: a fact is in the store **iff** the committed parse that
emitted it survived. This soundness is what makes store-aware gating trustworthy; it is also what the
store-aware generation work relies on so the stimuli generator never emits a sample its own parser
would semantically reject.

One boundary is deliberately **transactional, not structural**: effects commit on rule *success* —
including a **zero-length** success. A quantifier's zero-length guard discards a zero-length
iteration structurally (anti-infinite-loop), but the discarded iteration's rule *succeeded*, so its
`@emit_fact` persists. A zero-width marker emission (`en := "on"?`-style) is therefore a reliable
idiom; to get no-effect-when-empty, make the emitting rule consume at least one byte. (Normative:
the *Effects Timing* section of `PGEN_ANNOTATION_NORMATIVE_SPEC.md`.)

## Observability

When a predicate query rejects a rule, the debug toolbox makes the *why* explicit — a scoped
`--trace-rules <rule>` at `high`/`debug` prints the predicate verdict and the resolved facts (see the
platform book's *Diagnostic & Debug Toolbox* chapter and the 3-step `UNKNOWN` protocol).
