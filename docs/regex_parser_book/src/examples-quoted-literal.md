# Examples: \\Q...\\E Quoted Literals

The `\Q...\E` family is the focus of two correctness fixes — **PGEN-RGX-0074** (quantifier-attaches-to-last-char) and **PGEN-RGX-0077** (flat-pieces-no-extra-wrap). This chapter documents every member of the family with concrete probe outputs from the post-fix parser.

## Background: PCRE2 semantics

Per `pcre2pattern(3)` §"Backslash":

> A quantifier following \Q...\E applies only to the **last character** of the literal sequence, not to the whole sequence.

Pre-PGEN-RGX-0074, PGEN incorrectly bound the quantifier to the entire `\Q...\E` block. The fix produces 3 pieces (one per quoted char, with the trailing piece carrying the quantifier).

Pre-PGEN-RGX-0077 (released 1.1.40), a separate codegen bug in the `[$1**]` flatten-spread of `concatenation = piece+ -> [$1**]` failed to peel `Alternative` wrapping, so the multi-piece result from `piece_quoted_run_quantified` arrived as `Alternative(Sequence([3 pieces]))`, fell into the "push as-is" arm, and ended up wrapped in the outer array as a single element. The shapes shown in this chapter assume the post-fix parser; pre-1.1.40 the same inputs produced an extra wrap layer at `pattern[0][0]`.

## Family table

| Source | Semantically equivalent | AST output |
|---|---|---|
| `\Qab*\E{2,}` | `a` `b` `\*{2,}` | 3 pieces |
| `\Qab*\E{2}` | `a` `b` `\*{2}` | 3 pieces |
| `\Qab*\E?` | `a` `b` `\*?` | 3 pieces |
| `\Qab*\E+` | `a` `b` `\*+` | 3 pieces |
| `\Qab*\E*` | `a` `b` `\**` | 3 pieces |
| `\Qab*\E*?` | `a` `b` `\**?` | 3 pieces |
| `\Qab*\E{1,3}` | `a` `b` `\*{1,3}` | 3 pieces |
| `\Qab*\E{2,}?` | `a` `b` `\*{2,}?` | 3 pieces |
| `\Qabc\E{2}` | `a` `b` `c{2}` | 3 pieces |
| `\Qab\E{3}` | `a` `b{3}` | 2 pieces |
| `\Qa\E{3}` | `a{3}` | 1 piece (degenerate) |
| `\Q\E{2}` | — | **REJECT** (err 109 since `1.1.89` — empty quote is unrepeatable) |
| `\Q)` | `)` literal | 1 piece (unterminated, quote-to-end; ACCEPT since `1.1.89`) |

> **A quantifier that follows the run through a stray `\E` is given to the whole run (ledger
> `REGEX-0145`, open since 2026-12-08).** The table above holds for a quantifier written directly
> after the closing `\E`. With a stray `\E` or an empty `\Q\E` in between, as in `\Qab\E\E+` and
> `\Qab\E\Q\E+`, the parser returns ONE piece, the quoted literal `ab`, carrying the quantifier.
> PCRE2 skips that text and reads `ab+`: in `abab` it matches `ab`. Both accept the pattern; the
> tree is wrong. Until the release that repairs it: write the quantifier directly after the closing
> `\E`. The repair returns the pieces of the table, one per character with the quantifier on the
> last; the contract will carry the tree before and after.

> **A backslash before another backslash, or last, cuts the quote short (ledger `REGEX-0155`, open
> since 2026-12-08).** PCRE2 treats a backslash inside a quote like any other character. This parser
> reads it together with the character after it, as one element of the quote's body, and that works
> for `\Q\$\E` and `\Qa\b\E`. It does not work when the backslash stands before another backslash,
> before the closing `\E`, or at the end of the pattern:
>
> | Pattern | Returned here | PCRE2 reads |
> |---|---|---|
> | `\Q\\E` | an empty quote, an escaped backslash, the letter `E` | the one character `\` |
> | `\Qa\\b\E` | the quote `a`, an escaped backslash, `b`, a stray `\E` | `a`, two backslashes, `b` |
> | `\Q\\E+` | the quantifier on the letter `E` | the quantifier on the backslash |
> | `\Qa\b\E+`, `\Q\$\E+` | the quantifier on one atom of two characters, the backslash and the character after it | the quantifier on the last character alone |
> | `[\Q\\E]`, `[\Qa\\b\E]` | REFUSED | a class that holds those characters |
> | `[\Q\b\E-c]` | one range, from the two characters `\b` to `c` | a backslash, and the range from `b` to `c` |
>
> The first four and the last are accepted with a tree that is not PCRE2's reading; every kept
> release does the same under both profiles. The fourth row was found later on 2026-12-08: without a
> quantifier `\Qa\b\E` holds the right characters, and with one the last TWO characters are
> repeated here where PCRE2 repeats the last one. Until the release that repairs it: write that backslash
> outside the quote, `\Qa\E\\` for `\Qa\\E`. The repair makes such a backslash a character of the
> quote's body; the contract will carry each tree before and after.

## `\Qab*\E{2,}` — the canonical 3-piece case

```json
{
  "content": {
    "Json": {
      "pattern": [
        [[
          { "atom": "a", "quantifier": [], "type": "piece" },
          { "atom": "b", "quantifier": [], "type": "piece" },
          {
            "atom": "*",
            "quantifier": {"type": "quantifier", "min": 2, "max": null, "greediness": []},
            "type": "piece"
          }
        ]],
        []
      ],
      "type": "regex"
    }
  },
  "rule_name": "regex",
  "span": { "start": 0, "end": 11 }
}
```

Three pieces: `a`, `b`, `*` with `{2,}`. The `*` here is a literal asterisk (the original `*` inside `\Q...\E`, not the quantifier).

## `\Qab\E{3}` — 2-piece case

```json
"pattern": [
  [[
    { "atom": "a", "quantifier": [], "type": "piece" },
    {
      "atom": "b",
      "quantifier": {"type": "quantifier", "min": 3, "max": 3, "greediness": []},
      "type": "piece"
    }
  ]],
  []
]
```

Two pieces: `a` (no quantifier — `quantifier: []`) and `b` (with typed `{3}` quantifier).

## `\Qa\E{3}` — degenerate single-char (1 piece, the quantifier on the character)

```json
"pattern": [
  [[
    {
      "atom": "a",
      "quantifier": {"type": "quantifier", "min": 3, "max": 3, "greediness": []},
      "type": "piece"
    }
  ]],
  []
]
```

ONE piece, and its atom is the plain character `a`, not a `quoted_literal`. `piece_quoted_run_quantified` fires even for a single-character run: zero inner pieces, and the one character is the trailing `quoted_literal_char` (see below). So the quantifier applies to the character. "Quantify the only char in `\Qa\E`" means the same as "quantify the whole 1-char block", and the tree states it the first way. Replayed on the release probe on 2026-11-04 (`PARSER-BOOK-LOCKSTEP.4`): this page earlier showed a `{type:"atom", kind:"quoted_literal", body:["a"]}` atom here, a shape the parser does not emit for this input.

## `\Q\E{2}` — empty quoted run with quantifier → REJECT (since `1.1.89`, `REGEX-PCRE2-FIDELITY.3.23`)

`\Q\E{2}` (and `\Q\E*`, `\Q\E+`, `\Q\E?`, `\Q\E{2,}`, `\Q\E{,2}`) **REJECT** — `pcre2test` 10.47 errs 109 "quantifier does not follow a repeatable item" (an empty quoted literal is zero-width, exactly like a stray `\E`, and zero-width is unrepeatable).

⚠️ Corrected in release `1.1.89`. Before `1.1.89`, PGEN wrongly ACCEPTED `\Q\E{2}` (parsing empty `\Q\E` as one quantifiable `quoted_literal` atom and emitting `{"atom":{"kind":"quoted_literal","body":[]}, "quantifier":{min:2,max:2}}`) — an accepts-invalid divergence. This prose earlier claimed PCRE2 "matches the empty string twice"; that was wrong — `pcre2test` rejects it. Empty `\Q\E` is now the non-quantifiable `empty_quoted_literal` `zero_width` (see [piece](rules-piece.md#zero_width--the-transparent-stray-e-and-empty-qe)), so the standalone-branch `!quantifier` lookahead fails and no other branch matches ⇒ REJECT. A bare `\Q\E` (no quantifier) still accepts, byte-unchanged. A quantifier absorbs THROUGH an empty `\Q\E` onto a preceding atom: `a\Q\E*` = `a*`.

## `\Q)` — unterminated `\Q…` quotes to end-of-pattern (ACCEPT since `1.1.89`)

```json
"pattern": [
  [[
    {
      "atom": {"type": "atom", "kind": "quoted_literal", "body": [")"]},
      "quantifier": [],
      "type": "piece"
    }
  ]],
  []
]
```

ONE piece. A `\Q…` with NO closing `\E` quotes everything to end-of-pattern as literal, so `\Q)` is the single literal `)` — not an unbalanced group. Likewise `\Q(`, `\Q[`, `\Q^`, `\Q|`, `\Q(?:`, `\Q**` all ACCEPT as one literal run. Before `1.1.89`, PGEN mis-parsed the leading `\Q` as a shorthand escape and read the tail as live regex, wrongly REJECTING these — a rejects-valid divergence closed by the new [`unterminated_quoted_literal`](rules-atom.md#unterminated_quoted_literal) piece.

## `\Qab\E` — 2-char quoted run, NO trailing quantifier

```json
"pattern": [
  [[
    {
      "atom": {"type": "atom", "kind": "quoted_literal", "body": ["a", "b"]},
      "quantifier": [],
      "type": "piece"
    }
  ]],
  []
]
```

ONE piece. The `piece_quoted_run_quantified` branch requires a trailing quantifier — without one, the parser falls through to `piece`'s branch 1 with the whole `\Qab\E` as a single `quoted_literal` atom. Post-slice-18 the atom is the typed `{type:"atom", kind:"quoted_literal", body:["a","b"]}` object. Semantically correct: "literal a, literal b" with no quantifier.

## How `piece_quoted_run_quantified` decides

The branch:

```ebnf
piece_quoted_run_quantified
   = "\\Q" quoted_run_inner_piece* quoted_literal_char "\\E" quantifier
   -> [$2**, {type: "piece", atom: $3, quantifier: $5}]
```

Fires only when:
1. `\Q` is matched.
2. Zero or more `quoted_run_inner_piece`s (zero for a single-character run).
3. Exactly one `quoted_literal_char` (the trailing char, distinct from the inner-piece chars).
4. `\E` is matched.
5. A `quantifier` is matched.

If any of these fail, the rule fails and the parser tries `piece`'s next branch.

For `\Qa\E{3}`: step 2 matches zero inner pieces (the negative lookahead `!"\\E"` stops `a` from being an inner piece, because `\E` follows it); step 3 matches `a` as the trailing character; steps 4–5 match. The rule FIRES, and its annotation `[$2**, {type: "piece", atom: $3, quantifier: $5}]` yields `[{type: "piece", atom: "a", quantifier: {3}}]`, which the concatenation spreads into ONE piece: the family table's "1 piece".

## Why this matters for downstream consumers

The PGEN-RGX-0074 fix means downstream consumers like RGX get the **correct** PCRE2-equivalent piece structure for free — they don't need to know about `\Q...\E` semantics or implement special "split last char" logic. They just walk the flat piece array under concatenation, where each piece is a normal independent literal-or-quantified-literal.

Pre-fix, RGX would have had to either:
- Build special-case `\Q...\E` handling that mirrored PCRE2's "split last char" rule, OR
- Match the buggy whole-block-quantified shape and produce wrong runtime matching.

Post-fix, neither is necessary. RGX's lowering for `\Qab*\E{2,}` is exactly the same as for `ab\*{2,}` — three pieces, last one quantified.
