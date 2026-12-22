# Glossary

Definitions for terms used throughout this book and in the surrounding PGEN documentation. Where a term has both a PGEN-specific meaning and a general regex/parsing meaning, the PGEN-specific one is given.

## Annotation language

The expression language used inside `-> ...` clauses in EBNF rules. Syntactic forms documented in `grammars/return_annotation.ebnf` and `grammars/builtin_return_annotation.ebnf`. Includes positional refs (`$1`, `$2`, ...), object literals, array literals, string/number/boolean literals, the `null` literal, the spread operator `*`, and the flatten-spread `**`.

## AST envelope

The recursive `ParseNode { rule_name, content, span }` structure. "Envelope" = the structural shell that wraps every parser output. Pre-1.1.30 the envelope was the entire AST; 1.1.30+ adds typed-Json content as an inner shape.

## Atom

A grammar-level concept and a rule name in `regex.ebnf`. The `atom` rule's right-hand side is a 25-way Or covering everything that can appear at a "single regex unit" position: a literal char, an escape, a character class, a group, an anchor, a backreference, etc. See [Atom Subtree](rules-atom.md).

## Atom-fallback

A quoted run that no quantifier follows, `\Qab\E`: the rule `piece_quoted_run_quantified` needs a quantifier, so the run is read as one atom, a `quoted_literal`. With a quantifier the rule reads a run of any length from one character on; an empty run takes no quantifier. Documented in [\Q...\E Quoted Literals](examples-quoted-literal.md).

## Bootstrap mode

A build mode where the EBNF grammar parser (used to read other grammars) is itself built without a generated parser available. Activated by the `has_generated_ebnf_parser` cfg flag being absent (set in `build.rs` only when `generated/ebnf.rs` exists). Used in cold-clone builds. See [Build Recipe](build-recipe.md).

## Builtin return annotation parser

A hand-written reader, `UnifiedReturnAST::parse_bootstrap` in `rust/src/ast_pipeline/unified_return_ast.rs`, that reads the return-annotation language without a generated parser, so that the generated one can be built. Since 2026-12-22 (`ANNOTATION-CONTRACT.16`) it reads the whole language of `grammars/return_annotation.ebnf`, with that grammar's verdict and tree; `grammars/builtin_return_annotation.ebnf` names the same language. (This entry named a file `builtin_return_annotation_parser.rs`, which does not exist, and called the language a subset; corrected 2026-12-22.)

## Byte-equivalence

The invariant that the typed JSON value obtained through
`parse_full_regex(input).content.to_json_value()` is stable across releases
for the same input (historically stated against the removed
`parse_regex_typed()` entry, which returned the identical value). See
[Schema Versioning](schema-versioning.md).

## Char class / character class

Both terms refer to `[abc]`-style regex syntax. The book uses "character class" in prose. The grammar rule is `char_class`. Inside character classes, sub-rules are prefixed with `class_` (e.g. `class_literal`, `class_range`).

## Class item

A single element within a character class body. Branches: `class_range`, `class_literal`, `class_escape`, `quoted_class_literal`, `posix_class`, `stray_class_end_quote`. See [Character Class Subtree](rules-char-class.md).

## Cold clone / cold-clone build

Building PGEN from a fresh `git clone`, where no `generated/*` files exist yet and no prior build state is available. The bootstrap recipe (`make regex_parser_bootstrap` or `make regex_parser_fresh`) handles this case. See [Build Recipe](build-recipe.md).

## Concatenation

A grammar rule and a regex concept. The `concatenation` rule produces a flat sequence of pieces — `concatenation = piece+ -> [$1**]`. The `**` flatten-spread is what produces the flat array (without it, the output would be a deeply-nested chain of Quantified wrappers).

## Counted quantifier

A quantifier of the form `{n}`, `{n,}`, `{,m}`, or `{n,m}`. Parsed by the `counted_quantifier` rule (`-> $3`, lifts the body's typed shape), with body parsed by `counted_quantifier_body` (4 explicit branches each emitting a typed `{min, max}` object — `min` is always integer, `max` is integer-or-null for the unbounded form). Both rules annotated in slices 3+4 of the typed-shape campaign.

## Discriminator

The field in a Json object whose value tells the consumer which kind of object this is. In the regex AST, the convention is `"type"`: `"regex"`, `"piece"`, etc. See [The Json Carrier](json-carrier.md).

## EBNF

Extended Backus-Naur Form. PGEN's grammar source language. The regex grammar lives at `grammars/regex.ebnf`. The grammar of EBNF itself lives at `grammars/ebnf.ebnf` (parsed by the generator-of-generators, called the EBNF frontend in this codebase).

## EBNF frontend

The Rust pipeline that reads a `.ebnf` file and produces an `IR` (intermediate representation) that downstream tools (like the AST pipeline / codegen) consume. Located in `rust/src/ebnf_frontend/`. Replaces the old `ebnf_to_json.pl` Perl frontend, which had limitations and is no longer used.

## Flatten-spread

The `**` operator in the return annotation language. Like `*` (spread), but unwraps one level of nested array structure. Used in `concatenation = piece+ -> [$1**]` to produce a flat piece array instead of a nested-Quantified shape. Added in 1.1.31. The codegen recognises four child-content shapes as "array-like" and unwraps them one level: `Sequence`, `Quantified`, `Json(Value::Array(_))`, and `Alternative` (recursively peeled until one of the first three is reached). The `Alternative`-peel was added in 1.1.40 (PGEN-RGX-0077 fix); pre-fix `Alternative`-wrapped children silently fell into a "push as-is" arm and the spread was lost — producing one extra wrap layer for `\Q...\E quantifier?` shapes.

## Greediness mode

For quantifiers, the suffix that determines match strategy: nothing = greedy (default), `?` = lazy (minimum match), `+` = possessive (no backtrack). The `quant_suffix` rule emits `[]` (greedy), `"lazy"`, or `"possessive"` accordingly.

## Json carrier

The typed shape produced by a return annotation. Since the REPRESENTATION landing (2026-07-16) it is carried natively as `ParseContent::Shaped(PgenValue)` — an arena-backed `Copy` value that serializes under the same `"Json"` wire tag with byte-identical output (earlier releases carried it as `ParseContent::Json(serde_json::Value)`; `to_json_value()`/`to_serde_value()` convert). See [The Json Carrier](json-carrier.md).

## Lookaround

`(?=...)`, `(?!...)`, `(?<=...)`, `(?<!...)`, plus PCRE2's non-atomic and alpha-form variants. Zero-width assertions matched without consuming input. See [Groups and Alternations](examples-groups-alt.md).

## Or rule / alternation rule

A grammar rule whose right-hand side is `A | B | C ...`. The codegen wraps the matched alternative in `ParseContent::Alternative(boxed)`. Annotated Or rules with per-branch `-> ...` produce the branch-specific output (e.g. `quant_suffix` 2-branch Or both annotated to strings).

## ParseContent

The Rust enum carrying the inner content of a `ParseNode`. Six variants: `Terminal`, `TransformedTerminal`, `Json`, `Sequence`, `Alternative`, `Quantified`. See [ParseContent Variants](parse-content-variants.md).

## ParseNode

The Rust struct envelope: `{ rule_name, content, span }`. The unit of recursion in the AST. Top-level node is always `rule_name = "regex"` for regex parses.

## Parser release

A versioned release of the PGEN parser library. Tagged in git. Different from "schema version" — see [Schema Versioning](schema-versioning.md).

## PCRE2

Perl Compatible Regular Expressions, version 2. The reference implementation whose syntax the regex grammar targets. Authoritative documentation at `pcre2pattern(3)`.

## PEG

Parsing Expression Grammar. The parser semantic that PGEN implements. Key property: alternation is **ordered** — `A | B` tries A first; if A succeeds, B is never tried. This is unlike CFG/Yacc which may try all alternatives.

## Piece

A grammar rule and a regex concept. A `piece` is one regex unit: an atom optionally followed by a quantifier, OR (under PGEN-RGX-0074's new branch) a quoted-run member. Pieces are the elements of a `concatenation`.

## Probe

The `parseability_probe` binary — a CLI wrapper around `pgen::embedding_api`. Exposes 4 sub-commands: `--supports`, `--parse`, `--parse-dump-ast`, `--parse-dump-ast-pretty`. The book and contract use it to capture canonical AST shapes. See the [`parseability_probe` CLI Reference](../../reference/PARSEABILITY_PROBE.md) for the full flag set, exit codes, output formats, and registered grammars.

## Quantifier

`*`, `+`, `?`, `{n}`, `{n,}`, `{,m}`, `{n,m}` plus suffix `?` (lazy) or `+` (possessive). Parsed by the `quantifier` rule.

## Quantified

A `ParseContent` variant: `Quantified(Vec<ParseNode>, &'static str)`. Holds the children of a `?`/`*`/`+` grammar quantifier and the marker `"?"`, `"*"`, `"+"`. Distinct from regex-level quantifier — Quantified is the codegen's output shape for grammar repetition.

## Quoted run

The PGEN-internal name for the inner contents of `\Q...\E`. The `piece_quoted_run_quantified` branch handles `\Q...\E quantifier`, splitting per-char so the quantifier binds to the last char only (per PCRE2 semantics).

## Recursive envelope

The pre-1.1.30 AST shape, where every rule produced a `Sequence` / `Alternative` / `Quantified` / `Terminal` envelope and consumers walked the structure recursively. Still present for unannotated rules; replaced by `Json` carrier for annotated rules. See [Migration](migration-from-recursive-envelope.md).

## Return annotation

The `-> ...` clause attached to an EBNF rule's right-hand side. Determines what the rule emits at runtime. Distinct from semantic annotations (`@xxx:`).

## RGX

A downstream consumer of the PGEN regex parser. RGX uses the regex parser's AST as its source-of-truth representation for compiling/evaluating regex patterns. This book's primary audience.

## Schema version

A version number tracking an output shape, distinct from the parser release version. The bare
label is overloaded across surfaces — it may mean the **regex AST-dump schema version**
(`family_contracts["regex"].ast_dump_schema_version`, currently `1` — what per-release changelog "Schema version"
rows track), the **embedding-API schema version** (`EmbeddingApiContract.schema_version`,
currently `3`), or the contract's `0.x` **shape-milestone labels**. See
[Schema Versioning](schema-versioning.md) for the disambiguation table.

## Semantic annotation

The `@xxx: ...` clause attached to an EBNF rule. Specifies semantic transforms (e.g. `@transform: str::parse::<usize>().unwrap_or(0)`) or runtime-validation predicates. Distinct from return annotations.

## Slice

A small, focused unit of work — typically one rule's annotation or one bug fix. The campaign for task #40 ("Annotate regex.ebnf for full AST usability") proceeds slice-by-slice, one rule per slice, with contract bumps per slice.

## Span

A `start..end` byte range in the original input. Every `ParseNode` carries one. Useful for source-location reporting; see [AST Envelope](ast-envelope.md) for caveats on synthetic-node spans.

## Spread operator

The `*` operator in the return annotation language: `[$1, $2*]` means "include $1, then spread $2's contents into the array." Distinct from `**` (flatten-spread) which unwraps an extra layer.

## Tier 1 / 2 / 3 stability

The three-tier classification of stability guarantees. Tier 1 = stable surface API; Tier 2 = annotated rule shapes; Tier 3 = unannotated rule shapes. See [Schema Versioning](schema-versioning.md).

## Typed parser entry (removed)

The former opt-in `parse_regex_typed()` entry point, removed 2026-07-20
(PARSER-NEUTRALITY.1 — no per-parser extension mechanism). For the same
typed JSON value call `parse_full_regex(input)?.content.to_json_value()`
(byte-identical output).

## Un-annotated chain

A descent through multiple rules that all use implicit `-> $1` (single-positional pass-through), producing nested Alternative-wrapped layers in the AST. Consumer descent recipe: keep unwrapping one-element arrays until reaching a non-array. **Largely historical for regex consumers**: the typed-shape campaign eliminated the consumer-facing chains (the classic example — `escape_unit → simple_escape → any_char → /char/`, four wrappers around one terminal — is now the flat `{type:"escape",kind:"shorthand",char}` object); the term survives for the deliberately-raw outer `pattern` carrier and grammar-internal shapes.

## UnifiedReturnAST

The Rust enum representing parsed return-annotation expressions, defined in `rust/src/ast_pipeline/unified_return_ast.rs`. Variants: PositionalRef, StringLiteral, NumberLiteral, BooleanLiteral, NullLiteral, Object, Array, Spread, FlattenSpread, PropertyAccess, ArrayAccess, QuantifiedExtraction, Identifier, Passthrough.

## Grammar Reference (derived)

The chapter [Grammar Reference](grammar-reference.md): every rule of `grammars/regex.ebnf` in grammar order, with the profiles it is live under, the rules that reference it, whether it emits a typed shape, and its definition rendered from the raw AST the code generator reads; above them, the profile-gated rules and every AST `type` / `kind` value with the rules that emit it. GENERATED by `scripts/report_grammar_reference.sh`, never edited by hand; the parser book gate holds it to the grammar in two tiers (the grammar bytes' sha256 it names equals the file's; a fresh derivation equals what is published when the debug `ast_pipeline` exists). Added 2026-11-04 (`PARSER-BOOK-LOCKSTEP.2`) on the director's order that every PGEN parser's book stay in lockstep with its EBNF.
