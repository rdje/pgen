# AST Envelope Structure

The parser returns PGEN's typed parse node: `rule_name`, `span` (byte offsets into the text) and `content`, whose `Json` member holds the
tree. The tree's schema version is `1`. For

```json
{"a": [1, "x", true, null], "b": -2.5}
```

`parseability_probe --parse-dump-ast-pretty json` returns, with the members of each node in the reading order:

```json
{
  "content": {
    "Json": {
      "type": "json",
      "value": {
        "type": "object",
        "members": [
          {
            "type": "pair",
            "key": "\"a\"",
            "value": {
              "type": "array",
              "elements": [
                { "type": "number", "value": "1" },
                { "type": "string", "value": "\"x\"" },
                { "type": "boolean", "value": true },
                { "type": "null" }
              ]
            }
          },
          { "type": "pair", "key": "\"b\"", "value": { "type": "number", "value": "-2.5" } }
        ]
      }
    }
  },
  "rule_name": "json",
  "span": { "start": 0, "end": 38 }
}
```

## The nodes

| Text | Node |
| --- | --- |
| the whole text | `{ "type": "json", "value": <value> }` |
| object | `{ "type": "object", "members": [ <pair>, … ] }`, with `[]` for `{}` |
| member | `{ "type": "pair", "key": <string>, "value": <value> }` |
| array | `{ "type": "array", "elements": [ <value>, … ] }`, with `[]` for `[]` |
| string | `{ "type": "string", "value": <string> }` |
| number | `{ "type": "number", "value": <string> }` |
| `true`, `false` | `{ "type": "boolean", "value": true }`, `{ "type": "boolean", "value": false }` |
| `null` | `{ "type": "null" }` |

## Three things to know

1. **`members` and `elements` are flat lists**, in the order of the text. (Until release `1.0.0` they were nested pairs, a first item and a
   list of the rest.)
2. **A string or a key is its spelling**: the characters of the text with their quotation marks, escapes not decoded, and without the white space
   around them. The text ` "A\n" ` gives `"\"\\u0041\\n\""`. So a lone surrogate is kept, and a consumer decodes as it needs.
3. **A number is its spelling too**, a string: `"1"`, `"-2.5"`, `"1e400"`. No precision is lost on the way.
