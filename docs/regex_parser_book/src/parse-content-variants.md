# ParseContent Variants

A node of a PGEN parser has a name, a span and a content, and the content is one of six variants. **In the tree of a pattern only one
of them occurs, `Shaped`, written `"Json"` in a dump.** The rule that the parser enters by, `regex`, has a return annotation, so
everything under it is one typed value. If you read patterns, read [The Json Carrier](json-carrier.md) and the per-rule chapters, and
come back here only when you meet the enum in Rust.

## The six variants

| Variant | Holds | In a dump | Where it occurs |
|---|---|---|---|
| `Shaped(PgenValue)` | the typed value of a return annotation: text, number, `true`, `false`, `null`, array, object | `{"Json": <value>}` | every pattern |
| `Terminal(&str)` | a text of the input, borrowed | `{"Terminal": "a"}` | inside the parser |
| `TransformedTerminal(String)` | a text that `@transform` rewrote | `{"TransformedTerminal": "…"}` | inside the parser |
| `Sequence(Vec<&ParseNode>)` | the parts of a rule body, in order | `{"Sequence": […]}` | inside the parser |
| `Alternative(&ParseNode)` | the branch that a choice took | `{"Alternative": …}` | inside the parser |
| `Quantified(Vec<&ParseNode>, &&str)` | the turns of a repetition, and its mark (`*`, `+`, `?`, or a bounded form such as `0,127`) | `{"Quantified": […, "*"]}` | inside the parser |

"Inside the parser" means: rules below `regex` build such nodes while they parse, and the annotation of the rule above reads them.
They are gone when the parse returns. A parser of another grammar, whose entry rule has no annotation, does return them, and so does
an entry through another rule (`parseability_probe --entry-rule`); that is why the type has them all.

## What an unannotated rule looks like in the tree

Its parts stand in an array, in the order of the rule body: a text is a string, a repetition is an array of its turns, an optional
part that is absent is `[]`, and a choice leaves no trace. This is `ParseContent::to_json_value()`, the same mapping for every
PGEN parser:

| Variant | Its JSON |
|---|---|
| `Shaped(value)` | the value |
| `Terminal(text)` | the text, a string |
| `TransformedTerminal(text)` | the JSON value that the text writes, when it writes one; otherwise the text, a string |
| `Sequence(nodes)`, `Quantified(nodes, _)` | an array of the nodes' contents |
| `Alternative(node)` | the content of the node |

So `a|b` has the `pattern` `[first, [["|", second]]]`: a sequence of the first alternative and a repetition of pairs.

## Spans

The one node that returns carries one span, that of the whole pattern. The values inside `Json` carry none: the tree does not say where
a part of the pattern stands.

## In Rust

A `match` with one arm for each variant, and the parser called without the embedding API:

<!-- BEGIN DERIVED book_snippets.py rust/src/families/regex/book_calls.rs direct -->
<!-- END DERIVED -->

`PgenValue` has one variant for each kind of JSON value (`Null`, `Bool`, `Int`, `UInt`, `Float`, `Str`, `Array`, `Object`) and lives in
the arena of the parse. `to_serde_value()` copies it into a `serde_json::Value` of your own.
