# Welcome — PGEN JSON Parser Integration Reference

This is the integration reference of PGEN's `json` parser, generated from `grammars/json.ebnf`. It sits beside the platform book
(`docs/book/`) and the books of the other parsers, all linked from the platform book's
[Parser Families](../../book/src/parser-families.md) chapter.

**The parser reads the whole of JSON, and nothing that is not JSON.** Its two profiles are the two languages that the standards
define:

| Profile | Standards | A JSON text is |
| --- | --- | --- |
| `rfc_8259`, the default | RFC 8259 (STD 90, December 2017) and ECMA-404, 2nd edition (December 2017), whose syntaxes are "intended to be identical"; also RFC 7159, RFC 7158 and ECMA-404, 1st edition, which have the same syntax | any value: `{"a":1}`, `[]`, `42`, `"x"`, `null` |
| `rfc_4627` | RFC 4627 (July 2006) | an object or an array; nothing else differs |

Two banks hold it to that, in both directions. The texts of the first were written from the sentences of the standards; the second
is the recognized external suite, JSONTestSuite: see [Conformance](external-corpus-characterization.md).

## What this book covers

- [Build Recipe](build-recipe.md): how to generate the parser and parse a file.
- [Grammar and Scope](grammar-and-scope.md): what each rule accepts, with the section of the standard, and the points where the
  standard leaves a choice.
- [AST Envelope Structure](ast-envelope.md): the tree you get, with examples.
- [Conformance](external-corpus-characterization.md): the two banks and how to run them.
- [Grammar Reference](grammar-reference.md): every rule, derived from the grammar.
- [Glossary](glossary.md).
