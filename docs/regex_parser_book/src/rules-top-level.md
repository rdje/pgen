# Top-Level Rules: regex, pattern, alternation, alternative, concatenation

These five rules together describe how the top-level structure of a regex is shaped. Reading order: outermost (`regex`) inward to where pieces live (`concatenation`).

## `regex`

```ebnf
regex = entry_alternation xmode_pop?
-> {type: "regex", pattern: $1}
```

The entry rule. Always emits `Json(Object({"type": "regex", "pattern": <pattern-content>}))`. Since release `1.1.117` it ends with `xmode_pop?`, an empty rule that closes the scope an option setting `x` or `xx` opened at the pattern's level ([modifiers](rules-modifiers.md)); it returns nothing, and the shape is unchanged.

**REGEX-PCRE2-FIDELITY.4.8 — the entry is `entry_alternation`, not the shared `pattern`.** This is
the *distinguished entry chain* (grammar design A″) that encodes PCRE2's start-option **position**
rule structurally. `entry_alternation` mirrors the shared `alternation` byte-for-byte, except its
first alternative (`entry_alternative → entry_concatenation`) alone may carry a leading start-option
run. Every later `|`-alternative and every nested pattern (inside a group) routes through the shared
`alternative`/`concatenation`, which have no start-option branch — so a `(*UTF)`/`(*CRLF)`-class start
option is reachable ONLY as a contiguous prefix of the whole pattern, before any construct and not
nested at any depth. See [`entry_concatenation`](#the-entry-chain--entry_alternation--entry_alternative--entry_concatenation) below. The
emitted `pattern` shape is unchanged (the entry rules mirror the shared rules exactly).

(Pre-1.1.34 the rule was `regex = pattern?` — the trailing `?` was redundant: `pattern → alternation → alternative = concatenation?` already handles emptiness, and the `?` only existed to compensate for a since-fixed codegen bug — see [PGEN-RGX-0075 in the changelog](changelog-index.md#1134--contract-1136--pgen-rgx-0075-typed-shape-correctness-for-multi-piece-concatenation).)

### Shape

| Field | Type | Notes |
|---|---|---|
| `type` | `"regex"` (string literal) | Discriminator. |
| `pattern` | array | The structural body, always a 2-tuple `[<head_alternative>, <tail>]`. See `pattern` below. For an empty input, head is `[[]]` and tail is `[]`. |

### Example — input `a`

```json
{
  "content": {
    "Json": {
      "type": "regex",
      "pattern": [[[{ "atom": "a", "quantifier": [], "type": "piece" }]], []]
    }
  },
  "rule_name": "regex",
  "span": { "start": 0, "end": 1 }
}
```

The `pattern` field's array nesting is documented in the per-rule sections below.

## `pattern`

```ebnf
pattern = alternation
-> $1
```

A passthrough — `pattern` returns whatever `alternation` returns.

### Shape

Whatever shape `alternation` produces. With `alternation` currently un-annotated, this is a 2-element `Sequence` (in raw envelope form) or a 2-element JSON array (in serialised form): `[<first-alternative>, <rest>]`.

The `pattern` field of the top-level `regex` Json object IS this 2-element array.

### Example

For `a`:

```json
"pattern": [
  [[{ "atom": "a", "quantifier": [], "type": "piece" }]],
  []
]
```

- `pattern[0]` is the first alternative's content.
- `pattern[1]` is the (zero-or-more)-tail of additional `|`-separated alternatives, empty when there's no `|`.

## `alternation`

```ebnf
alternation = alternative ("|" alternative)*
```

Currently **un-annotated** — emits the raw 2-element Sequence shape.

### Shape

```text
Sequence([
  <alternative-node>,        // the first alternative
  <Quantified-* of pairs>    // the ("|" alternative)* tail
])
```

In JSON form: a 2-element array.

### When alternation is empty (no `|` operator)

`pattern[1]` is `[]` (the empty `*` group).

### When there's one `|` (e.g. `a|b`)

`pattern[1]` is a 1-element array, where the element is itself a `["|", <alternative>]` pair.

### When there's many `|` (e.g. `a|b|c|d`)

`pattern[1]` is an N-element array, each element a `["|", <alternative>]` pair.

### Example — input `a|b`

```json
"pattern": [
  [[{ "atom": "a", "quantifier": [], "type": "piece" }]],   // first alt
  [
    [
      "|",
      [[{ "atom": "b", "quantifier": [], "type": "piece" }]]   // second alt
    ]
  ]
]
```

The consumer extraction pattern for collecting all alternatives:

```rust
fn extract_alternatives(pattern: &Value) -> Vec<&Value> {
    let mut alts = vec![];
    let arr = pattern.as_array().unwrap();
    alts.push(&arr[0]);                            // first alternative
    if let Some(rest) = arr.get(1).and_then(|v| v.as_array()) {
        for pair in rest {
            // pair is [", <alternative>] — extract index 1
            if let Some(p) = pair.as_array() {
                alts.push(&p[1]);
            }
        }
    }
    alts
}
```

## `alternative`

```ebnf
alternative = ignored_run? concatenation{0,1}
-> $2
```

**A sequence since the speed repair of release `1.1.117`** (the maintenance update of 2026-12-15). First the text that PCRE2 ignores at the alternative's start (`ignored_run?`: a comment group, and under the option `x` blanks and `#` comments), then a concatenation or nothing. `concatenation{0,1}`, returned by `$2`, is the value an optional concatenation gave in release `1.1.116`: `[]` when it is absent, the concatenation in a list of one when it is present. A concatenation opens with a piece that is not ignored text ([`real_inner_piece`](#concatenation)), so an alternative that holds nothing but ignored text (`a|(?#c)`) holds no concatenation and returns `[]`, as the empty side of `a|` does. The release's first build wrote this rule as a choice of two branches behind a lookahead to the alternative's own end (`!empty_alternative_ahead`), and every alternative of every pattern paid that lookahead before its first piece. The JSON is the same in each form.

### Shape

In JSON form: a 1-element array containing the `concatenation`'s typed shape (when matched), or an empty array (when the alternative was empty — e.g. in `a|`).

### Example

For `a` (the first alt of input `a`):

```json
[[{ "atom": "a", "quantifier": [], "type": "piece" }]]
```

That outer single-element array is the list `concatenation{0,1}` gives when the concatenation is present. The inner `[{...piece...}]` array is the `concatenation`'s output (next).

For an empty alternative (e.g. the empty side of `a|`):

```json
[]
```

## `concatenation`

```ebnf
concatenation = real_inner_piece{1,1} inner_piece*
-> [$1**, $2**]
```

**Annotated** with `[$1**, $2**]`, the flatten-spread of the first piece and of the pieces after it. Emits a flat array of piece objects: the array that `inner_piece+ -> [$1**]` gave before the speed repair of release `1.1.117`. The first piece is a `real_inner_piece`, which is `inner_piece` without its ignored-text alternative: the ignored text at an alternative's start is read by [`alternative`](#alternative) and by no other rule. A piece after the first may be ignored text; it returns `[]` and adds nothing to the array. `inner_piece` is the piece of a nested pattern; at the pattern's own level the same two rules are `top_concatenation = real_piece{1,1} piece*` and `top_alternative` (see the entry chain below), where `piece` also reads an unterminated `\Q`.

### Shape

`Json(Array([<piece-object>, <piece-object>, ...]))` — a flat list of pieces. The `**` flatten-spread operator iterates each piece node and, if any piece's content is itself a Sequence (e.g. from the `piece_quoted_run_quantified` branch which produces `Sequence([prefix-pieces..., last-piece-with-quantifier])`), unwraps one level so the children appear inline.

In JSON form: a single array of piece objects.

### Example — input `abc`

```json
"pattern": [
  [[
    { "atom": "a", "quantifier": [], "type": "piece" },
    { "atom": "b", "quantifier": [], "type": "piece" },
    { "atom": "c", "quantifier": [], "type": "piece" }
  ]],
  []
]
```

The flat array of 3 piece objects is the `concatenation` output, lifted into `pattern[0][0]` through the alternation/alternative wrappers.

### Example — input `\Qab*\E{2,}`

The `piece_quoted_run_quantified` branch emits a `Sequence` of pieces, which `concatenation`'s `**` flatten-spread lifts inline:

```json
"pattern": [
  [[
    { "atom": "a", "quantifier": [],          "type": "piece" },
    { "atom": "b", "quantifier": [],          "type": "piece" },
    { "atom": "*", "quantifier": [<{2,}>],    "type": "piece" }
  ]],
  []
]
```

Same flat shape as `abc` — the `\Q...\E` quoted-run is invisible in the output, exactly as PCRE2 semantics dictate (the runtime behavior of `\Qab*\E{2,}` and `ab\*{2,}` is identical).

## the entry chain — `entry_alternation` / `entry_alternative` / `entry_concatenation`

```ebnf
entry_alternation = entry_alternative ("|" top_alternative)*
entry_alternative = entry_concatenation -> [$1]
                  | ignored_run? top_concatenation{0,1} -> $2
entry_concatenation = start_option_piece+ piece*
-> [$1*, $2**]
top_alternative   = ignored_run? top_concatenation{0,1}
-> $2
top_concatenation = real_piece{1,1} piece*
-> [$1**, $2**]
```

**The form of the speed repair of release `1.1.117`** (2026-12-15). `entry_concatenation` reads a first alternative that opens with a start option, and that alone. A first alternative without one is the second alternative of `entry_alternative`, which is written as every later alternative of the pattern is (`top_alternative`): ignored text, then a concatenation or nothing. The release's first build put a lookahead to the alternative's end before each of them (`!empty_alternative_ahead`). `top_alternative` and `top_concatenation` are [`alternative`](#alternative) and [`concatenation`](#concatenation) with `piece` in place of `inner_piece`: an unterminated `\Q` is a piece of the pattern's own level alone.

**REGEX-PCRE2-FIDELITY.4.8 (grammar design A″).** `regex` enters through this chain instead of the
shared `pattern`. The three rules mirror their shared counterparts' shape byte-for-byte — the only
difference is that `entry_concatenation` has a first branch that admits a leading run of
[`start_option_piece`](rules-piece.md#piece) (a `(*UTF)`/`(*CRLF)`/`(*LIMIT_HEAP=…)`-class start
option). Because `start_option_piece` is referenced ONLY here, and every later `|`-alternative
(`("|" top_alternative)*`) and every nested pattern (the shared `alternative`/`concatenation`) has no
start-option branch, a start option is valid ONLY as a contiguous prefix of the whole pattern:

| Input | Verdict | Why |
|---|---|---|
| `(*CRLF)abc` | ACCEPT | leading start-option run, then body |
| `(*CRLF)` | ACCEPT | start-option-only pattern (empty body — branch 1's `piece*` is zero) |
| `(*CRLF)a\|b` | ACCEPT | start option in the first (entry) alternative |
| (the empty pattern) | ACCEPT | the second alternative of `entry_alternative` reads the empty text |
| `a(*CR)b` | REJECT (err 160) | a body piece precedes the start option — no derivation |
| `(a)(*CRLF)` | REJECT | after a group |
| `((*CRLF)a)` | REJECT | nested inside a group (uses shared `concatenation`) |
| `(*CRLF)a\|(*LF)b` | REJECT | start option in a *later* alternative (`top_alternative` has no start-option branch) |

The rule is enforced **purely structurally** — no semantic fact or predicate, so it costs nothing on
the parse hot path, and the stimuli generator cannot emit a mis-positioned start option either (the
generator↔parser duality is closed by construction). This replaced the out-of-band validator
position check (`find_invalid_verb_construct` + `is_start_option_position`, now DELETED — see the
[compile-contract validator](compile-contract-validator.md)).

### Shape

Byte-identical to the shared `concatenation`. Branch 1's annotation `[$1*, $2**]` shallow-spreads the
leading start-option run (`$1`, each element a flat `{type:"piece",…}` object) then deep-flatten-spreads
the body `piece*` (`$2`, unwrapping any `piece_quoted_run_quantified` Sequence) — the same flat array of
piece objects a start-option pattern produced before `.4.8`. A first alternative without a start option is
read by `top_concatenation`, whose array is the shared `concatenation`'s.

## Putting it together — the navigation pattern

A consumer that wants to iterate the pieces of a non-alternated concatenation does:

```rust
fn pieces_of(regex_json: &Value) -> Vec<&Value> {
    let pattern = regex_json.get("pattern")?.as_array()?;
    // pattern[0] is the first (and only, when no |) alternative
    let alt = pattern.get(0)?.as_array()?;
    // alt[0] is the concatenation array (when present)
    alt.get(0)?.as_array().cloned().unwrap_or_default()
}
```

For alternation-bearing regexes, walk both `pattern[0]` and `pattern[1][N][1]` for each top-level branch.

## Why the `pattern` field's nesting is what it is

Each layer of nesting corresponds to a grammar rule:

```
regex
└── pattern (-> $1, transparent)
    └── alternation (un-annotated, 2-element Sequence)
        ├── alternative (un-annotated, Quantified-?)
        │   └── concatenation (-> [$1**], flat list)
        │       └── piece+ (the actual piece objects)
        └── ("|" alternative)*  (the rest)
```

The alternation/alternative layers visibly nest because they're un-annotated — and
this is now **by design**: the atom-subtree typed-shape campaign is complete, and the
outer `pattern` carrier deliberately keeps its raw 2-deep
`[<concat-array>, <rest-array>]` form (it is the one structural shape every consumer
already walks, and re-shaping it would be a breaking schema migration for zero new
information). Any future flattening (e.g. a
`{"type":"alternation","alternatives":[...]}` object) would be a contract-versioned
migration, not a silent change — see [Schema Versioning](schema-versioning.md).
