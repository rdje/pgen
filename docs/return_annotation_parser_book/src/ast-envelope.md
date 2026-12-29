# AST Envelope Structure

When you parse return-annotation source through the embedding API, you get back a structured
**annotation AST** — the parser's representation of the `-> …` payload. This chapter is the canonical
table of node shapes and a worked example. Every shape here is exactly what the corresponding rule's
`-> {…}` annotation in `grammars/return_annotation.ebnf` produces.

## Node shapes

| You write | Parsed annotation node |
| --- | --- |
| `$N` | `{ "type": "positional", "index": "<N>" }` (the index as written) |
| `$text` / `$0` | `{ "type": "matched_text" }` |
| `"…"` / `'…'` | `{ "type": "string", "value": "<inner text>" }` |
| `42` / `-2.5` | `{ "type": "number", "text": "42" }` (the literal as written; the template loader reads it exactly, see [Number literals](references-and-literals.md#number-literals--42--25)) |
| `true` / `false` | a native JSON boolean |
| `null` | `{ "type": "null" }` |
| `{ k: v, … }` | `{ "type": "object", "properties": [ { "key": <k>, "value": <v> }, … ] }` |
| `[ e, … ]` | `{ "type": "array", "elements": [ <e>, … ] }` |
| `$N::T` (`*`) | `{ "type": "extraction", "base": <ref>, "target": "<T>", "spread": "true" }`, and `"spread": []` without the `*` |
| `$N*` | `{ "type": "spread", "base": <expr> }` |
| `$N**` | `{ "type": "flat_spread", "base": <expr> }` |
| `$N.field` | `{ "type": "property_access", "base": <expr>, "property": "field" }` |
| `$N[i]` | `{ "type": "array_access", "base": <expr>, "index": <expr> }` |
| `->` with nothing after it | refused when the grammar loads: "no return template follows `->`" |
| *(no `->` at all)* | no annotation node: the rule returns its default, `$1` for a body of one element, else all of its children in order (the specification's item 1, `docs/reference/PGEN_ANNOTATION_NORMATIVE_SPEC.md`) |

Notes:

- `index` (of `positional`), `text` (of `number`) and an index `target` (of `extraction`) are the digits as written,
  as a string: `"2"`, `"-2.5"`. The template loader reads each exactly, and refuses one that does not fit its type
  (`i64`, a finite `f64`, `usize`), so no value becomes `0` or `1` without a word. Until 2026-12-22 the grammar
  read them with `@transform` defaults and they were JSON numbers here (`ANNOTATION-CONTRACT.15`).
- `target` (of `extraction`) is an index as text, or the string `"first"` / `"last"`.
- `spread` is the string `"true"` when the extraction carried a trailing `*`, and `[]` when it did not: `[]` is the
  value of an optional (`spread_suffix?`) that did not match (read on the interpreter on the template grammar, and
  on both backends on a grammar of the same shape, case `p15s`, 2026-12-22; until then this page said the key was
  absent).
- `properties` and `elements` are **flat, source-order lists** because the grammar builds them with the
  `[$1, $2::2*]` extraction-spread idiom (see [Objects and Arrays](objects-and-arrays.md)).
- nested nodes (`base`, `value`, `index`, …) are themselves nodes of these same shapes — the AST is
  recursive.

## Worked example

The annotation

```text
-> {
     type: "function",
     name: $1,
     params: [$3, $4::2*],
     body: $6
   }
```

parses to (the `expression` node, read on the interpreter on 2026-12-22; the `->` before it is left out):

```json
{
  "type": "object",
  "properties": [
    { "key": "type",   "value": { "type": "string", "value": "function" } },
    { "key": "name",   "value": { "type": "positional", "index": "1" } },
    { "key": "params", "value": {
        "type": "array",
        "elements": [
          { "type": "positional", "index": "3" },
          { "type": "extraction", "base": { "type": "positional", "index": "4" },
            "target": "2", "spread": "true" }
        ] } },
    { "key": "body",   "value": { "type": "positional", "index": "6" } }
  ]
}
```

## From annotation AST to runtime lowering

The annotation AST above is what the PGEN code generator consumes to emit the rule's lowering code. At
runtime the host (`rust/src/ast_pipeline/unified_return_ast.rs`) lowers these nodes into the
`UnifiedReturnAST` model — e.g. a `{type: "matched_text"}` node becomes `UnifiedReturnAST::MatchedText`
(the whole matched span as a string), positional references resolve to the captured child at that
index, and `object`/`array` nodes build the corresponding JSON object/array. This book documents the
parsed-annotation shapes; the `UnifiedReturnAST` lowering and the typed-AST conversion are internal to
the AST pipeline and are not part of the downstream parser contract (see
[Public API](public-api.md) and the integration contract).
