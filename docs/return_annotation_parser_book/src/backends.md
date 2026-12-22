# Backends: Bootstrap vs Generated

The return-annotation parser is special among PGEN parsers: it has **two backends**, exposed as
`ParserBackend::Bootstrap` and `ParserBackend::Generated`. Understanding why explains how the family is
built and which backend you get.

## The chicken-and-egg problem

PGEN generates a parser *from* a `.ebnf` — but generating that parser code requires reading the
grammar's **return annotations** to know how each rule lowers its match. So to generate the parser
*for the return-annotation language itself*, PGEN would already need a return-annotation parser. That
is circular.

PGEN breaks the cycle with a **bootstrap path**:

- The hand-written reader in `rust/src/ast_pipeline/unified_return_ast.rs` reads the template language of
  `grammars/return_annotation.ebnf` without any generated parser. `grammars/builtin_return_annotation.ebnf` names that
  language: since 2026-12-22 (`ANNOTATION-CONTRACT.16`) it holds the template grammar's productions without their
  templates, and the test `the_bootstrap_grammar_is_the_template_grammar_without_its_templates` holds the two equal.
  Until then it was a sketch of the reader that refused every object and every string.
- Because the bootstrap parser is hand-written, it does **not** depend on a generated
  return-annotation parser, so PGEN can use it to generate everything else.

This is why the README states that the annotation parsers are *"generated with bootstrap mode only"*.

## The two backends

### Bootstrap backend (`ParserBackend::Bootstrap`)

- The hand-written parser in `rust/src/ast_pipeline/unified_return_ast.rs`.
- Its language is named by `grammars/builtin_return_annotation.ebnf`, which is the template grammar's.
- **Always part of the published contract** — it has no build-feature prerequisite.
- It applies the input normalization described in [Grammar and Scope](grammar-and-scope.md) (trim,
  strip a leading `->`, empty → passthrough).
- It reads the template grammar's two number shapes only, exactly, and refuses a literal or an index that does not
  fit (`ANNOTATION-CONTRACT.15`). Until 2026-12-22 it took any text an `f64` reads, so `1e3` was `1000` and `inf` a
  float; now `1e3` is refused and `inf` is an identifier, as on the generated backend.
- It reads the template grammar's language, with that grammar's verdict and tree (`ANNOTATION-CONTRACT.16`, embedding
  API `2.4.3`). Until 2026-12-22 it differed at the edges of the language:

  | Template | Before | Now, as on the generated backend |
  | --- | --- | --- |
  | `{a-b: 1}`, `{1: 2}` (a key that is neither an identifier nor a string) | accepted | refused |
  | `$2::first.x`, `$1**.a` (an accessor after an extraction or a spread) | accepted | refused |
  | `$1.a::2`, `($1)::2` (an extraction after an accessor or a parenthesis) | accepted | refused |
  | `"a\"b"` (the grammar's strings have no escapes) | accepted | refused |
  | `[1*]`, `[{a: 1}*]` (a spread of a literal) | accepted | refused |
  | `$1 . a`, `$ 1`, `$1 /* c */` (layout inside a reference) | refused | accepted |
  | `$1::2**` | a flat spread of `$1::2` | a spread of `$1::2*` |

  The unit tests `the_bootstrap_reader_reads_the_template_grammars_language` (a corpus of the language's edges) and
  `every_template_of_every_tracked_grammar_reads_the_same_on_both_readers` hold the two readers to one verdict and one
  tree.

### Generated backend (`ParserBackend::Generated`)

- The generated parser at `generated/return_annotation_parser.rs`, produced from the full language
  grammar `grammars/return_annotation.ebnf` via the bootstrap generator (see
  [Build Recipe](build-recipe.md)).
- Part of the published contract **when `generated_parsers` support is present** in the build.
- Implements the full `2.0.0` language surface this book describes.
- Through the embedding API it reads the tree it parsed, as the pipeline's template loader does, so a template whose
  number literal or index does not fit is refused with `E_PARSE_FAILURE`, as on the bootstrap backend. Until
  2026-12-22 it only parsed, and accepted such a template (`ANNOTATION-CONTRACT.15`). The unit test
  `embedding_api::tests::both_return_backends_give_one_verdict_on_a_number` holds both backends to one verdict.

## Which backend should I use?

You normally should **not** choose a backend by linking a parser module directly. Use the stable
embedding API (`parse_annotation` / `parse_annotation_result` / `parse_annotation_named`) with
`AnnotationFamily::Return`, and let the host route to a backend; pass an explicit `ParserBackend` only
when you specifically need to pin one (for example, to compare bootstrap vs. generated behavior in a
test). The two backends accept the same language and give the same tree: the unit tests named above hold them to it.

See [Public API](public-api.md) for the entry points and selectors, and
[Schema and Versioning](schema-and-versioning.md) for the backend contract and notable shape changes.
