# piece and the Quoted-Run Family

The `piece` rule is the workhorse of regex — every quantified or unquantified atom in a pattern is a piece. This chapter covers `piece` itself plus its siblings introduced for the PGEN-RGX-0074 fix.

## `piece`

```ebnf
piece = piece_quoted_run_quantified -> $1
      | ignored_run -> []
      | anchor !quantifier -> {type: "piece", atom: $1, quantifier: []}
      | zero_width !quantifier -> {type: "piece", atom: $1, quantifier: []}
      | unterminated_quoted_literal -> {type: "piece", atom: $1, quantifier: []}
      | directive_verb_nonquant !quantifier -> {type: "piece", atom: $1, quantifier: []}
      | strict_setting_or_callout !piece_tail -> {type: "piece", atom: $1, quantifier: []}
      | lookahead_atom piece_tail_free? -> {type: "piece", atom: $1, quantifier: $2}
      | atom piece_tail? -> {type: "piece", atom: $1, quantifier: $2}

piece_tail = quantifier -> $1
           | transparent+ quantifier -> $2
```

**Release `1.1.117` added three branches** (ledgers `REGEX-0140`, `REGEX-0144` and `REGEX-0142`). The numbered list below describes the six older ones, which read as before.

- `ignored_run -> []`: a run of text that PCRE2 ignores is matched here and returns NO piece. Such text is a comment `(?#…)` and, under the option `x`, a blank or a `#` comment ([modifiers](rules-modifiers.md)).
- `strict_setting_or_callout !piece_tail` (the default profile alone): an option setting `(?i)` or a callout `(?C1)` is a piece that takes no quantifier; PCRE2 refuses one with its error 109. Under `relaxed` both are atoms as before (`relaxed_inline_modifiers`, `relaxed_callout`) and may carry one.
- `lookahead_atom piece_tail_free?`: a lookahead in each of its spellings, the anchor `[[:<:]]` (since `1.1.121`), or a scan-substring group, with a quantifier that the lookbehind check never judges (`quantifier_free`; see [quantifier](rules-quantifier.md)).

`piece_tail`'s second arm reads `transparent+` where it read `zero_width+`: a quantifier reaches its item through a stray `\E` and an empty `\Q\E` as before, and now also through a comment and, under `x`, through a blank or a `#` comment. `a(?#c)+` is `a+`, and `(?x)a +` is `a+`. The piece of a nested pattern is `inner_piece`: the same branches without the unterminated quote.

The six older branches (the anchor branch landed in release `1.1.82`, `REGEX-PCRE2-FIDELITY.3.13`; the two zero-width surfaces in release `1.1.86`, `REGEX-PCRE2-FIDELITY.3.19`; the non-quantifiable-directive branch in release `1.1.87`, `REGEX-PCRE2-FIDELITY.3.20`; the unterminated-quote branch in release `1.1.89`, `REGEX-PCRE2-FIDELITY.3.23`; the former sibling branches `atom quantifier?` and `atom zero_width+ quantifier` were LEFT-FACTORED into the single `atom piece_tail?` branch by the `RGX-0078.5.j.4` K1c speed slice — same language, same AST, byte-identically proven over the full PCRE2 corpus; the two old branches shared the full `atom` first-prefix, so the absorption branch re-ran after every plain win and was the corpus-max quadratic). Because `|` is a **longest-match tournament** (ties → the earlier branch), branch ORDER matters only for ties:

1. **Quoted-run branch**: `piece_quoted_run_quantified -> $1`. Tried FIRST. Matches `\Q...\E quantifier` — multi-char quoted runs followed by a quantifier — and emits a Sequence of pieces (one per char, with the trailing piece carrying the quantifier).
2. **Anchor branch**: `anchor !quantifier -> {type: "piece", atom: $1, quantifier: []}`. Anchors (`^ $ \A \Z \z \b \B \G \K`) are **non-quantifiable** in PCRE2 (err 109) — and, crucially, OPAQUE: a quantifier after an anchor errors *even when a repeatable atom precedes* (`a^*` REJECTS). So an anchor forms a piece with NO quantifier slot; the `!quantifier` lookahead makes `^*`/`$*`/`\b*`/`\A{2}`-style patterns REJECT while non-quantifier braces (`${`, `\A{a}`, `\A{}`) still parse as anchor + literal-brace pieces. `anchor` is no longer an `atom` alternative. See ledger `REGEX-0088`.
3. **Zero-width STANDALONE branch** (`.3.19`/`.3.23`): `zero_width !quantifier -> {type: "piece", atom: $1, quantifier: []}`. A stray `\E` **or an empty `\Q\E`** (`zero_width` — see below) is PCRE2 zero-width but, *unlike* an anchor, TRANSPARENT. On its own it forms a non-quantifiable piece; a bare `\E*` / `\Q\E*` REJECTS (err 109) because the standalone branch's `!quantifier` fails and no other branch matches. Byte-identical to the pre-`1.1.86`/pre-`1.1.89` shapes.
4. **Unterminated-quote branch** (`.3.23`): `unterminated_quoted_literal -> {type: "piece", atom: $1, quantifier: []}`. A `\Q…` with no closing `\E` quotes to END-OF-PATTERN as literal (see [`unterminated_quoted_literal`](rules-atom.md#unterminated_quoted_literal)), so `\Q)` / `\Q(` / `\Q^` / `\Q(?:` are ONE literal run, not live regex. It is a NON-atom greedy-to-end piece — deliberately, so the ABSORPTION branch can never pick a bare `\Q` as its atom (which would let the lookahead-blind generator emit `\Q\E<quantifier>` — a duality break). See ledger `REGEX-0099`.
5. **Non-quantifiable-directive branch** (`.3.20`): `directive_verb_nonquant !quantifier -> {type: "piece", atom: $1, quantifier: []}`. In PCRE2 only `(*ACCEPT)` may take a quantifier; every other `(*...)` directive (the 6 non-ACCEPT verbs, MARK, and the `(*:x)` shorthand) quantified is err 109. Those directives are matched by `directive_verb_nonquant` (see the [directives chapter](rules-misc.md#directive_verb)) and form a non-quantifiable piece. Because `directive_verb` — the quantifiable directive rule kept in `atom` — now matches only `(*ACCEPT...)` and the relaxed unknown-name catch-all, a quantified non-ACCEPT directive fails this `!quantifier` lookahead AND finds no matching atom, so the whole parse REJECTS (`(*PRUNE)+`, `(*:x)+` all err 109). See ledger `REGEX-0096`. **`.4.8`:** the bare **start options** (`(*UTF)`/`(*CRLF)`/`(*LIMIT_HEAP=…)`-class) are NO LONGER in this branch — they were peeled into a dedicated `start_option_piece` (`= start_option_verb !quantifier -> {type:"piece", atom:$1, quantifier:[]}`; same non-quantifiable piece shape, so `(*UTF)+`/`(*LIMIT_HEAP=5)+` still err 109) referenced ONLY from [`entry_concatenation`](rules-top-level.md#the-entry-chain--entry_alternation--entry_alternative--entry_concatenation), which is what enforces the start-option position rule structurally.
6. **Standard atom branch** (factored, K1c): `atom piece_tail? -> {type: "piece", atom: $1, quantifier: $2}`. A single atom with an optional tail — the common case, now also carrying the zero-width ABSORPTION case through `piece_tail`:
   - `piece_tail = quantifier -> $1` — the plain quantifier (`a*`). With the tail absent, `quantifier` is `[]` — the AST is byte-identical to the pre-factoring `atom quantifier?` branch (the inline `?` keeps the present-optional unwrap convention).
   - `piece_tail = zero_width+ quantifier -> $2` — the **ABSORPTION arm** (`.3.19`/`.3.23`): a quantifier reaches THROUGH ≥1 transparent `zero_width` (a stray `\E` or an empty `\Q\E`) to bind the preceding atom (`a\E*` = `a*`, `a\Q\E*` = `a*`), with the zero-widths **elided** (PCRE2's delete model). The `+` confines this arm to exactly the `<atom> <zero_width>+ <quantifier>` case, so a plain `x*` is untouched. Since `1.1.89` (`.3.23`), `\Q\E*` has NO leading atom (empty `\Q\E` is itself a `zero_width`, and `\Q` is no longer an escape atom), so it REJECTS via branch 3.
   - The two arms are byte-DISJOINT (`* + ? {` vs `\`), and `(*ACCEPT)+` accepts here (the ACCEPT directive is a quantifiable `atom`).

   **Why factored** (`RGX-0078.5.j.4` K1c): as sibling `piece` branches, both alternatives began with `atom`, so the FIRST-byte dispatch could never prune the absorption branch — after every plain-atom win the absorption attempt re-ran the fact-emitting atom (memo replay) plus the full tournament rollback/re-apply cycle, which made deeply nested groups quadratic (the PCRE2-corpus maximum cell). Factoring parses `atom` once and runs the tournament over the store-pure tails only; the language and every AST byte are unchanged (proven cross-build over the full 2,189-cell corpus).

For `\Qa\E{3}`, a run of one character, the quoted-run branch matches too, with no inner piece: one piece, whose atom is the character `a`.

### `zero_width` — the transparent stray `\E` and empty `\Q\E`

```ebnf
zero_width = stray_end_quote_escape | empty_quoted_literal
stray_end_quote_escape = "\\E" -> {type: "escape", kind: "shorthand", char: "E"}
empty_quoted_literal = "\\Q" "\\E" -> {type: "atom", kind: "quoted_literal", body: []}
```

Two PCRE2 zero-width, transparent constructs:

- **stray `\E`** — an end-of-quote with no matching `\Q` — is dropped from `simple_escape_letter_strict` (a POSITIVE exclusion, generation-faithful) and re-homed here, so a bare quantifier can no longer bind directly to it. Bare `\E`, `a\E`, `\Ea` are byte-identical to pre-`1.1.86`.
- **empty `\Q\E`** (release `1.1.89`, `REGEX-PCRE2-FIDELITY.3.23`) — an empty quoted literal is PCRE2 zero-width, exactly like a stray `\E`. It joined `zero_width` so `\Q\E*` REJECTS (err 109) and `a\Q\E*` = `a*` (absorption). This is sound only because `Q` left `simple_escape` this release (otherwise the tournament would re-accept `\Q\E*` as `\Q`-escape + `\E` + `*`). Its emit preserves the exact `{type:"atom", kind:"quoted_literal", body:[]}` byte-shape a bare `\Q\E` had as a quantifiable atom, so a standalone `\Q\E` is unchanged.

See the escape chapter and the [transparent-binding examples](examples-anchors.md#stray-e-transparent-quantifier-binding-release-1186-regex-pcre2-fidelity319).

### Shape — the standard atom branch (the common case)

```json
{
  "type": "piece",
  "atom": <atom-content>,
  "quantifier": <quantifier-content>
}
```

- `atom`: the atom rule's output. For currently-unannotated atom alternatives (most of them), this is the raw envelope shape (Terminal / Sequence / etc.). See [Atom Subtree](rules-atom.md).
- `quantifier`: the quantifier object, `{"type":"quantifier","min":…,"max":…,"greediness":…}`. See [Quantifier Subtree](rules-quantifier.md). When no quantifier was present, this is `[]`.

### Shape — branch 0 (quoted-run-with-quantifier)

```json
[
  { "type": "piece", "atom": <prefix-char>,  "quantifier": [] },
  { "type": "piece", "atom": <prefix-char>,  "quantifier": [] },
  ...
  { "type": "piece", "atom": <last-char>,    "quantifier": <the-quantifier> }
]
```

Returned as a Sequence (array) of N piece objects. Lifted by `concatenation`'s `[$1**]` flatten-spread into a flat list under concatenation, so consumers walking concatenation see one piece per char with the trailing char carrying the quantifier — exactly as PCRE2 semantics dictate.

### Examples

#### Plain literal `a` (branch 1, no quantifier)

```json
{ "atom": "a", "quantifier": [], "type": "piece" }
```

#### Quantified `a*` (branch 1, with quantifier)

```json
{
  "atom": "a",
  "quantifier": { "type": "quantifier", "min": 0, "max": null, "greediness": [] },
  "type": "piece"
}
```

`max` is `null` where there is no upper bound; `greediness` is `[]` where no `?` or `+` follows. See [Quantifier Subtree](rules-quantifier.md).

#### Lazy `a*?` (branch 1, with lazy quantifier)

```json
{
  "atom": "a",
  "quantifier": { "type": "quantifier", "min": 0, "max": null, "greediness": "lazy" },
  "type": "piece"
}
```

#### `\Qab*\E{2,}` (branch 0, multi-char quoted run with quantifier)

The `piece_quoted_run_quantified` output produces 3 pieces (the quoted-run's chars, with the last carrying the quantifier). After concatenation's flatten-spread, those pieces appear inline:

```json
"pattern": [
  [[
    { "atom": "a", "quantifier": [],                          "type": "piece" },
    { "atom": "b", "quantifier": [],                          "type": "piece" },
    { "atom": "*", "quantifier": {"type":"quantifier","min":2,"max":null,"greediness":[]}, "type": "piece" }
  ]],
  []
]
```

This is the **PGEN-RGX-0074** fix. Pre-fix, this input emitted ONE piece with the whole `\Qab*\E` block as a single atom; post-fix, it correctly emits 3 pieces with the quantifier bound only to the last char.

## `piece_quoted_run_quantified`

```ebnf
piece_quoted_run_quantified
   = "\\Q" quoted_run_inner_piece* quoted_run_last_char "\\E" transparent* quantifier
-> [$2**, {type: "piece", atom: $3, quantifier: $6}]
```

Matches `\Q` + (zero or more prefix chars) + (one trailing char) + `\E` + a required quantifier. The annotation flat-emits an array of pieces:

- `$2**` — the prefix chars wrapped as pieces by `quoted_run_inner_piece`'s annotation, flatten-spread.
- `{type: "piece", atom: $3, quantifier: $5}` — the trailing char paired with the quantifier.

### Shape

```json
[
  { "type": "piece", "atom": <prefix-char-1>, "quantifier": [] },
  { "type": "piece", "atom": <prefix-char-2>, "quantifier": [] },
  ...
  { "type": "piece", "atom": <last-char>,     "quantifier": <the-quantifier> }
]
```

Returned as `Json(Array(...))`.

### When this rule fires

This rule fires where `\Q`, one character or more, `\E` and a quantifier follow each other; a comment, a stray `\E` or an empty quote may stand before the quantifier. Specifically:

- `\Qab*\E{2,}` — fires (3 pieces emitted: a, b, *{2,}).
- `\Qabc\E?` — fires (3 pieces: a, b, c?).
- `\Qa\E{3}` — fires (1 piece: a{3}); there is no inner piece, and `a` is the last character.
- `\Q\E{2}` — does NOT fire, and no other branch takes it: an empty quote is nothing a quantifier can repeat, so the pattern is refused (PCRE2's error 109).
- `\Qab\E` (no trailing quantifier) — does NOT fire; the rule REQUIRES a trailing quantifier. Falls through to branch 1.

A run without a quantifier is a single piece with the whole `\Q...\E` as its atom, a `quoted_literal`.

### A full stop in such a run (release `1.1.121`, ledger `REGEX-0183`)

Each character of the run becomes the atom of a piece, a bare string. One bare string has a meaning of its own: `"."` is the atom of
the metacharacter that reads any character. So a full stop in the run is returned as `\.` is, through the rule
`quoted_run_full_stop`. Every release before returned the bare `"."`, and `\Q.\E+` had the tree of `.+`; PCRE2 compiles a literal full stop.

| Pattern | The atoms, in order | Until `1.1.120` |
|---|---|---|
| `\Qa.b\E+` | `"a"`, `{"type":"escape","kind":"shorthand","char":"."}`, `"b"` with the quantifier | `"a"`, `"."`, `"b"` |
| `\Q.\E+` | `{"type":"escape","kind":"shorthand","char":"."}` with the quantifier | `"."` with the quantifier |
| `a\.b+` | the same three as `\Qa.b\E+` | the same as today |
| `\Qa.b\E`, no quantifier | one `quoted_literal` with the body `["a",".","b"]` | the same as today |

## `quoted_run_inner_piece`

```ebnf
quoted_run_inner_piece = quoted_run_full_stop !"\\E"
-> {type: "piece", atom: $1, quantifier: []}
   | quoted_literal_char !"\\E"
-> {type: "piece", atom: $1, quantifier: []}
   | quoted_run_lone_backslash
-> {type: "piece", atom: $1, quantifier: []}
quoted_run_lone_backslash = "\\" &quoted_run_last_ahead -> $1
quoted_run_full_stop = "." -> {type: "escape", kind: "shorthand", char: "."}
```

Since the maintenance update of 2026-12-14 the last alternative reads its backslash through a rule of its own,
`quoted_run_lone_backslash`. The rule returns the backslash, so the piece is the one the inline `"\\"` gave: no
text is read differently and no tree changes. The rule exists for PGEN's sample generator, the tool that writes
test patterns from the grammar. The generator writes nothing for a lookahead, so after this backslash the
character it drew next could be the letter `E`, and the quote then ended early (`\Q\E\E*` where a longer quote was
meant). A named rule can carry a generation-side gate, which an inline alternative cannot, so the generator no
longer writes this backslash. The parser reads it as before, and the rule is certified by a *declared witness*: a
text written beside the rule in the grammar (`@witness: "\\Qa\\b\\E+"`, the pattern `\Qa\b\E+`) that the certificate parses and checks
for the rule, in place of a generated sample.

The per-char wrapper used inside `piece_quoted_run_quantified`. Each call matches a single `quoted_literal_char` and emits a piece object. The negative lookahead `!"\\E"` prevents the `*` quantifier in the parent rule from greedily consuming the LAST char of the run — that char must be left for the parent's explicit `quoted_literal_char` slot.

### Shape

```json
{ "type": "piece", "atom": <char>, "quantifier": [] }
```

### Why empty quantifier

Prefix chars in a quoted run never carry a quantifier by definition (per PCRE2 — the quantifier always binds to the last char). The literal `[]` (empty array) matches the byte-shape that an unmatched `quantifier?` Quantified produces in any other piece, so consumers see uniform piece shape across all sources.

## How the pieces flow upward

```text
quoted_run_inner_piece*  →  Quantified(prefix-piece-objects)
                                  ↓
piece_quoted_run_quantified  →  Sequence([prefix-pieces..., {last-piece-with-quantifier}])
                                  ↓
piece (branch 0, -> $1)  →  Sequence([prefix-pieces..., {last-piece-with-quantifier}])
                                  ↓
concatenation = piece+ -> [$1**]  →  Sequence([all-pieces-flat])
                                  ↓
parent context (alternative, alternation, regex)  →  pieces visible at pattern[0][0]
```

The `**` flatten-spread on `concatenation` is what unwraps the Sequence-shape carried by branch-0 pieces and merges them with branch-1 pieces (which carry Json content). Without `**`, consumers would see nested arrays for quoted-run-quantified inputs.

## What `atom` looks like inside a piece

The `atom` field's shape depends on which `atom` alternative matched — the `atom` Or
itself is un-annotated, so the matched alternative's OWN (typed) shape appears
directly. In practice that is a **bare string** for literal text or a **typed object**
for everything else:

- For a `literal`: a string like `"a"`; for a `dot`: `"."`.
- For a `quoted_literal` (e.g. `\Qx\E`): `{"type":"atom","kind":"quoted_literal","body":["x"]}`.
- For an `escape`: `{"type":"escape","kind":...,...}` — see [Escape Subtree](rules-escape.md).
- For a `char_class`: `{"type":"atom","kind":"char_class",...}` — see [Character Class Subtree](rules-char-class.md).
- For a `group`: `{"type":"atom","kind":"capturing_group"|...,"body":<pattern>}` — see [Group Family](rules-groups.md).

The [Atom Subtree](rules-atom.md) chapter's identification table lists every shape.
