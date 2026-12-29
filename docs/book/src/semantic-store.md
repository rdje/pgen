# The Semantic Store: Parser Memory

This chapter introduces the **semantic store** — PGEN's parser-memory subsystem.
You can think of it as a small, fast database that the parser populates as it
goes, and queries to decide what to parse next. The store is **parser-agnostic**
(every grammar uses the same primitives), **schema-agnostic** (new fact-kinds
are declared in the grammar, not the engine), and **transactional** (speculative
parses leave no trace if they fail).

If you're new to PGEN's semantic annotations, skim
[Annotation System](annotation-system.md) first for the broad strokes (return
annotations vs semantic annotations, the `@directive: {...}` surface, etc.).
This chapter zooms in on **how the parser remembers what it has seen and uses
that to steer parsing decisions**.

---

## 1. Why does the parser need memory?

Start with a SystemVerilog construct that looks deceptively simple:

```sv
if (seed_map.seed_table.exists(type_id)) begin
  // ...
end
```

What kind of expression is `seed_map.seed_table.exists(type_id)`? It depends
on what `seed_map` *is*:

- If `seed_map` is a **class instance** whose member `seed_table` is an
  **associative array**, then `.exists(type_id)` is a built-in array-method
  call.
- If `seed_map` is a class instance whose member `seed_table` is a **function
  returning an object**, then `.exists(type_id)` is a regular method call on
  the returned object.
- If `seed_map.seed_table` is a **hierarchical name path**, then `exists`
  could be a free function in some scope and `(type_id)` is a positional
  call.

All three interpretations are syntactically valid SystemVerilog. The LRM's
grammar can express each of them, but it cannot tell the parser *which*
applies — that requires knowing what `seed_map` was declared as.

Without memory, a PEG parser would have to guess (typically "first
alternative that syntactically fits wins"). That gives the so-called
"drunk-stumbling" parser: it commits to whichever path syntactically
succeeds first, regardless of whether the parse it produces is actually
correct in context.

**With memory, the parser knows.** When `seed_map` was declared, a fact was
emitted saying "seed_map is a class instance of type X". When the parser
reaches the method-call site, it queries that fact and routes
deterministically to the right rule.

The same pattern applies to every context-dependent grammar decision: type
disambiguation, scope-qualified name resolution, macro expansion, generate
unrolling, cross-file imports. The semantic store is the single primitive
that supports them all.

> **The principle:** the parser is a process with memory. Semantic
> annotations are how that memory is built, organised, scoped, and queried.
> With the right context at the right time, the parser always knows which
> rule to take.

## 2. The mental model

The semantic store has three moving parts you'll meet again and again:

1. **Facts.** A fact is `(kind, name, attributes)`: a category label, a
   name, and an unordered key-value bag. Every emit produces one fact; every
   query asks about facts.
2. **Scopes.** Facts live in scopes. Scopes form a tree (package contains
   classes; classes contain methods; methods contain blocks). Every fact
   records the scope it was emitted in, and the *scope-aware* queries —
   `resolve_path`, `has_fact_in_current_scope`, `in_scope_kind` /
   `not_in_scope_kind` — read that structure. ⛔ **The existence family does
   not.** `has_fact`, `lacks_fact`, `fact_attribute_equals`,
   `lacks_fact_attribute_equals`, `has_fact_attribute` and
   `fact_count_at_least` answer over the **whole store — any scope, open or
   closed** — and so does `latest_fact_attribute_equals` (`ENGINE-UNIVERSAL-SERVICES.108`,
   2026-09-17: `[kind, attribute, value]`, true iff the MOST RECENTLY emitted, still-standing
   fact of the kind at any depth up to the current one carries the attribute — the nearest
   governing header in a per-item ANSI port list, where every header re-emits the same kind
   and only the latest one decides; a fact from a rolled-back branch does not stand). Measured on 2026-09-03 (`SV-CORPUS-GRAD.3.29`): a fact emitted
   into a scope that was then closed still satisfied `has_fact` from the
   enclosing scope. That is by construction (`fact_index.any_with_name`, "in
   any scope_depth"), and a grammar depends on it: the regex grammar's
   `phase: final` check that a named back-reference names a *defined* group
   must see groups defined inside lookaround scopes that closed long before
   parse completion. ⭐ **Since `ENGINE-UNIVERSAL-SERVICES.89` (2026-09-29) a
   kind can opt out of that reading**: declare it
   `@fact_kind: { …, visibility: lexical }` (§4) and every query of the
   existence family — and `has_fact_in_current_scope` — sees only the facts
   whose scope is still *open*: a fact emitted into a region that then closed
   is invisible from outside it, a sibling region at the same depth cannot
   see it, a rolled-back region takes its facts with it, and a root-level
   fact (every fact of a grammar that opens no scopes) stays visible
   everywhere, because the root scope is always on the active chain. The
   default is `store`, so no grammar's verdict moved when the field arrived.
   A grammar that needs two *predefined* names visible only inside a region
   still gates the region with `in_scope_kind` (§7 shows SystemVerilog doing
   exactly that); a grammar that needs a *file-declared* name confined to the
   region it was declared in now declares the kind lexical and lets the
   scope hide it.
3. **Transactions.** Every parse attempt happens inside a transaction. If
   the attempt fails (PEG backtracking), every fact emitted, every scope
   opened, and every library imported during that transaction is **rolled
   back atomically**. The store ends up byte-identical to its pre-transaction
   state. This is what lets PEG's speculation work cleanly: speculative
   parses don't pollute the global view.

That's the whole model. Three concepts, fixed semantics, no exceptions.

## 3. The lifecycle protocol

The interaction between a grammar and the semantic store follows a single
prescribed lifecycle of **seven stages**. Every fact-kind walks all seven
stages — no opt-outs, no inventing parallel patterns. This is the
"systematisation" guarantee: there's exactly one way to do each operation.

| Stage | When | Form | What it does |
|---|---|---|---|
| **1 — DECLARE** | grammar compile-time | `@fact_kind: {...}` | Defines a new fact-kind (its attributes, requireds, indexes, scope, exportability). |
| **2 — EMIT** | rule commit (parse-time) | `@emit_fact: { kind: K, ... }` | Records one fact in the store. |
| **3 — QUERY** | rule pre / branch / post (parse-time) + whole-input `final` (parse-completion) | `@predicate: { name: …, args: [...], phase: … }` | Reads from the store to gate or steer parsing; `final` defers a whole-input check (forward references) to parse completion. |
| **4 — SCOPE** | rule entry / exit (parse-time) | `@open_scope` / `@close_scope` | Pushes / pops a scope node on the tree. |
| **5 — EXPORT** | scope close (automatic) | declared via `exportable: true` | Writes facts to a library artefact for cross-file reuse. |
| **6 — IMPORT** | rule body (parse-time) | `@import_from_library: {...}` | Lazily loads facts from a library artefact into the current scope. |
| **7 — ROLLBACK** | speculative-parse abort (automatic) | (engine-internal) | Undoes every emit / scope-open / import done in the aborted transaction. |

Sections 4–10 walk through each stage with concrete examples. Pick the
chapter you need — they're independent reads.

The rest of this chapter is the user-facing surface. For deeper material
(the design rationale, the universal-store architecture, the multi-index
performance contract) see [`docs/proposals/CONTEXT_AWARE_PARSING_DESIGN.md`](../../proposals/CONTEXT_AWARE_PARSING_DESIGN.md)
and the four sign-off contracts under [`docs/contracts/`](../../contracts/).

## 4. Stage 1 — DECLARE: `@fact_kind:`

To use a new kind of fact, declare it once at the top of your grammar:

```ebnf
@fact_kind: {
  name:           variable_binding,
  attributes:     [name, type_kind, type_ref, declared_in],
  required:       [name, type_kind],
  indexes:        [(scope, name), (scope, type_kind)],
  scope_kind:     enclosing_block,
  exportable:     true,
  artefact_kind:  bindings,
  description:    "A bound identifier with its declared type."
}
```

That's all. The engine now knows:

- This grammar can emit facts of kind `variable_binding`.
- Each instance carries the four named attributes.
- `name` and `type_kind` are mandatory (emit-time validation catches
  omissions).
- The engine maintains two secondary indexes for fast lookups.
- The facts live in the innermost enclosing block scope (functions,
  for-blocks, generate-blocks, etc.).
- When such a scope closes, the engine writes the facts to a library
  artefact under `<lib-dir>/<scope-name>.bindings.facts.json`.

### Field reference

| Field | Required | Default | Purpose |
|---|---|---|---|
| `name` | **yes** | — | Identifier label for this kind. Must be unique in the grammar. snake_case convention. |
| `attributes` | **yes** | — | The keys that fact instances carry. Non-empty list. |
| `required` | no | `[]` | Subset of `attributes` that must be present at emit time. |
| `indexes` | no | `[(scope, kind, name)]` | Secondary indexes (composite keys) the engine maintains for fast lookup. |
| `scope_kind` | no | `current` | Which scope kind these facts default to: a word that one of this grammar's `@open_scope` rules opens, `enclosing_` and such a word, `global`, or `current`. The engine itself knows `global` (the root) and `current`; every other word is the grammar's. |
| `exportable` | no | `false` | Whether instances are written to library artefacts on scope close. Only a kind that says `true` is exported; no name is exportable by itself. |
| `artefact_kind` | no | `name` | Subdirectory under `<lib-dir>` for exported artefacts. |
| `description` | no | empty | Human-readable description (shown in `--explain` output). |
| `visibility` | no | `store` | Which facts of this kind an existence query sees: `store` — every fact ever emitted, in an open or a closed scope; `lexical` — only facts whose scope is still open (the root scope always is). Read by `has_fact`, `lacks_fact`, `has_fact_attribute`, `fact_attribute_equals`, `lacks_fact_attribute_equals`, `latest_fact_attribute_equals`, `fact_count_at_least` and `has_fact_in_current_scope` (which, for a lexical kind, means the innermost *open* scope by identity rather than any scope at the same depth). `ENGINE-UNIVERSAL-SERVICES.89`. |

⭐ **`visibility: lexical` is the declare-a-name-only-inside-a-region idiom.**
Open a scope on the region's opener, emit the name into it, close the scope
on the region's closer, and gate the use with a plain `has_fact` — the scope
now hides the name the moment the region ends:

```ebnf
@fact_kind: { name: localv, attributes: [family], visibility: lexical, description: "A region-local name." }
program := item+
item := blk | decl | use
blk := opener item* closer
@open_scope: { kind: region }
opener := "{"
@close_scope: { kind: region }
closer := "}"
@emit_fact: { kind: localv, name: $body, family: l }
decl := "let " word ";" -> { body: $2.body }
@predicate: { name: has_fact, args: [localv, $body], phase: post }
use := "use " word ";" -> { body: $2.body }
word := /[a-z]+/ -> { body: $1 }
```

| input | verdict | why |
|---|---|---|
| `let a;use a;` | ACCEPT | a root-level fact is visible from every depth |
| `{let a;use a;}` | ACCEPT | the use is inside the open region |
| `let a;{use a;}` | ACCEPT | the root scope is on the chain inside the region too |
| `{let a;}use a;` | **REJECT** | the region closed before the use; under `store` this would accept |
| `{let a;}{use a;}` | **REJECT** | a sibling region at the same depth cannot see the closed one's fact |

Both verdict columns are pinned by the parse-harness semantic suite
(`sem_scope_lexical`, `sem_scope_lexical_current`), byte-identical between the
interpreter and the generated parser. The stimuli generator's generation-time
store reads the same declaration, so a witness it plans for a lexical gate is
one the parser accepts.

The same declaration gives a closer chosen by its opener the lifetime of one instance, so a file may hold many:
Lua's long comments `--[==[ … ]==]`, in the EBNF parser book's *Quantifiers*, idiom 3
(`ENGINE-UNIVERSAL-SERVICES.195`).

⭐ **A nesting bound is a count of open scopes** (`ENGINE-UNIVERSAL-SERVICES.133`,
2026-11-30). To say that a construct nests no deeper than N, open a scope on its opener,
close it on its closer, and let the opener open only while fewer than N are open:

```ebnf
program := item+
item := "a" | opener item+ closer
@predicate: { name: scope_kind_depth_below, args: [group, 3], phase: pre }
@open_scope: { kind: group }
opener := "("
@close_scope: { kind: group }
closer := ")"
```

| input | verdict | why |
|---|---|---|
| `(((a)))` | ACCEPT | three levels |
| `((((a))))` | **REJECT** | the fourth opener finds three scopes open |
| `(a)(a)(a)(a)` | ACCEPT | groups side by side: a closed scope is not counted |

The gate is asked before the opener's text is read (`phase: pre`), so it counts the scopes
open *around* the opener. No rule is written per depth, no fact is emitted and nothing is
copied per parse: the bound costs nothing outside the construct. The suite case
`sem_scope_kind_depth` pins it on the interpreter and on the generated parser.
`grammars/regex.ebnf` uses it for PCRE2's limit of 15 levels inside an extended class
`(?[…])`, with the same gate on a second rule that takes a level too.

`scope_depth_at_least(N)` is a different count, the open scopes of every kind: a bound stated
with it would also count the scopes of other kinds the construct stands in (in the regex
grammar, a lookaround around the class).

The same bound can be stated with a fact: emit one lexical fact per opener and gate the
opener with a composed predicate, `!fact_count_at_least(level, N)` (the suite's
`sem_nesting_bound`). It is exact. When it was measured on the regex grammar, a grammar that
declared a composed predicate paid for its registry on every parse: 23 % of the parse time of
every pattern. Since `ENGINE-UNIVERSAL-SERVICES.134` a grammar's composed predicates and its
lexical kinds are built once and shared between parses, and declaring one costs a parse
nothing (-0.45 % where it read +25.9 %). The first form of that sharing cost every grammar,
declaring or not, two allocations for each rule that carries a directive (a regex capture
group read +270 instructions); it was repaired the same day: a registry with nothing declared
holds no pointer. The scope count is still the shorter way to state a bound.

⭐ **The number a thing has, when a region numbers its alternatives alike**
(`ENGINE-UNIVERSAL-SERVICES.135`, 2026-12-15). Some languages refer to a thing by its number: the
third group, the second argument. `fact_count_at_least` answers that while every thing counts.
In a *numbering region* it does not: each alternative of the region starts again from the number
the region opened at, and what follows the region goes on from the highest number any alternative
reached. PCRE2's branch reset is such a region: in `(?|(a)|(b))(c)` both `(a)` and `(b)` are
group 1, and `(c)` is group 2.

The grammar says where the region is with three facts of a kind of its own. Their names are fixed:
`open`, `next` at each further alternative, `close`.

```ebnf
program := item+
item := thing | region | back | ahead
region := region_open item* ( region_bar item* )* region_close
@emit_fact: { kind: thing, name: t }
thing := "a"
@emit_fact: { kind: numbering, name: open }
region_open := "["
@emit_fact: { kind: numbering, name: next }
region_bar := "|"
@emit_fact: { kind: numbering, name: close }
region_close := "]"
@predicate: { name: fact_number_at_least, args: [thing, $2, numbering], phase: post }
back := "<" digit
@predicate: { name: fact_number_from_here_at_least, args: [thing, $2, numbering], phase: final }
ahead := ">" digit
digit := /[0-9]/
```

`fact_number_at_least(kind, N, regions)` holds when the number in force, the number of the latest
`kind`, is at least N. At `phase: post` that is the number where the rule stands; at
`phase: final` it is the number at the end of the text, which is the highest.
`fact_number_from_here_at_least(kind, N, regions)` is for a reference that counts *forward*
("the Nth thing after this point"): it takes the number where the rule stands, adds N, and is
judged at the end. It is refused at any other phase when the grammar is compiled.

| input | verdict | why |
|---|---|---|
| `[a\|a]<1` | ACCEPT | the two things have one number, 1 |
| `[a\|a]<2` | **REJECT** | two things were counted, and no thing has the number 2 |
| `[aa\|a]<2` | ACCEPT | the region closed at its highest number |
| `[aa\|<1]` | **REJECT** | the second alternative starts again: no thing has a number there yet |
| `[a[a\|aa]\|a]<3` | ACCEPT | regions nest |
| `a>1` | **REJECT** | one more than here, and nothing follows |
| `a>1a` | ACCEPT | the thing that follows has the number asked |
| `[aa\|>2]` | ACCEPT | in the second alternative here is 0, and the text reaches 2 |

The number is derived from the order of the facts and stored nowhere, so an alternative that is
tried and abandoned takes its things and its markers with it. A marker that is none of the three
words, or whose name is computed, is refused when the grammar is compiled; a region kind that
nothing emits is an unbound fact kind for `ast_pipeline GRAMMAR.ebnf --lint-grammar`, which reads
both kinds of the question. Without a third argument, or in a text that holds no region, the answer is
`fact_count_at_least`'s and costs what it costs; a text that holds a region pays one walk over its
facts per question. The suite cases `sem_fact_number` and `sem_fact_number_from_here` pin the
table on the interpreter and on the generated parser. A `@gen_predicate` with the same name makes
the sample generator draw a number that exists (*Stimuli and quality*). `grammars/regex.ebnf`
asks both questions for every reference to a group by number.

**What a rule that carries a directive costs.** A rule whose directive asks or records is entered
through a transaction: a checkpoint before its body, its effects and questions after, a rollback
if it fails. Until `ENGINE-UNIVERSAL-SERVICES.136`'s first slice (2026-12-02) each such entry also made
three allocations that no effect needed: a copy of the rule's name for a trace line, and a whole
empty store put in the store's place for the few lines where the transaction holds it. Both are
gone, with no generated parser changed. On the regex parser a capture group reads 534.8
instructions fewer and a named group 1,125.9; over the PCRE2 oracle's patterns the parser does
about one and a half percent less work, and its time reads -0.82 % on the geomean over the PCRE2 oracle's 2,309 patterns (-1.13 % on those that hold `(?`), with the two base sweeps 0.05 % apart.

**What a question costs.** A question reads the store and builds nothing. The kind and the name are
compared as the grammar wrote them, a composed predicate binds its arguments by position and asks
its primitives directly, and the line a trace would print is written only when the trace is on.
Until `ENGINE-UNIVERSAL-SERVICES.136`'s second slice (2026-12-02) it was otherwise: every question,
every recorded fact and every replayed effect built the path of the rules around it as a new string
for a trace line that nobody read, a name was lower-cased into a copy before it was compared, and a
composed predicate copied its arguments into a map and rebuilt each call of its body as a predicate
of its own. With no generated parser changed, the regex parser reads a capture group
115.3 instructions fewer, a named group 152.3 and a named group with a reference to it
940.7; over the PCRE2 oracle's patterns it does 2.2 % to 1.2 % less work, and its time reads
-1.83 % on the geomean over the PCRE2 oracle's 2,309 patterns (-1.96 % on those that hold `(?`), with the two base sweeps 0.26 % apart.
The same reading of the engine's trace lines found the generator rendering a whole parser to a
string twice to print its length: generating the SystemVerilog parser takes 44 s where it took 45 and peaks at 2,171 MB where it peaked at 2,162 (the debug generator, one run on each side).

One cost is known and left (`ENGINE-UNIVERSAL-SERVICES.138`): a store-wide question about a name
(`has_fact`, `lacks_fact`, the attribute questions) walks every name its kind holds. A grammar
whose kinds hold a handful of names does not see it; one that records thousands of names of one
kind and asks about each identifier does.

### Validation cookbook

The engine enforces eight validation rules (V-DECL-1 through V-DECL-8) at
grammar-compile time. Concrete examples of what passes and what fails:

```ebnf
# ✓ Valid: minimal well-formed declaration.
@fact_kind: { name: foo, attributes: [name] }

# ✗ V-DECL-2 — attributes must be non-empty.
@fact_kind: { name: foo, attributes: [] }

# ✗ V-DECL-3 — `required` references an attribute not in `attributes`.
@fact_kind: { name: foo, attributes: [name], required: [type_kind] }

# ✓ V-DECL-4 carve-out — `scope` and `kind` are always indexable.
@fact_kind: { name: foo, attributes: [name], indexes: [[scope, kind, name]] }

# ✗ V-DECL-4 — an index tuple references an undeclared attribute.
@fact_kind: { name: foo, attributes: [name], indexes: [[scope, missing]] }

# ✗ V-DECL-5 — index tuples cannot be empty.
@fact_kind: { name: foo, attributes: [name], indexes: [[]] }

# ✗ V-DECL-5 — no duplicates within a tuple.
@fact_kind: { name: foo, attributes: [name], indexes: [[name, name]] }

# ✗ V-DECL-7 — kind names and artefact_kinds must be valid path components.
@fact_kind: { name: "../escape", attributes: [x] }
@fact_kind: { name: ok, attributes: [x], artefact_kind: ".hidden" }

# ✓ V-DECL-8 — visibility is `store` (the default) or `lexical`, case-insensitive.
@fact_kind: { name: ok, attributes: [x], visibility: lexical }

# ✗ V-DECL-8 — any other spelling is refused, never silently defaulted.
@fact_kind: { name: ok, attributes: [x], visibility: global }
```

V-DECL-1 (uniqueness across the grammar) is checked when the grammar is
compiled. Identical re-declarations are explicitly allowed — you can attach
the same `@fact_kind:` block to multiple rules without conflict; conflicting
payloads with the same name are rejected.

V-DECL-6 (the `scope_kind` field references a known scope label) is a
**warning** at compile time, not an error — grammars evolve and may
temporarily reference scope kinds that aren't yet wired up.

## 5. Stage 2 — EMIT: `@emit_fact:`

Attach `@emit_fact:` to the rule where the binding happens:

```ebnf
@emit_fact: { kind: variable_binding,
              name: $variable_name,
              type_kind: $resolved_type_kind,
              type_ref: $type_descriptor }
variable_decl_assignment := type_descriptor declared_identifier ...
```

When that rule successfully parses, the engine:

1. Looks up the `@fact_kind` that declares `kind`, if there is one. A kind that no `@fact_kind` declares is
   accepted (the specification's *The Shape of a Rule's Result*, item 12, measured 2026-12-22).
2. Resolves attribute expressions (`$variable_name`, `$resolved_type_kind`,
   `$type_descriptor`) against the rule's captures.
3. Checks every `required` attribute has a value.
4. Inserts the new fact into the master Vec **and** every secondary index.
5. Records the insertion in the active transaction's undo log.

If the rule fails to commit (PEG backtracks), the fact is automatically
removed from every index — Stage 7 handles this without you having to think
about it.

### Attribute value expressions

The expressions you put in `@emit_fact:` attribute slots are the same
expressions you use in return annotations: positional captures (`$1`),
named captures (`$variable_name`), dotted property access (`$x.body`),
indexed access (`$items[0]`), and scalar literals. See
[`docs/RETURN_ANNOTATIONS_REFERENCE.md`](../../RETURN_ANNOTATIONS_REFERENCE.md)
for the full surface.

### Rule-level vs branch-local placement

`@emit_fact:` is most often attached at the **rule level** (on its own line above
`name :=`), where it fires when the whole rule commits. But a binding is
sometimes recognized in just **one branch** of an ordered choice — for example
only `import pkg::*;` opens a wildcard import, not `import pkg::name;`. For those
cases you can attach the action directive **inside the branch**, immediately
before that branch's items, exactly where the meta-grammar allows any inline
annotation:

```ebnf
package_import_item := package_identifier scope_resolution identifier
                          -> { kind: "explicit", package: $1, name: $3 }
                     | @emit_fact: { kind: wildcard_import_open, name: $package.body }
                       package_identifier scope_resolution star
                          -> { kind: "wildcard", package: $1 }
```

A branch-local action fires **only for the branch the parser selects**, resolved
against that branch's captured content, and rides the same speculation-safe
rollback as a rule-level emit: a branch that is tried and then loses the ordered
choice never leaks its emission, and the whole emission is undone if the
enclosing rule later backtracks (Stage 7). This is the **action** counterpart to
a branch-local `@predicate … phase: branch` (which *steers* the choice): the same
inline placement carries `@emit_fact`, `@open_scope`, and `@close_scope` too.

Prefer rule-level placement for a single-branch rule (it is equivalent and
clearer); reserve branch-local placement for emitting from one specific branch of
several.

## 6. Stage 3 — QUERY: `@predicate`

There are two ways to query: directly invoke a built-in primitive, or
compose primitives into a named predicate.

### Built-in primitives

The engine provides nineteen — `has_fact`, `lacks_fact`, `has_fact_attribute`,
`fact_attribute_equals`, `lacks_fact_attribute_equals`, `latest_fact_attribute_equals`,
`fact_count_at_least`, `fact_number_at_least`, `fact_number_from_here_at_least`,
`has_fact_in_current_scope`, `current_scope_is`, `scope_depth_at_least`,
`in_scope_kind`, `not_in_scope_kind`, `scope_kind_depth_at_least`, `scope_kind_depth_below`,
`resolve_path`, `value_compare` and
`value_compare_codepoint` (the roster is the `match` in
`SemanticRuntimeState::evaluate_predicate`, `rust/src/ast_pipeline/semantic_runtime.rs`).
The four most grammars start with:

```ebnf
# Does any fact of this (kind, name) exist ANYWHERE in the store — any scope,
# open or closed? (Store-wide by default; see §2. A kind declared
# `visibility: lexical` in its `@fact_kind:` narrows every query of this family
# to the scopes still open — §4. `has_fact_in_current_scope` is the same
# question asked of the innermost open scope only.)
@predicate: { name: has_fact, args: [variable_binding, $1], phase: post }

# Does a fact have a specific attribute equal to a specific value?
@predicate: { name: fact_attribute_equals, args: [variable_binding, $1, type_kind, array], phase: branch }

# Are there at least M facts of this kind?
@predicate: { name: fact_count_at_least, args: [capture_group, 1], phase: pre }

# Resolve a dotted path through scopes: the text, its separator, the attribute that names a fact's type.
@predicate: { name: resolve_path, args: [$dotted_name, ".", type_ref], phase: branch }
```

Each primitive completes in **average O(1)** thanks to the per-kind secondary
indexes. (See §9 for the performance story.)

**Name matching is textual.** A query's name argument matches a stored fact
(or scope) name by its **text**, not by how either side was written: a quoted
`"special"`, an unquoted `special`, and a `$ref` that resolved to `special`
all denote the same name (case-sensitively). Kinds and attribute keys match
case-insensitively; attribute values match textually too. *History:* until
FACT-NAME-MATCHING.2 (2026-07-06) name matching was variant-strict — a quoted
`"x"` could never match a `$ref`-emitted name, a silently dead gate — which is
why older grammars follow an unquoted-identifier convention in `args:`. Both
forms are now equivalent.

### Phases

The `phase:` modifier tells the engine *when* to check:

- `pre` — before the rule's body parses. Failure rejects the rule
  immediately (saves work).
- `branch` — inside an ordered choice, gating which branch fires.
- `post` — after the rule's body parses, before committing the
  transaction. Failure backs out the rule plus its fact emissions.
- `final` — **not** an inline gate on its own rule: a whole-input assertion
  checked **once, after the top-level parse succeeds and consumes the full
  input**, against the now-complete store. Use it to validate a **legal forward
  reference** — a reference whose definition may appear *later* in the input
  than the reference itself (see below).
- `choose` — asked when a `final` question is, and it refuses nothing: its
  answer **chooses the node** the rule returns, for a text whose meaning depends
  on a definition that may come later (see below).

> ⛔ **A guard on a rule with one alternative: write it above the rule, with `phase: post`.**
> Measured 2026-12-23 (`ENGINE-UNIVERSAL-SERVICES.202`, open): on a rule without a choice (no top-level `|`), the
> engine drops a predicate written after `:=`, whatever its phase, and a predicate with `phase: branch`, wherever it is
> written. Nothing reports it, and the rule matches as if it had no guard. On the grammar of ten lines in
> `docs/tasks/artifacts/engine_universal_services/eus202_single_alt_predicate/`, with the guard "this name is not a
> typedef", `t x;u x::v;` must be refused:
>
> | The guard is written | `t x;u x::v;` |
> | --- | --- |
> | `guarded_scope := @predicate: {…, phase: branch, …} raw_scope` | accepted: dropped |
> | `guarded_scope := @predicate: {…, phase: post, …} raw_scope` | accepted: dropped |
> | `@predicate: {…, phase: branch, …}` on the line above `guarded_scope := raw_scope` | accepted: dropped |
> | `@predicate: {…, phase: post, …}` on the line above `guarded_scope := raw_scope` | refused at byte 6 |
>
> A `phase: branch` predicate written at the start of one alternative of a real choice gates that alternative, as
> described above. No tracked grammar has a dropped guard (the bundle's `census.py` reads all eighteen). Until the leaf
> lands, run that census on a grammar you write.

#### `phase: final` — whole-input / forward-reference checks

`pre`, `branch`, and `post` all fire at the reference's *own* parse position, so
they can only see facts emitted *so far*. That is fine for declare-before-use,
but it cannot express **use-before-declare**: a `post has_fact` gate on a
reference fires *before* a later definition is emitted and would wrongly reject
a legal forward reference. `phase: final` closes this gap.

A `final` predicate resolves its args against the carrying rule's captured
content **at rule commit** (so `$name` becomes the concrete captured string),
enqueues a **deferred obligation**, and is discharged **once** at whole-input
parse completion against the complete store. It rides speculation rollback
exactly like `@emit_fact` — an obligation registered on a losing/failed branch
never survives — and obligations discharge in ascending source-position order,
so the first that fails reports a validator-style first-error-by-position.
It composes with the entire predicate vocabulary (`has_fact`,
`fact_count_at_least`, …): `final` is the *when*, not the *what* — the
whole-input generalization of `post`.

```ebnf
# Accept `\k<aa>(?'aa'x)` (forward reference), reject a name defined nowhere.
@emit_fact: { kind: capture_name, name: $name }              # a definition, anywhere
named_group := "(?'" capture_name "'" body ")"

@predicate: { name: has_fact, args: [capture_name, $name], phase: final }
backreference := "\\k<" capture_name ">"  -> { ref: $2 }     # a use — order-independent
```

**Named-reference resolution falls back across views (`view: shaped` is now
optional self-documentation).** A `@predicate` defaults to `view: raw` and a
`final` predicate resolves its args at rule commit. A **named / object-key**
reference (`$name`, `$ref`, dotted `$a.b`) that is absent from the view-selected
content **falls back to the other content view** before raising the
unresolved-attribute error (`FINAL-PHASE-PREDICATE.3`). So a shaped-key reference
resolves under the default `view: raw` on **any** rule shape — a single-branch
rule (whose raw capture coincides with the shaped `-> {…}` object) *and* a
**multi-branch** tournament (whose winning branch captures a raw `Sequence` that
holds no `ref` element — the reference then resolves against the shaped view via
the fallback). The fallback fires **only** on a named-reference miss; positional
`$N` references walk the raw tree structurally and are never retried against the
other view, and a key absent from **both** views still errors (a real typo is never
masked). Writing `view: shaped` explicitly is therefore optional — it documents
intent and pins resolution to the produced object, but is no longer required for
correctness. The three regex named-reference gates (`named_backreference`,
`named_subroutine_target`, `python_named_backreference`,
`REGEX-PCRE2-FIDELITY.4.11`) keep their explicit `view: shaped` as
self-documentation.

**Grammar-author rule of thumb.** For "reference X must resolve against a
definition that may appear anywhere, including later," use `phase: final` — not
`post` (which rejects the legal forward reference) and not an out-of-band host
validator (invisible to the stimuli generator, against the
EBNF-single-source-of-truth doctrine). Reserve a real two-pass pre-scan only for
an *irreversible pre-emission global aggregate*; a pure reference validator has
no such dependency, so it defers. `final` predicates are generation-neutral (they
gate no branch during the pass), so a consumer keeps its existing conservative
`@gen_predicate` draw — the generator only ever references already-emitted
names, so it never produces an invalid forward reference.

#### `phase: choose` — a node chosen by a fact written anywhere

Sometimes a later definition does not decide whether a text is valid, but **what it is**. In a PCRE2 pattern the condition
`(?(R)a)` tests for recursion, unless a group of the pattern is named `R`: then it tests that group, and the group
may stand before the condition or after it. In JavaScript's older regular expressions `\\1` is a back reference
where the pattern has a group 1 and the character with code 1 where it has none. The characters are the same. Only the
node in the tree differs, and when the rule commits nobody can know which one is right.

A rule says it by returning **both** nodes and asking a question that picks one. Here is a whole small language, in which a
word is a *use* where the text defines it and plain *text* where it does not:

```ebnf
@entry: true
program := item ( ";" item )* -> {first: $1, rest: $2}
item := define | use
@predicate: { name: has_fact, args: [def, $if_so.name], phase: choose }
use := word -> {if_so: {kind: use, name: $1}, if_not: {kind: text, text: $1}}
define := "=" defined -> $2
@emit_fact: { kind: def, name: $name }
defined := word -> {kind: def, name: $1}
word := /[a-z]+/
```

| Text | What the first word becomes |
| --- | --- |
| `a` | `{kind: text, text: "a"}`: nothing defines it |
| `=a;a` | the use `a` after its definition: `{kind: use, name: "a"}` |
| `a;=a` | `{kind: use, name: "a"}`: the definition comes later and counts all the same |
| `a;b;=b` | `a` is text and `b` is a use |

Four rules:

- Every alternative of the rule returns an object with the two fields `if_so` and `if_not`, and no other. The tree you get
  holds one of the two nodes, never both and never the pair.
- The question names a field of that object, as `$if_so.name` does. A position (`$1`) is refused.
- The `@predicate` stands on the rule, and there is one. An alternative that needs its own question gets a rule of its own.
- A rule above may put the node anywhere in its own result. It cannot look **inside** it: while the parse
  runs the node is undecided, and `$1.kind` gives `null`.

A grammar that breaks one of the first three is refused when it is compiled, with the rule's name and what to write. Any question of the
store may be asked, a composed predicate too; one that cannot be answered counts as *no*. Choices nest: a node inside
a chosen node is chosen by its own question. The sample generator reads no gate in a `choose` question, since the rule stands
whatever the answer is.

Use `final` when the missing definition makes the text wrong, and `choose` when it makes it something else. One rule can ask
both: the regex grammar's `(?(R2)a)` is a test of the group named `R2` where there is one (`choose`), and otherwise the group with
number 2 must exist (`final`).

### Composed predicates

For complex conditions you can define a named predicate that composes the
primitives:

```ebnf
@predicate_def: {
  name: receiver_is_array,
  args: [receiver_path],
  body: resolve_path($receiver_path, ".", "type_ref").attribute("type_kind") in ["array", "queue", "dynamic_array", "assoc_array"]
}
```

`resolve_path` takes the path, the text that separates its names, and the attribute of a fact that names the scope in which the
next name is looked up (for a variable of a class, its type). All three are the grammar's to say.

Then use it like a primitive — in any phase, including `phase: branch`:

> **A generated parser carries composed predicates since `ENGINE-UNIVERSAL-SERVICES.133`
> (2026-11-30).** Until then the code generator wrote no `@predicate_def` into a generated parser.
> The interpreter evaluated the body; a generated parser found no definition, read the gate as
> undetermined, and an undetermined gate does not block. No shipped grammar used one, so no
> released parser was wrong; the first grammar that did (a candidate of regex `1.1.110`) found it on its
> first build. The semantic suite's `sem_nesting_bound` now holds both sides to each other.

```ebnf
@predicate: { name: receiver_is_array, args: [$receiver], phase: branch }
```

A composed predicate is a drop-in replacement for a built-in predicate
everywhere a predicate is accepted: there is no separate "branch-by-predicate"
construct. When attached with `phase: branch` it gates the choice exactly as a
built-in does — the branch fires when the composed body evaluates to true, is
skipped when it evaluates to false, and is left unblocked when the body is
*indeterminate* (for example, a `resolve_path` that finds nothing). If you need
an unknown receiver to actively block a branch rather than fall through, author
the body so the unknown case returns false instead of indeterminate.

The body language is small on purpose: boolean operators (`&&`, `||`, `!`),
comparisons (`==`, `!=`, `<`, ...), set membership (`in [...]`), attribute
access (`.attribute("name")`), a text without case (`loosely(...)`). No recursion, no arithmetic — predicates are
*decisions*, not computations.

#### Names compared loosely: `loosely(text, ignored)`

Many languages compare some of their names without case, and some also ignore spaces, hyphens or underscores in them: SQL's
key words, CSS's colour names, the names of the Unicode properties (UAX #44 calls it *loose matching*). Such a name cannot be
written out as a token, because an ignored character may stand between any two letters. `loosely` gives the text in lower
case without the characters of its second argument, and the body compares that (`ENGINE-UNIVERSAL-SERVICES.158`, 2026-12-17):

```ebnf
@whitespace_sensitive: true
@predicate_def: {
  name: is_a_script,
  args: [name],
  body: "loosely($name, ' _-') in ['latin', 'greek', 'oldpersian']"
}
@entry: true
script = script_name -> $1
@predicate: { name: is_a_script, args: [$1], phase: post }
script_name = letters -> $1
letters = ( 'a' | 'e' | 'g' | 'i' | 'k' | 'l' | 'n' | 'r' | 't' | 'L' | 'G' | ' ' | '_' | '-' )+ -> $text
```

`Latin`, `la-tin` and `G_reek` are read; `latinn` and `_` are not.

- **Write each word of the list as `loosely` gives it**, lower case and without the ignored characters. `'Latin'` could never
  be met, so the grammar is refused when it is read, with the form to write.
- **A list of quoted words may be long.** It is held in order and searched by halving, with `loosely` and without it. A word
  given twice is refused.
- `loosely(…)` is a text, so `==` and `!=` take it too: `loosely($a, '') == loosely($b, '')` compares two captures without case.
- Give the rule a `@sample` with a word of the list: the sample generator writes that, where a random text would be refused.

### Value-comparison predicates: `value_compare`

Not every predicate reads the store. `value_compare` is a built-in that gates a
rule on a **comparison between two of the rule's own resolved captures** — a
*rule-span value constraint*:

```ebnf
# Reject when the counted-quantifier minimum exceeds the maximum:
@predicate: { name: value_compare, args: [$min, le, $max], phase: post }
counted_quantifier := "{" min:number "," max:number "}"
```

- `<op>` is one of `lt` · `le` · `gt` · `ge` · `eq` · `ne` (word forms — the op
  is a plain identifier argument, not a symbol).
- `$lhs` / `$rhs` are any resolvable payload reference (`$1`, `$name`, dotted
  `$a.b`, indexed `$a[0]`), resolved against the rule's captured content just
  like every other directive-payload reference.
- The comparison is **value-oriented**: when both operands parse as integers the
  comparison is numeric for *all* ops — so `05` equals `5` and `05 < 4` is false,
  regardless of leading zeros — with a deterministic lexical/textual fallback for
  non-numeric operands. It holds iff `resolve($lhs) <op> resolve($rhs)` is true;
  a `post`-phase failure rejects the rule (and backs out its emissions).

This is the primitive that lets a grammar own an accept/reject rule that only
compile-time Rust used to express (the motivating case is PCRE2's
`{5,4}`-is-out-of-order rule). It is deliberately distinct from two neighbours:

- it is **not** a store query — it never touches facts, so it needs no
  `@fact_kind`/`@emit_fact` and rolls back nothing store-related;
- it is a **rule-span** constraint (it compares two *different* captures),
  categorically distinct from the **atom-scoped** value guards
  (`@range`/`@len`/`@enum`/`@regex`), each of which constrains a *single* atom's
  matched text against a constant.

Like every built-in predicate, a malformed shape (wrong arity, or an unknown op
word) evaluates to *inapplicable* (non-blocking); an **unresolvable** `$ref`
argument is a loud grammar-author error (the rule fails), never a silent pass.

#### Comparing by code point: `value_compare_codepoint`

`value_compare` compares operands as **values** (integer when both parse, textual
otherwise). Sometimes a rule needs to compare two captures by their decoded
**Unicode code point** instead — for example a character-class range endpoint,
where the two ends may be written as bare characters *or* escape spellings and
the constraint is on their code points, not their text. `value_compare_codepoint`
is the sibling built-in for exactly that:

```ebnf
# Reject a descending class range ([z-a], [\x{100}-a]): endpoints compared by code point.
@predicate: { name: value_compare_codepoint, args: [$1, le, $5], phase: post }
class_range := class_atom "-" class_atom -> { start: $1, end: $5 }
```

It takes the same op words (`lt`·`le`·`gt`·`ge`·`eq`·`ne`) and the same payload
references. The difference is coercion: each operand is decoded as a single
**character** — one that stands for itself, or a spelling that the grammar
declares with [`@character_spellings`](annotation-system.md#how-a-language-writes-one-character-character_spellings-engine-universal-services161)
— to its code point, and the two code points are compared numerically. The engine
has no escapes of its own: what `\n` or `\x{41}` stands for is in the grammar's table. This is essential where a textual comparison
misleads: `"\x{100}"` sorts textually *before* `"\x{FF}"` (because `'1' < 'F'`),
but the code points are `256 > 255`. The regex grammar's table holds PCRE2's spellings. A control escape `\cX` is the character that PCRE2
and Perl define: the upper-case form of `X` with bit 6 (hex 40) inverted, so `\cA` is 01,
`\c?` is 7F and `\c;` is 7B. (Until 2026-12-15 the engine took `X & 0x1f`, which is the
same value for `@`, the letters and the five characters from `[` to `_`, and a wrong one for
the 37 other printable characters: `ENGINE-UNIVERSAL-SERVICES.147`.) An operand that is not a single decodable
character literal makes the comparison *inapplicable* (non-blocking), the same
convention `value_compare` follows. A grammar that declares no spellings compares
plain characters only.

### Scope-context predicates: `in_scope_kind` / `not_in_scope_kind`

Some rules are legal only *inside* — or only *outside* — an enclosing
construct, at any nesting depth. `in_scope_kind` and its complement
`not_in_scope_kind` are the built-ins for that **lexical-containment** question.
Each takes a single scope-*kind* argument and asks whether the parser is
currently inside an open scope of that kind:

```ebnf
# Reject \K anywhere inside a lookaround body (PCRE2 err 199), but accept it
# elsewhere: the lookaround open-marker opens a `lookaround` scope, and the
# keep-out anchor only parses when NOT inside one.
@predicate: { name: not_in_scope_kind, args: [lookaround], phase: pre }
keep_out_anchor := "\\K" -> {type: "anchor", kind: "keep_out"}
```

- `scope_kind_depth_at_least(kind, N)` holds iff **at least N** currently-open scopes have that
  kind, and `scope_kind_depth_below(kind, N)` is its complement (`ENGINE-UNIVERSAL-SERVICES.133`).
  `in_scope_kind(kind)` is `scope_kind_depth_at_least(kind, 1)`. A nesting bound is the second on
  the construct's opener (§4, *A nesting bound*).
- `in_scope_kind(kind)` holds iff **any** currently-open scope — the innermost
  frame *or any enclosing ancestor up to and including the global scope* — has
  that kind. `not_in_scope_kind(kind)` is its boolean complement (the
  `has_fact`/`lacks_fact` pairing), so "reject X inside Y" needs no
  `@predicate_def` negation wrapper.
- It is the **whole-active-chain** generalization of the innermost-only
  `current_scope_is`: where `current_scope_is(lookaround)` sees only the deepest
  frame (and so *misses* a `\K` nested inside a plain group inside the
  lookaround — `(?=a(b\Kc))`), `in_scope_kind(lookaround)` walks the entire
  active chain and still sees the enclosing lookaround.
- It reads the **live** scope chain, so it **auto-unwinds** the instant an
  `@close_scope` pops the scope — a `\K` written *after* the lookaround
  (`(?=ab)\K`) is allowed again. This is the property the store's
  facts cannot provide: emitted facts are global and never retracted on
  `@close_scope`, so a leak-free containment gate has to read scopes, not facts.
- The argument is a scope *kind* only (a built-in kind such as `function` /
  `block`, or any custom label like `lookaround`); a name-filtered variant is a
  possible future extension. A missing/empty kind evaluates to *inapplicable*
  (non-blocking), the same convention every built-in follows. It reads only the
  scope chain, so it is fully parser-agnostic.

This is **live in the shipped regex grammar** as of parser release `1.1.101`
(`REGEX-PCRE2-FIDELITY.4.10`): each of the seven lookaround rules opens a
`lookaround` scope at its opener (via a small open-marker rule, since
`@open_scope` fires *after* the rule body), and the `keep_out` rule carries
`@predicate: { name: not_in_scope_kind, args: [lookaround], phase: pre }` — the first grammar consumer of
this primitive. (Today `keep_out` asks `lacks_fact` of a `visibility: lexical` kind instead,
`grammars/regex.ebnf`.) It replaced an out-of-band host validator check (single source of
truth), byte-neutral at the released parse surface.

## 7. Stage 4 — SCOPE: `@open_scope` / `@close_scope`

Facts live in scopes. Scopes form a tree. You declare scope boundaries with:

```ebnf
@open_scope: { kind: class, name: $class_name }
class_declaration := kw_class declared_identifier ... kw_endclass
                  -> {kind: "class", name: $2, body: $4}
                  @close_scope
```

When the rule starts parsing, `@open_scope` pushes a new node onto the
active scope chain. When the rule commits, `@close_scope` pops it (the node
stays in the tree, available for archived queries via future
`resolve_path`-style lookups).

Common scope kinds you'll encounter: `global`, `file`, `package`, `class`,
`interface`, `function`, `task`, `block`, plus custom labels grammar
authors define for domain-specific scopes (generate blocks, covergroups,
constraint blocks, etc.).

⭐ **`@open_scope` fires as an effect *after* its rule's body, so bind it to a
small open-marker rule that matches only the opener token**, and bind
`@close_scope` to the rule that consumes the closer — otherwise the scope
opens only after the region it was meant to cover has already parsed. The
regex grammar's lookarounds (`lookahead_pos_open` / `lookahead_pos`) and, since
`SV-CORPUS-GRAD.3.29`, the SystemVerilog grammar's cross body both use that
shape — as does, since `SV-CORPUS-GRAD.3.38`, the SystemVerilog DPI import
declaration: its `"DPI-C"` spec string opens a `dpi_import` scope (on the token
unique to the construct, not on the `import` keyword a package import shares), its
`;` closes it, and the unsized packed dimension `[]` that IEEE 1800-2017 Annex A
footnote 20 permits *only there* is gated `in_scope_kind(dpi_import)` as a `post`
predicate. The cross case is the smallest complete example of a scope used
for **containment** — IEEE 1800-2017 §19.6.1.3 makes `CrossValType` and
`CrossQueueType` implicit typedefs *in the body of a cross and nowhere else*:

```ebnf
@profiles: ["sv_2017", "sv_2023"]
@open_scope: { kind: cross }
cross_body_open := lbrace -> {kind: "lbrace"}

@profiles: ["sv_2017", "sv_2023"]
@close_scope: { kind: cross }
cross_body_close := rbrace -> {kind: "rbrace"}

cross_body_sv_2017 := cross_body_open cross_body_item* cross_body_close -> {kind: "block", items: $2}
                    | semi                                              -> {kind: "empty"}

# tried at a type use-site only AFTER the store gate has refused the name (an
# ORDERED second branch at the two callers), and only while a `cross` scope is open
@branch_policy: ordered
known_unscoped_data_type_identifier := checked_type_identifier packed_dimension*           -> {type: $1, dims: $2}
                                     | cross_predefined_type_identifier packed_dimension* -> {type: $1, dims: $2}

@profiles: ["sv_2017", "sv_2023"]
@predicate: { name: in_scope_kind, args: [cross], phase: post }
cross_predefined_type_identifier := cross_predefined_type_name -> { body: $1 }

@profiles: ["sv_2017", "sv_2023"]
cross_predefined_type_name := trivia /(?:CrossValType|CrossQueueType)\b/ -> $2
```

Three details carry the design. The open and close markers are two rules
because `cross_body_sv_2017`'s other alternative (`;`) opens nothing, and a
rule-level `@close_scope` would fire for it too and mismatch. The recognizer is
a `pre`-gated *terminal* spelling the two names — a terminal rather than a
lookahead over `type_identifier` because the certificate's witness planner can
render a terminal from its own regex, while a lookahead over a synthesized
identifier refused every sample (measured; the union basis lost
`fully_certified` until the rewrite) — so the two spellings stay ordinary
identifiers everywhere else (`int CrossValType;` at module level still parses
as a variable), the node keeps the `{body: "…"}` shape a declared type has,
and the AST is byte-identical to what the store gate produced before. The
rule is witnessed from a `cross_body` union entry, where the `{` has opened the
scope. It sits *second* in an ordered choice at the two type use-sites rather
than in front of the store gate, because the parse-cost ratchet refused a
dispatcher that tried it first: every type use-site in the corpus paid an extra
rule entry for a gate that fails outside a cross. And the scope check is a
`post` predicate rather than `pre`, because a `pre` gate that consults the store
on the refusal path is a store *read*, and a failure that read the store is
cached epoch-stamped — every later fact emission then re-runs it, which the
ratchet measured as thousands of re-entries of every `data_type` alternative;
as a `post` predicate the store is read only when the text really is one of the
two names. And the names are **not** emitted as facts, because `has_fact` is
store-wide (§2): with `@emit_fact` on the open marker the two facts landed in
the `cross` scope and were still found after the scope closed, which is the
over-acceptance the pin `invalid_cross_predefined_type_after_cross.sv` exists
to refuse.

## 8. Stage 5 + 6 — EXPORT / IMPORT: cross-file facts

When a grammar parses a single file but its constructs reference names
declared in *other* files (`import pkg::*`, includes, etc.), the engine
needs a way to share facts between parse sessions. That's the **library
mechanism**, introduced in `.3.3.4.a` and extended by Stage 5/6 of the
protocol.

### Stage 5 — Export

Export has two halves, and they are deliberately separate:

1. **Where** facts are written — an `@export_to_library` directive on a
   scope-defining rule (a `package_declaration`, a `class_declaration`, …).
   When that rule commits, the engine takes the facts the rule's subtree
   emitted and writes them to a library artefact.
2. **Which** facts are written — the `exportable` flag on each
   `@fact_kind:` declaration. Only facts whose kind is declared
   `exportable: true` are persisted; everything else stays parse-local.

```ebnf
@fact_kind: {
  name: type_binding,
  attributes: [name, kind],
  exportable: true,
  artefact_kind: types
}
```

So you declare a kind exportable once, in its `@fact_kind:` block, and
every `@export_to_library` point automatically persists facts of that kind
— and *only* of kinds marked exportable. A kind you emit for in-parse
queries but never want on disk simply leaves `exportable` at its default
(`false`).

This is fully schema-agnostic: **any** kind a grammar declares exportable
round-trips through the library, not a fixed built-in set. (A grammar that
has not yet declared any `@fact_kind:` schema at all keeps a conservative
transitional default so it does not lose export behaviour before it
migrates.) The artefact is written atomically — a temp file then a rename
— so a crash mid-write never leaves a half-written library.

### Stage 6 — Lazy import

To pull a library artefact's facts into the current parse, attach an
explicit import directive:

```ebnf
@import_from_library: { kind: types, name: $package_name }
package_import_item := kw_import package_identifier "::" ...
```

The engine resolves `<lib-dir>/<scope-kind>/<package_name>.types.facts.json`
and merges its facts into the current scope. The load is **lazy** — only
the index entries are loaded eagerly; attribute values are loaded on demand
when first queried. So importing a giant `uvm_pkg` library doesn't stall
the parser.

## 9. Stage 7 — ROLLBACK: speculation-safe by construction

PEG parsers backtrack. They try one alternative, parse partway through,
discover it doesn't fit, and roll back to try the next. Without
transactional rollback, every fact emitted during the failed alternative
would pollute the store. Queries would see ghost facts. Decisions would be
non-deterministic.

The engine wraps every speculative parse attempt in a transaction. When the
attempt fails, the engine:

1. Reads the transaction's undo log.
2. Removes each undo-logged fact from every index it was inserted into.
3. Pops every scope-open performed during the transaction.
4. Discards every speculative library import.

After rollback, the store is **byte-identical** to its state before the
transaction started.

You don't write any annotation for Stage 7. It's automatic, courtesy of the
generator's `with_semantic_runtime_rule_transaction` wrapper (the
`.3.3.3` IIFE-pattern fix that guarantees the rollback fires on every
non-commit exit path).

The rollback cost is **O(operations undone)** — never proportional to total
store size — so even heavy PEG backtracking (the SystemVerilog grammar
exhibits hundreds of restorations per parse) stays well within the
performance budget.

**The boundary is transactional, not structural.** Effects commit on rule
**success** — *including a zero-length success*. A quantifier's zero-length
guard discards a zero-length iteration *structurally* (it contributes no
node, preventing an infinite loop), but that guard is not a transaction:
the discarded iteration's rule *succeeded*, so its `@emit_fact` persists
(normative — the *Effects Timing* section of
`PGEN_ANNOTATION_NORMATIVE_SPEC.md`, pinned differentially by the
`sem_zero_len_emit` suite case). A zero-width marker emission is a
legitimate idiom; if you want no-effect-when-empty, make the emitting rule
consume at least one byte.

**What a written fact costs under a choice.** A choice whose alternatives can begin alike is read
as a tournament: each alternative that passes its byte guard is tried from the same point, the
longest wins, and the earlier one wins a tie. The store must look the same to every alternative. So
when the best alternative so far has written a fact or opened a scope, the engine takes its effects
out of the store as a *delta* before it tries the next alternative, rolls the store back, and
replays the delta at the end if that alternative still holds. A fact written by the last
alternative that is tried costs none of this. A fact written by an earlier one costs it at each
use. Measured on 2026-12-02 on a candidate of the regex grammar (`ENGINE-UNIVERSAL-SERVICES.136`,
sixth reading): its `atom` rule has 24 alternatives; a mark written by the tenth costs about 11,900
instructions a use (machine instructions retired per parse: the
[Glossary](glossary.md#measurement-vocabulary) says how they are counted and what they are not), and a quarter of the parse of `(?J)a` goes to taking the delta out, rolling
back and replaying. A named group, read by the last alternative, pays about 1,700 instructions
for the question that candidate asks. The released regex parser pays the first price on every lookaround, which opens a
scope and is the fifteenth alternative: 16.9 % of the parse of `(?=a)`, which costs 26,428
instructions where an atomic group `(?>a)` costs 18,465. After a lookahead one later alternative is
still tried: `group`, the last, whose guard is the single byte `(`, because its first form opens
with `"(" !"?" !"*"` and the guard does not yet read a negative lookahead. A guard that can say
"any byte but these", so that `group` is not tried on `(?=` or `(?|`, is that leaf's next slice.

## 10. The multi-index performance story

Behind the scenes, the store maintains multiple indexes per fact-kind. Each
index is a hash map keyed on a composite tuple (declared in `@fact_kind`'s
`indexes:` field). When you call `has_fact(K, N)`, the engine consults the
`(scope, kind, name)` index — one hash lookup, O(1) average.

Before sub-leaf `.3.3.4.b.5.1.1`, every predicate walked the full fact
vector linearly:

```rust
// Old: O(N) per query
self.facts.iter().any(|fact| fact.kind == k && fact.name == n)
```

At uvm scale (~50k facts), that's ~50k comparisons per query, and
predicates fire on every grammar rule. The store would become the parser's
bottleneck.

After multi-index:

```rust
// New: O(1) average per query
self.fact_index.any_with_name(k, n)
```

The same predicate now consults a hash bucket directly — independent of
store size. The Rust types involved are private to `semantic_runtime.rs`,
but you can see the perf budgets in the
[performance contract](../../contracts/PGEN_SEMANTIC_STORE_PERFORMANCE_CONTRACT.md):
`has_fact` ≤ 200ns p99, `fact_count_at_least` ≤ 50ns p99, and so on.

The take-away for grammar authors: **you don't change anything**.
Predicates and `@fact_kind:` declarations look identical regardless of
whether the engine internally uses linear scans or hash indexes. The
performance comes for free.

## 11. A worked example end-to-end

Here is the entire lifecycle for one fact-kind — `variable_binding` —
walked through all seven stages.

```ebnf
# -------- Stage 1: declare the kind --------
@fact_kind: {
  name:           variable_binding,
  attributes:     [name, type_kind, type_ref],
  required:       [name, type_kind],
  indexes:        [(scope, name), (scope, type_kind), (name)],
  scope_kind:     enclosing_block,
  exportable:     true,
  artefact_kind:  bindings,
  description:    "A bound identifier with its declared type."
}

# -------- Stage 4: define scope boundaries --------
@open_scope: { kind: class, name: $1 }
class_declaration := kw_class declared_identifier
                     class_body
                     kw_endclass
                  -> {kind: "class", name: $2, body: $3}
                  @close_scope

# -------- Stage 2: emit on each variable decl --------
@emit_fact: { kind: variable_binding,
              name: $variable_name,
              type_kind: $resolved_type_kind,
              type_ref: $type_ref_body }
variable_decl_assignment := type_descriptor declared_identifier ...

# -------- Stage 3: query at use sites --------
@predicate: { name: has_fact, args: [variable_binding, $1], phase: post }
known_unscoped_variable_identifier := simple_identifier

# -------- Stage 6: import from another package --------
@import_from_library: { kind: bindings, name: $package_name }
package_import_item := kw_import package_identifier "::" ...
```

What happens at parse time:

1. The parser enters a class declaration. **Stage 4** opens a `class` scope
   named after the class identifier.
2. Inside, each `variable_decl_assignment` emits one `variable_binding`
   fact (**Stage 2**). The fact lands in the master Vec and three indexes.
3. Later, a `known_unscoped_variable_identifier` use-site queries
   (**Stage 3**): does a `variable_binding` named `$1` exist? If yes, the
   rule commits; if no, the rule fails and the parser backtracks.
4. If the rule succeeds, the class scope closes (**Stage 4**). At that
   moment, **Stage 5** fires automatically because `exportable: true` —
   every `variable_binding` in this class's scope is written to
   `<lib-dir>/class/<class-name>.bindings.facts.json`.
5. Elsewhere, a `package_import_item` rule that resolves a different
   package triggers **Stage 6** — the engine lazily loads that package's
   bindings into the current scope.
6. If at any point the parser hits a backtrack, **Stage 7** unwinds every
   emit / scope-open / import that happened in the failed transaction.

**Adding a new fact-kind** — say `class_member`, or `covergroup_bin`, or
`assertion_clock` — is one new `@fact_kind:` block plus annotations on the
relevant rules. The seven-stage protocol applies identically. No engine
change needed.

## 12. Where to learn more

- [`docs/proposals/CONTEXT_AWARE_PARSING_DESIGN.md`](../../proposals/CONTEXT_AWARE_PARSING_DESIGN.md) —
  the full design, including the universal-store rationale and the
  architectural principles.
- [`docs/contracts/PGEN_SEMANTIC_STORE_API_CONTRACT.md`](../../contracts/PGEN_SEMANTIC_STORE_API_CONTRACT.md) —
  the public engine API, with preconditions, postconditions, error modes,
  and stability classes.
- [`docs/contracts/PGEN_SEMANTIC_STORE_SCHEMA_LANGUAGE_SPEC.md`](../../contracts/PGEN_SEMANTIC_STORE_SCHEMA_LANGUAGE_SPEC.md) —
  the formal EBNF for every `@fact_kind` / `@emit_fact` / `@predicate` /
  `@open_scope` / `@close_scope` / `@import_from_library` form.
- [`docs/contracts/PGEN_SEMANTIC_STORE_TEST_PLAN.md`](../../contracts/PGEN_SEMANTIC_STORE_TEST_PLAN.md) —
  the cases that must pass before each sub-leaf lands.
- [`docs/contracts/PGEN_SEMANTIC_STORE_PERFORMANCE_CONTRACT.md`](../../contracts/PGEN_SEMANTIC_STORE_PERFORMANCE_CONTRACT.md) —
  the latency, memory, and scalability budgets.
- [Annotation System](annotation-system.md) — the broader annotation
  surface (return annotations + semantic annotations, the two-family model).

## 13. Cheat sheet

```ebnf
# Declare a fact-kind (once, at the top of the grammar):
@fact_kind: { name: <ident>, attributes: [<names>],
              required: [<subset>]?, indexes: [(<tuple>), ...]?,
              scope_kind: <ident>?, exportable: <bool>?,
              artefact_kind: <ident>?, description: <string>? }

# Emit a fact (on rule commit):
@emit_fact: { kind: <kind>, <attr>: <expr>, ... }
<rule_name> := <body> -> <return_shape>

# Query (any phase: pre / branch / post / final):
@predicate <name> args:[<args>] phase: <phase>
<rule_name> := <body>

# Open / close a scope (around a region):
@open_scope: { kind: <ident>, name: <expr> }
<rule_name> := <body> @close_scope

# Import a library (per rule):
@import_from_library: { kind: <artefact_kind>, name: <expr> }
<rule_name> := <body>

# Export — no annotation needed; declare `exportable: true` in @fact_kind.
# Rollback — no annotation needed; automatic on transaction abort.
```

That's the entire user-facing surface of the semantic store. Seven stages,
prescribed forms, no improvisation, and engine machinery designed to scale.
