# Semantic Annotations

Where a [return annotation](return-annotations.md) (`-> …`) shapes the *value a rule returns*, a
**semantic annotation** (`@name: value`) shapes the *parser-generation behaviour* — gating a rule on facts
already seen, emitting facts into a semantic store, restricting a rule to a profile, transforming a
matched value, or steering stimuli generation. They are the normative mechanism for making a generated
parser **context-aware**.

This chapter is the grammar-author overview. The deep reference — the full `@name: value` value language,
the complete directive catalog, and the semantic-store lifecycle — is the dedicated
[semantic_annotation parser book](../../semantic_annotation_parser_book/src/welcome.md),
`docs/reference/PGEN_ANNOTATION_NORMATIVE_SPEC.md`, and
`docs/reference/PGEN_SEMANTIC_STEERING_CONTROL_MATRIX.md`.

> **Which text decides.** `docs/reference/PGEN_ANNOTATION_NORMATIVE_SPEC.md` is the normative contract. This chapter
> and the books it names explain it; where they differ, the specification decides (decided 2026-12-22,
> `ANNOTATION-CONTRACT.1`). The points still being settled are listed in `docs/tasks/ANNOTATION-CONTRACT.md`.

## Placement

A standalone `@…` directive binds to the rule that **follows** it (authoritative: `grammars/ebnf.ebnf`,
`grammar_rule := annotation_list? rule_definition`). Place the directive directly above its rule; more than
one may stack:

```ebnf
@emit_fact: { kind: type_name, name: $3 }
type_declaration := "typedef" data_type identifier ";"
```

```ebnf
@predicate: { name: has_fact, args: [type_name, $1], phase: post }
known_type_identifier := identifier
```

The text after `@` is *semantic-annotation source* — its own small value language (literals, structured
`{…}` values, function calls, and `$ref` references). Its *meaning* per directive is the steering
contract.

> ⛔ **A directive inside a rule body acts in few cases today, and is mostly dropped without a word** (measured
> 2026-12-22 on every directive of the registry; `ANNOTATION-PLACEMENT`, whose re-runnable driver is
> `docs/tasks/artifacts/annotation_placement/placement_matrix.py`).
> - **In the middle of an alternative** (`r := "a" @range: 0..255 /[0-9]+/`), none of the 50 directives measured
>   changes the parser or the samples, and nothing is printed. `number = /[0-9]+/ @range: 0..255` accepts `300`.
> - **At the start of an alternative**, 21 act. 18 are dropped without a word, among them `@range`, `@enum`,
>   `@regex`, `@len`, `@constraint`, `@priority`, `@branch_policy` and `@recover`. 10 print a warning about a missing
>   companion that names the wrong cause. `@refusal` is refused with a message naming the placement.
> - **Above the rule**, 48 act. The other two are `@deprecated`, which is metadata, and `@weight`, which nothing
>   reads.
>
> Write every rule-level directive above its rule. Making a dropped placement an error is `ANNOTATION-PLACEMENT.2`.

## The directive catalog (overview)

The directives the AST pipeline interprets, grouped by what they do:

| Group | Directives | Purpose |
| --- | --- | --- |
| Entry | `@entry` | mark the rule where parsing begins — **required, exactly once per main EBNF file** |
| Store: declare | `@fact_kind` | declare a fact kind and its attributes (exportable, …) |
| Store: emit | `@emit_fact`, `@open_scope` | record a fact / open a lexical scope as the parser matches |
| Store: query (gate) | `@predicate` (+ `has_fact` / `lacks_fact` / `fact_attribute_equals` / `len_bounds` / `numeric_bounds` / `fact_count_at_least` / `fact_number_at_least` / …) | accept or reject a rule based on the store |
| Store: compose | `@predicate_def` | name a reusable composed predicate |
| Cross-file | `@export_to_library`, `@import_from_library` | publish / consume facts across compilation artifacts |
| Profiles | `@profiles` | restrict a rule to a grammar profile (e.g. `sv_2017` vs `sv_2023`) |
| Value | `@transform` | post-process a matched value |
| Stimuli | `@sample`, `@literal`, `@example`, `@probe_sample` | steer stimuli generation |
| Stimuli | `@quantified_separator` | rule-level separator the stimuli generator inserts between STACKED quantified renderings of the annotated rule |
| Certificate | `@witness` | rule-level text of the grammar's language whose parse commits the rule; read by the certificate with the grammar's own parser, never by the parser or the generator |
| Stimuli | `@gen_emit_fact`, `@gen_predicate` | GENERATION-side store emission + gate/value-draw for cross-referential constraints that are parse-time-unsound (forward references legal) |
| Layout | `@whitespace_sensitive` | grammar-level layout policy: disable the automatic layout skip (whole grammar or per facet) |
| Profiles | `@default_profile` | grammar-level default dialect profile: what an *unspecified* requested profile resolves to |
| Profiles | `@profile_alias` | grammar-level request-spelling map: which requested spellings resolve to which canonical profile names |
| Profiles | `@profile_includes` | grammar-level inclusion map: which profile's reading a text gets once more when the requested profile refuses it |
| Layout | `@whitespace_characters` | grammar-level set of the characters that separate tokens |
| Layout | `@comments` | grammar-level list of the language's comments; without it the parser skips none |
| Layout | `@glued` | rule-level: no layout in front of this rule's regex terminals |
| Characters | `@character_spellings` | grammar-level table of the spellings that stand for one character (`\n`, `\x41`), read by `value_compare_codepoint` |
| Files | `@source_encoding` | grammar-level list of the encodings that a file of the language may have |

`@semantic_value`, `@generate` and `@dispatch_table` appear in shipped grammars, and `@weight` in the registry, but no
code reads any of them (a search of `rust/src`, 2026-12-22; `ENGINE-UNIVERSAL-SERVICES.169`). This table listed the
first three until that day. Weighted sampling is written as a prefix on an alternative, `@30% a`.

The store-backed gating directives are the heart of context-aware parsing — for example, "only treat this
bare identifier as a type name if a `typedef` already emitted a `type_name` fact for it". A grammar rule
that categorizes a bare identifier into a tracked category (type / class / package / …) **should** consult
the store via a `@predicate` rather than matching the identifier unconditionally.

## A worked shape

```ebnf
@fact_kind: { name: type_name, attributes: [origin] }
@entry: true
prog := item+
item := type_declaration | use
@emit_fact: { kind: type_name, name: $name, origin: typedef }
type_declaration := "typedef" data_type identifier ";" -> {kind: "typedef", name: $3}
use := known_type identifier ";" -> {type: $1, name: $2}
@predicate: { name: has_fact, args: [type_name, $1], phase: post }
known_type := identifier -> {kind: "type_ref", name: $1}
data_type := "int" | "logic"
identifier := /[a-z_][a-z0-9_]*/
```

- `@fact_kind` declares the kind and at least one attribute; `attributes` is required.
- A typedef emits a `type_name` fact for the new name. `type_declaration` returns an object, so the fact's name is
  written as that object's key, `$name`.
- A use site is a known type only if that fact exists: the predicate runs after `known_type` (`phase: post`), so
  `$1` is its identifier.

Measured 2026-12-22 on both backends (`point_cases.py`, `p11z_book_store_templates`): `typedef int my_t; my_t x;`
is accepted, and `my_t x;` and `typedef int my_t; your_t x;` are refused. Until that date this example wrote
`@emit_fact: type_name`, `@predicate: has_fact(type_name, $1)` and a `@fact_kind` without `attributes`. Each is
refused when the grammar loads (`ANNOTATION-CONTRACT.12` and `.13`).

> ⚠️ On a rule that returns an object, a positional reference in `@emit_fact` does not resolve today:
> `name: $3` above this `type_declaration` refuses every text (`p11x_emit_positional_on_template`,
> `ENGINE-UNIVERSAL-SERVICES.201`). Name the object's key, as above.

## Entry rule — `@entry`

Marks the rule where parsing begins (the grammar's start symbol). It is a **rule-level** directive: the
entry is identified by *which rule the annotation is attached to*, so the payload is simply `true` and
never names a rule.

```ebnf
statement := "a" ";"        # helper rules may live wherever reads best

@entry: true
program := statement+       # ← this rule is the entry
```

- **A main EBNF file shall contain one and only one `@entry: true`.** Two declarations are a hard error
  naming both rules.
- It marks a whole rule, so it must sit **directly above a rule definition** — writing it inside a rule
  body (branch-start or mid-sequence) is a hard error rather than a silent no-op.
- The payload must be the boolean `true`. `@entry: false` is an explicit no-op; a rule-name payload such
  as `@entry: program` is rejected (the attachment already says which rule). A **bare `@entry`** with no
  payload is silently ignored by the frontend, so always write `: true`.
- **It is mandatory.** A main EBNF file with no `@entry: true` is rejected at load — there is no
  "first rule defined" fallback any more; see [Grammar File Structure](grammar-file-structure.md) for
  why that fallback was removed.
- `--entry-rule RULE` on the CLI **takes precedence** over a declared `@entry`.

## Layout policy — `@whitespace_sensitive`

By default a generated parser is **whitespace-INSENSITIVE**: it silently skips layout (white space, and the
comments that the grammar declares) before every string terminal and regex token, and consumes trailing
layout after the entry rule. `start := "a" "b"` therefore accepts `ab`, `a b`, ` ab`, and `ab `.

A whitespace-SENSITIVE language opts out with this **grammar-level** directive (declare it once,
directly above a rule — conventionally the entry rule):

```ebnf
# the whole grammar is whitespace-sensitive: every space is literal input
@whitespace_sensitive: true
regex = pattern
```

With `true`, none of the three skips happen — `start := "a" "b"` now accepts **only** `ab`. This is
the policy `grammars/regex.ebnf` declares: in a regex, ` ` is an atom, so `a b` must parse as
three atoms, and a trailing space must not be silently discarded.

The granular form enables individual facets (an absent field means "keep the default skip"):

```ebnf
# only regex tokens are whitespace-sensitive; terminals and trailing layout keep the skip
@whitespace_sensitive: { regex_tokens: true }
systemverilog_preprocessor_file := pp_item*
```

| Field | `true` means the generated parser must NOT … |
| --- | --- |
| `terminals` | skip leading layout before a string terminal (`match_string`) |
| `regex_tokens` | skip leading layout before a regex token (`match_regex`) |
| `trailing` | consume trailing layout after the entry rule (`parse_full`) |

Rules of the road:

- **One declaration per grammar.** Identical duplicates are tolerated; *conflicting* payloads are a
  hard generation error. Malformed payloads (an unknown field, a non-boolean value) are hard errors
  too, and the annotation validator lints them early (`W_SEM_INVALID_WHITESPACE_SENSITIVE_PAYLOAD`).
- **Compile-time only.** The directive carries no runtime semantics — the policy is burned into the
  emitted parser code, and the parse-harness interpreter derives its layout policy from the same
  compiled declaration, so both implementations agree by construction.
- **Provenance.** This directive replaced an engine-internal gate that keyed the layout policy on the
  grammar's *file name* — the policy is now declared in the grammar itself, and any grammar
  (including a scratch/probe grammar) can be whitespace-sensitive. The isolating proof cases live in
  the structural combinator suite (`layout_insensitive_default`, `layout_ws_sensitive_full`,
  `layout_ws_sensitive_regex_tokens`).

## Comments — `@comments`

A parser skips the comments that its grammar declares, and no others. This **grammar-level** directive lists them (declare it once,
directly above a rule — conventionally the entry rule):

```ebnf
# a comment runs from // to the end of its line, or from /* to */
@comments: [ { open: "//" }, { open: "/*", close: "*/" } ]
@entry: true
source_text := item+
```

| Key | Meaning |
| --- | --- |
| `open` | the text that opens the comment; required |
| `close` | the text that closes it; without it the comment ends with its line |

With that declaration `start := "a" "b"` accepts `a /* x */ b`. Without it the same text is refused: there is no built-in comment
mark. A comment whose closing text never comes is refused too, and where two openings begin alike the longer one is read.
Comments stand wherever layout is skipped, so `@whitespace_sensitive` and `@glued` switch them off together with the white space.

> ⚠️ A form's `open` and `close` are fixed text, and the layout skipper calls no rule. So a comment whose closer repeats
> what its opener chose cannot be declared yet: Lua's `--[==[ … ]==]` closes with as many `=` as it opened with.
> `ENGINE-UNIVERSAL-SERVICES.195` adds a form whose closer repeats that run. Until then, a grammar can read such a
> comment with rules under `@whitespace_sensitive`, using the lexical fact idiom of *Quantifiers*, idiom 3.

> The comments of a **grammar file** are another matter: a `.ebnf` file writes them with `#` or `//`, and `grammars/ebnf.ebnf`
> declares exactly that for itself.

The full reference, with the rules for a wrong payload, is in the platform book, *The annotation system*.

## Default profile — `@default_profile`

A grammar that gates rules by dialect profile (`@profiles`) can also declare what an **unspecified**
requested profile means. Without a declaration, requesting no profile leaves the profile guard
permissive — every `@profiles`-gated rule stays active. With this **grammar-level** directive
(declare it once, directly above a rule — conventionally the entry rule):

```ebnf
# an unspecified requested profile means strict pcre2; `relaxed` is the opt-out
@default_profile: pcre2
regex = pattern
```

an unspecified or empty requested profile resolves to the declared default everywhere: the generated
parser's constructor starts on it, `set_grammar_profile(None)` *restores* it (never a permissive
unset state), generation-side profile filtering uses it, and the parse-harness interpreter resolves
it from the same compiled declaration. An **explicit** requested profile always wins.

This is the policy `grammars/regex.ebnf` declares: regex is PCRE2-faithful by default, so the
`@profiles: ["relaxed"]`-gated constructs (`\u`, …) are excluded unless `relaxed` is requested.

The payload is ONE profile name — a bare identifier-shaped scalar (`pcre2`, `sv_2017`) or a quoted
string for names with other characters (`"verilog-2005"`).

Rules of the road:

- **One declaration per grammar.** Identical duplicates are tolerated; *conflicting* payloads are a
  hard generation error. Malformed payloads (empty, non-scalar, non-identifier-shaped) are hard
  errors too, and the annotation validator lints them early
  (`W_SEM_INVALID_DEFAULT_PROFILE_PAYLOAD`).
- **Compile-time only.** The directive carries no runtime semantics — the default is burned into
  the emitted parser (a `DEFAULT_GRAMMAR_PROFILE` constant + the constructor/setter), and every
  other consumer derives from the same compiled declaration.
- **Provenance.** This directive replaced engine-internal gates that keyed the regex→`pcre2`
  default on the grammar's *name* — the default is now declared in the grammar itself, and any
  grammar (including a scratch/probe grammar) can declare one. The isolating proof cases live in
  the structural combinator suite (`profile_unspecified_permissive`, `profile_default_gate`).

## Profile aliases — `@profile_alias`

A profiled grammar can also declare which requested **spellings** resolve to its canonical profile
names, with the **grammar-level** map directive (declare it directly above a rule — conventionally
the entry rule; multiple declarations merge):

```ebnf
# accepted request spellings for this grammar's canonical profiles
@profile_alias: { "2017": sv_2017, "ieee1800-2017": sv_2017, "ieee_1800_2017": sv_2017 }
@profile_alias: { "2023": sv_2023, "ieee1800-2023": sv_2023, "ieee_1800_2023": sv_2023 }
systemverilog_file := trivia source_text trivia
```

A requested profile spelling is looked up **case-insensitively**; a declared spelling resolves to
its canonical target everywhere (the generated parser resolves it inside `set_grammar_profile`, the
registry's profile oracle, generation-side profile filtering, and the parse-harness interpreter all
derive from the same compiled declaration). An **undeclared** spelling is never coerced to a
declared profile. The two command-line tools refuse it by name (since 2026-12-18,
`ENGINE-UNIVERSAL-SERVICES.171`): `ast_pipeline … --grammar-profile nosuch` stops with *"profile
'nosuch' is not declared by this grammar, which declares …"*, and `parseability_probe … --profile
nosuch` exits 2 with `E_UNSUPPORTED_PROFILE`; since 2026-12-21 `ast_pipeline` exits 2 on it as well
(`ENGINE-UNIVERSAL-SERVICES.176`). The library refuses it too, before any reading: the interpreter
with `InterpretError::UnknownProfile`, the parse harness with `HarnessError::UnknownProfile`. The
generated parser's `set_grammar_profile` still takes it as given: it matches no `@profiles` list, and
every rule under a profile is dropped. Name a profile from the parser's `GRAMMAR_PROFILES`.

Keys may be quoted (needed for spellings like `"1364-2005"`) or bare identifier-shaped; targets are
identifier-shaped canonical profile names.

Rules of the road:

- **Merge semantics.** Multiple `@profile_alias` declarations merge into one map (an alias table is
  naturally written in groups). Re-declaring the same spelling with the SAME target is tolerated;
  a *different* target is a hard generation error.
- **Targets must be real.** Every alias target must be a profile the grammar actually declares
  (the union of its `@profiles` list payloads and its `@default_profile`) — a typo'd target is a
  hard error, and alias→alias chains are impossible by construction. A spelling may not shadow a
  canonical profile name. Malformed payloads (non-object, empty object, non-scalar targets) are
  hard errors too, linted early (`W_SEM_INVALID_PROFILE_ALIAS_PAYLOAD`).
- **Compile-time only.** The map is burned into the emitted parser — a sorted
  `GRAMMAR_PROFILE_ALIASES` constant plus case-insensitive resolution in `set_grammar_profile` —
  so every entry point accepts the declared spellings with no caller cooperation.
- **Provenance.** This directive replaced engine alias tables that keyed the SystemVerilog
  request spellings (`2017` → `sv_2017`, …) on the grammar's *name* — the spellings are now
  declared in `grammars/systemverilog.ebnf` itself, and any grammar can declare its own. The
  isolating proof cases live in the structural combinator suite (`profile_alias_resolves`,
  `profile_alias_unknown_passthrough`; the second pins that an undeclared spelling is not coerced,
  and, since `ENGINE-UNIVERSAL-SERVICES.176`, that both backends refuse it before any reading).

## Profile inclusion — `@profile_includes`

A grammar can state that one of its profiles accepts every text another one accepts, with the
**grammar-level** map directive (declare it directly above a rule, conventionally the entry rule):

```ebnf
# `wide` refuses nothing that `strict` accepts
@profile_includes: { wide: strict }
start := wide_only | strict_only | both
@profiles: ["wide"]
wide_only := "w"
@profiles: ["strict"]
strict_only := "s"
both := "b"
```

Asked for `wide`, this grammar accepts `w`, `b` **and** `s`: the reading under `wide` refuses `s`, so
the text is read once more under `strict`, which accepts it. Asked for `strict`, it accepts `s` and
`b` and refuses `w`: the inclusion goes one way.

Rules of the road:

- **The whole text, at most twice.** The second reading starts from the beginning with a new parser.
  It runs only when the first one refused, so a text that the requested profile accepts keeps its
  tree and costs nothing more. When both refuse, the first refusal is reported.
- **Names are canonical and declared.** Both sides must be profiles the grammar declares (its
  `@profiles` lists and its `@default_profile`); an alias is not accepted here, and the lookup comes
  after alias resolution.
- **One step.** A profile that includes itself, a profile with two different included profiles, and a
  chain are hard generation errors. Several declarations merge. A malformed payload is linted early
  (`W_SEM_INVALID_PROFILE_INCLUDES_PAYLOAD`).
- **Who reads twice.** The hosts that build a parser for each parse: the parser registry, the
  embedding API and the parse-harness interpreter. A generated parser runs one reading; code that
  constructs one itself can call `ast_pipeline::read_with_profile_inclusion`.
- **Provenance.** `ENGINE-UNIVERSAL-SERVICES.149`; declared by `grammars/regex.ebnf`
  (`{ relaxed: pcre2 }`) since regex release `1.1.118`. The isolating proof cases live in the
  structural combinator suite (`profile_includes_reads_again`, `profile_includes_one_way`).

## Quantified separator — `@quantified_separator`

A **rule-level** stimuli-generation directive for junction-sensitive (typically line-oriented)
items: declare it directly above the rule whose **stacked quantified renderings** must be kept
apart, and the stimuli generator inserts the separator between successive non-empty renderings of
that rule at every `*` / `+` / bounded-quantifier join — unless the junction is already separated.

```ebnf
# pp_item is a LINE construct whose trailing newline is optional, so two stacked
# renderings could fuse into one line; "\r\n" also counts as separated because
# THIS grammar's own newline token is /\r?\n/.
@quantified_separator: { insert: "\n", satisfied_by: ["\n", "\r\n"] }
pp_item := pp_define | pp_undef | pp_include | ...
```

The shorthand `@quantified_separator: "<sep>"` means "satisfied only by itself". In the object
form, `satisfied_by` lists every junction spelling that already counts as separated — it must
contain `insert`. String payloads support the escapes of a quoted
literal ([Terminals](terminals.md)): `\n`, `\r`, `\t`, `\f`, `\v`, `\u{h…}`, a quote, a backslash. Until 2026-12-17 `\f` and `\v` were read as the letters.

"Already separated" means: the output so far **ends with** — or the incoming rendering **starts
with** — any `satisfied_by` spelling. Alternate spellings are *grammar knowledge*: svpp declares
`"\r\n"` because its own `newline` token is `/\r?\n/`; the engine hardcodes no language-specific
spellings.

Rules of the road:

- **Bind it to the ITEM, not the container.** The directive describes the quantified rule's own
  rendering shape, so every container that stacks it (`pp_item*` appears in four svpp rules)
  inherits the policy from the one declaration.
- **One policy per rule.** Identical duplicate declarations are tolerated; *conflicting* payloads
  are that rule's compile error. Attaching the directive to a **branch** is an error — it is a
  whole-rule property. Malformed payloads are linted early
  (`W_SEM_INVALID_QUANTIFIED_SEPARATOR_PAYLOAD`) and fail generation loudly at the first
  quantifier join that would need them.
- **Stimuli-only, emit-neutral.** The directive steers stimuli generation only: it compiles to
  zero runtime directives, and the annotated rule keeps the fast-path parser emission — declaring
  it changes nothing in the generated parser (pinned by a codegen test).
- **Provenance.** This directive replaced the *last* per-language literal in the stimuli
  generator — a hardcoded `systemverilog_preprocessor` grammar-name gate plus four hardcoded
  container-rule names. The policy is now declared in
  `grammars/systemverilog_preprocessor.ebnf` itself, and any grammar (including a scratch/probe
  grammar) can declare separator cohesion.

## Declared witness — `@witness`

A **rule-level** directive of the certificate (`ENGINE-UNIVERSAL-SERVICES.148`). Write it above a rule, or on one of its alternatives, with one quoted text of the grammar's language whose parse commits that rule:

```ebnf
@witness: "(?x)(a)"
group_open = "(" -> $1
```

The certificate (`--report-certificate-coverage`) reads the text with the grammar's generated parser from the entry rule, under the profile it certifies, and counts the rules of that parse as witnessed when the whole text is read and the declaring rule is committed. A declaration that does not hold is named in the report. The escapes of a quoted literal apply to the text ([Terminals](terminals.md)), the code-point escape among them.

The directive changes neither the generated parser nor the generated samples, and a grammar that declares none gets the report it had. Use it for a rule the sample generator cannot reach yet, and write the reason beside it: the report counts the rules whose only witness is a declared one (`only_declared=`). The platform book describes the pass and its report line (*Grammar well-formedness*, *Declared witnesses*).

## Generation-side store gates — `@gen_emit_fact` / `@gen_predicate`

The generation-side duals of `@emit_fact` / `@predicate`, for **cross-referential constraints
whose parse-time evaluation would be unsound** because the referenced target may legally appear
*later* in the input (forward references). The parseable language is untouched — both directives
steer **stimuli generation only** (zero runtime directives; the annotated rule keeps the
fast-path parser emission, pinned by a codegen test) — but the generator stops emitting
references to targets that do not exist.

```ebnf
# PRODUCER: register each rendered capture name into the GENERATION-time store
# the instant it renders. Bind the emit to a rule whose WHOLE render IS the
# value (an undotted $ref name registers the rule's render).
@gen_emit_fact: { kind: regex_capture_name, name: $name }
capture_name := name -> $1

# CONSUMER: render a name DRAWN from the live store (never an unknown name).
@gen_predicate: { name: has_fact, args: [regex_capture_name, $text], phase: post }
scs_capture_name := name -> $1

# CONSUMER (numeric): render an index drawn from 1..=count(K).
@gen_predicate: { name: fact_count_at_least, args: [regex_capture_group, $value], phase: post }
scs_capture_number := signed_digits -> $1
```

Both payloads are **exactly** the `@emit_fact` / `@predicate` payload schemas, parsed by the same
parsers (lint: `W_SEM_INVALID_GEN_EMIT_FACT_PAYLOAD` / `W_SEM_INVALID_GEN_PREDICATE_PAYLOAD`).
Semantics:

- **The draw.** A `has_fact(K, $ref)` gate makes the annotated rule's whole render a
  seeded-deterministic draw from the live `K`-fact **names**; a `fact_count_at_least(K, $ref)`
  gate draws an integer in `1..=count(K)`, and a `fact_number_at_least(K, $ref, R)` gate one up to the number in
  force, where the alternatives of a region of kind `R` number alike; a literal `fact_count_at_least(K, N)` is a plain
  fixed-count generation gate (no draw). Bind a draw-gated directive to a **dedicated value
  rule** whose whole render is the constrained value.
- **Zero live facts backtrack.** When no `K` fact exists yet, the rule is cleanly
  ungeneratable — the generation tournament falls to a sibling alternative, and the
  certificate-coverage witness pass arms an upstream **producer prelude** instead (targeting the
  gated rule, or any carrier whose mandatory render is forced through it, injects one producer
  iteration upstream so the draw has a live fact).
- **Sound subset, honestly bounded.** The generator only ever references *already-generated*
  targets. A forward-referencing-only position (e.g. a construct whose reference list renders
  *before* the region that could declare the target, generated in isolation) is honestly
  ungeneratable — that is the design, not a defect: the alternative is emitting samples the
  parser's full-input validation rejects.
- **Provenance.** Built for the regex scan-substring capture list
  (`(*scs:('name'))` — PCRE2 validates against the FULL-pattern inventory and forward
  references are legal, so the parse side cannot gate; the generator was emitting ~100%
  contract-rejected scs lists). First consumers: `grammars/regex.ebnf`'s `capture_name` /
  `scs_capture_name` / `scs_capture_number`.

## Lexical annotations

The `[> … ]` / `[>! … ]` follow-restriction is a *lexical* annotation in the same family; it is documented
in [Lookaheads](lookaheads.md) and the platform book's
[Lexical Annotations](../../book/src/lexical-annotations.md) chapter.

## Where to go deep

- [semantic_annotation parser book](../../semantic_annotation_parser_book/src/welcome.md) — the value
  language, the full directive catalog, and the seven-stage semantic-store lifecycle.
- `docs/reference/PGEN_ANNOTATION_NORMATIVE_SPEC.md` — the normative directive semantics.
- `docs/reference/PGEN_SEMANTIC_STEERING_CONTROL_MATRIX.md` — which knob steers which behaviour.
- The platform book's [Annotation System](../../book/src/annotation-system.md) chapter — the
  two-annotation-family overview.

> Reminder: PGEN has no `{? … ?}` semantic-predicate *syntax* (see
> [Rules and Expressions](rules-and-expressions.md)). Context gating is done with a `@predicate`
> annotation, which the codegen genuinely consumes.
