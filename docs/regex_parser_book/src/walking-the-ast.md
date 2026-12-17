# Walking the AST

This chapter shows how to traverse the AST end-to-end. Read it after [AST Envelope Structure](ast-envelope.md), [ParseContent Variants](parse-content-variants.md), and [The Json Carrier](json-carrier.md).

## Get the tree

<!-- BEGIN DERIVED book_snippets.py rust/src/families/regex/book_calls.rs tree-of -->
<!-- END DERIVED -->

`dump_json` is the whole node; the tree is what stands under `content.Json`. From here on there is only JSON.

## Visit every typed node

The pattern, its pieces, quantifiers, atoms, anchors, escapes, references and the members of a class carry a `type`. A walk that asks
nothing else of the tree needs no knowledge of the rules:

<!-- BEGIN DERIVED book_snippets.py rust/src/families/regex/book_calls.rs walk -->
<!-- END DERIVED -->

For `(a|b+)c` it meets one `regex`, four `piece`, one `atom` (the group) and one `quantifier`.

## Lower the tree into your own

A consumer that compiles patterns turns the tree into nodes of its own. The shape of the work, on the literal text, the groups and the
alternatives; `alternatives`, `pieces` and `atom_kind` are three short functions over the tree:

<!-- BEGIN DERIVED book_snippets.py rust/src/families/regex/book_calls.rs alternatives -->
<!-- END DERIVED -->

<!-- BEGIN DERIVED book_snippets.py rust/src/families/regex/book_calls.rs atom-kind -->
<!-- END DERIVED -->

<!-- BEGIN DERIVED book_snippets.py rust/src/families/regex/book_calls.rs lower -->
<!-- END DERIVED -->

The last arm matters: a construct your program does not handle is named, so a pattern that uses it fails in your program with a reason
instead of matching something else. The per-rule chapters have the reading of each kind: [quantifiers](rules-quantifier.md),
[anchors](examples-anchors.md), [escapes](examples-escapes.md), [classes](rules-char-class.md), [groups](rules-groups.md),
[references](rules-atom.md).

## What stands where

| In the JSON | What it is |
|---|---|
| an object with a `type` | a construct; read `type`, then `kind` where there is one |
| an object without a `type` | the value of one field, such as the `{"sign": …, "value": …}` of a number or the condition of a conditional; its place says what it is, and its `kind` where it has one |
| an array | a list, or the parts of a rule without an annotation, in order |
| `[]` in the place of one value | an optional part that the pattern does not have |
| `null` | an absence that the grammar writes itself: no upper bound of a quantifier, no language of a code block |
| a string | text of the pattern |

## The `pattern` field's nesting depth

A common tripping point: the `pattern` field of the top-level `regex` Json object has visible nesting:

```json
"pattern": [[[{...piece...}, {...piece...}]], []]
```

That's NOT four-deep accidental nesting — it's the result of the un-annotated layers between `regex` and `piece` in the grammar:

- Outer level 1: `pattern -> alternation` Sequence (two elements: alternative, restQ).
- Outer level 2: alternative's `concatenation?` Quantified (0 or 1 of concat).
- Outer level 3: `concatenation = piece+ -> [$1**]` array of pieces (this is where the actual content lives).
- Inner: `[]` empty array — the `("|" alternative)*` rest from alternation, empty when there's no top-level `|`.

A consumer can traverse this by either:

1. **Walking deeply** — recurse into each level until you reach the piece array at the bottom.
2. **Pulling pieces directly** — if you only care about pieces, navigate `pattern[0][0]` to get straight to the array of piece-objects (when there are no top-level alternations).

The Per-Rule Shape Reference chapters document each layer in detail.

## Handling alternation

For `a|b`, the `pattern` field looks like:

```json
"pattern": [
  [[{atom: "a", ...}]],   // first alternative's concat
  [
    ["|", [[{atom: "b", ...}]]]   // second alternative as a |-prefixed pair
  ]
]
```

The first alternative is at `pattern[0]`. The remaining alternatives are in `pattern[1]`, which is a `*`-quantified group of `("|" alternative)*` pairs. Each pair's `[1]` slot is the actual alternative.

For your consumer, this means: alternation is a 2-step extraction — pull `pattern[0]` for the first alternative, then iterate `pattern[1]` extracting each pair's index-1 slot.

The shape examples in [Groups and Alternations](examples-groups-alt.md) make this concrete with actual probe output.

## Handling quantifiers

Every piece carries a `quantifier` slot. As of slice 6 (post-1.1.34) the slot is fully typed:

- **No quantifier:** `"quantifier": []` (empty array — the un-matched `quantifier?` slot).
- **With quantifier:** `"quantifier": {"type": "quantifier", "min": <int>, "max": <int|null>, "greediness": <"lazy"|"possessive"|[]>}`.
  - `min` is always a non-negative integer.
  - `max` is a non-negative integer for bounded quantifiers, or JSON `null` for unbounded (`*`, `+`, `{n,}`).
  - `greediness` is `"lazy"` (when source has `?` suffix), `"possessive"` (when `+` suffix), or `[]` (the un-matched `quant_suffix?` slot — corresponds to PCRE2's "greedy" default; consumers map `[]` → `"greedy"`).

The whole quantifier subtree is annotated as of slice 6: `digits`, `quant_suffix`, `counted_quantifier_body`, `counted_quantifier`, `quant_base`, and `quantifier`. Walking is a six-line typed-field read — no Sequence-wrapper digging, no string-vs-object dispatch. See the [Quantifier Subtree](rules-quantifier.md) chapter for the full walker recipe.

## Handling `\Q...\E` quoted runs

For `\Qab*\E{2,}`, the parser emits 3 separate pieces (per PCRE2 semantics, fixed in PGEN-RGX-0074):

```json
"pattern": [
  [[
    {atom: "a", quantifier: [], type: "piece"},
    {atom: "b", quantifier: [], type: "piece"},
    {atom: "*", quantifier: [...{2,}...], type: "piece"}
  ]],
  []
]
```

Each prefix character (`a`, `b`) is its own piece with empty quantifier. The trailing character (`*`) takes the quantifier. Consumers should treat each piece independently — there's no special "this came from a `\Q...\E` block" marker. PCRE2 semantics dictate that's correct: the runtime behavior of `\Qab*\E{2,}` is identical to `ab\*{2,}`.

The [\\Q...\\E Quoted Literals](examples-quoted-literal.md) chapter has the full family table.

## A complete example — walking `a*?`

Input: `a*?`

```json
{
  "content": {
    "Json": {
      "pattern": [
        [[
          {
            "atom": "a",
            "quantifier": {"type": "quantifier", "min": 0, "max": null, "greediness": "lazy"},
            "type": "piece"
          }
        ]],
        []
      ],
      "type": "regex"
    }
  },
  "rule_name": "regex",
  "span": { "start": 0, "end": 3 }
}
```

A consumer walks this by:

1. Top-level `regex`: extract `pattern`.
2. Navigate `pattern[0][0]` to reach the array of pieces (one piece in this case).
3. For each piece, dispatch on `type: "piece"`:
   - `atom`: `"a"` — a bare string means literal text; a typed object means a
     structural construct, dispatched on `type` + `kind` (see the
     [atom identification table](rules-atom.md#identification-table--what-kind-of-atom-is-this)).
   - `quantifier`: the typed object `{"type":"quantifier","min":0,"max":null,"greediness":"lazy"}`
     — `min`/`max` are the normalized bounds (`max: null` = unbounded) and
     `greediness` is `"lazy"`, `"possessive"`, or `[]` (greedy default).

This produces consumer-side: `Piece(atom="a", quantifier=Star, greediness=Lazy)`.

## Where a construct stands in the pattern

The tree does not say. It carries one span, that of the whole pattern, and the values under `Json` carry none. They cannot be counted
back from the tree either: a blank that the option `x` ignores leaves no trace in it. A refused pattern does have a place: the
diagnostic's `location` (see [Public API Surface](public-api.md#embedding-api-surface)).
