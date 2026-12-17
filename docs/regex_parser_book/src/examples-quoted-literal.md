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
| `\Qa.b\E+` | `a` `\.` `b+` | 3 pieces; the second atom is the escape node of `\.` since `1.1.121` (ledger `REGEX-0183`), and was the bare `"."` of `.` before |
| `\Q.\E+` | `\.+` | 1 piece, likewise |
| `\Q\E{2}` | — | **REJECT** (err 109 since `1.1.89` — empty quote is unrepeatable) |
| `\Q)` | `)` literal | 1 piece (unterminated, quote-to-end; ACCEPT since `1.1.89`) |

> **A quantifier that follows the run through a stray `\E` (ledger `REGEX-0145`, released in
> `1.1.117`).** PCRE2 skips a stray `\E` and an empty `\Q\E` wherever they stand, so it reads
> `\Qab\E\E+` and `\Qab\E\Q\E+` as `ab+`. Since release `1.1.117` the parser returns the pieces of
> the table for them, `a` and `b` with the quantifier on `b`: the tree of `\Qab\E+`. Releases up to
> `1.1.116` returned ONE piece, the quoted literal `ab`, carrying the quantifier.

> **An `\E` ends the quote wherever it stands (ledger `REGEX-0167`, released in `1.1.120`).** It is never a character
> of the quote, so `\Q\E\E+` is an empty quote, a stray `\E` and a quantifier with nothing to repeat: refused, as
> PCRE2 refuses it (error 109). `a\Q\E\E+` and `\Qa\E\E+` are `a+`. Releases `1.1.117` to `1.1.119` read the first as a
> backslash and a repeated `E`.

> **A backslash in a quote is a character of the quote (ledger `REGEX-0155`, released in
> `1.1.117`).** PCRE2 treats a backslash inside a quote like any other character: the quote ends at
> `\E` and nowhere else. Releases up to `1.1.116` read a backslash together with the character
> after it, which went wrong where that character was another backslash or the `E` of the closing
> `\E`. Since release `1.1.117`:
>
> | Pattern | Releases up to `1.1.116` | Since `1.1.117`, as PCRE2 reads it |
> |---|---|---|
> | `\Q\\E` | an empty quote, an escaped backslash, the letter `E` | one quote whose body is the one character `\` |
> | `\Qa\\b\E` | the quote `a`, an escaped backslash, `b`, a stray `\E` | one quote: `a`, a backslash, and the element of two characters that a backslash and `b` have always been |
> | `\Qa\b\E+` | the quantifier on one atom of two characters, the backslash and `b` | pieces `a`, a backslash, and `b` carrying the quantifier |
> | `[\Q\\E]`, `[\Qa\\b\E]` | REFUSED | a class that holds those characters |
> | `[\Q\b\E-c]` | one range, from the two characters `\b` to `c` | the quote of a backslash, then the range from `b` to `c` |
>
> What stays: outside a class and without a quantifier, a backslash before an ordinary character is
> one element of two characters in the quote's body (`\Qa\b\E` holds `"a"` and `["\\","b"]`), as in
> every release. The characters are right; a walker joins them. The contract's section on release
> `1.1.117` carries each tree before and after.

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
   = "\\Q" quoted_run_inner_piece* quoted_run_last_char "\\E" transparent* quantifier
   -> [$2**, {type: "piece", atom: $3, quantifier: $6}]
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
