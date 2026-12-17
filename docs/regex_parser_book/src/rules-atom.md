# Atom Subtree

`atom` is the most-frequently-walked rule in the regex parser — every regex element that doesn't have a quantifier inline (and even those that do, before the quantifier is attached) ends up here.

## `atom`

```ebnf
atom = literal
     | whitespace_literal
     | dot
     | backreference
     | quoted_literal
     | escape
     | posix_word_boundary_alias
     | char_class
     | subroutine_call
     | relaxed_inline_modifiers
     | scoped_inline_modifiers
     | branch_reset_group
     | relaxed_callout
     | conditional
     | lookaround
     | atomic_group
     | script_run_group
     | directive_verb
     | extended_class
     | code_block
     | python_named_backreference
     | group
```

22-way Or rule. The `atom` rule itself carries no annotation — the matched
alternative's shape passes through directly — but **every alternative except the
plain-text ones is itself typed**, so in practice a piece's `atom` field is always
one of exactly two things:

- a **bare string** — a literal char, the dot `"."`, or a whitespace literal; or
- a **typed object** carrying its own discriminator: `{"type": "atom", "kind": ...}`
  for the structural constructs, `{"type": "escape", "kind": ...}` for the escape
  subtree, or `{"type": "backreference", "kind": ...}` for the backreference family.

There is no extra `atom`-level wrapper: `to_json_value()` unwraps the internal
`Alternative` envelope transparently, so the atom field simply IS the matched
alternative's typed shape. Consumer dispatch is therefore: string ⇒ literal text;
object ⇒ read `type` + `kind` (the [identification table](#identification-table--what-kind-of-atom-is-this)
below lists every shape).

Since release `1.1.117` three more constructs are no `atom` alternative, each for PCRE2's reading (ledgers `REGEX-0144` and `REGEX-0142`). A comment `(?#…)` is text that PCRE2 ignores: it is no piece at all. A lookahead and a scan-substring group are pieces of their own branch, `lookahead_atom`: PCRE2 gives them no length, so a quantifier after one is never judged by the lookbehind check. An option setting `(?i)` and a callout `(?C1)` take no quantifier under the default profile (the `piece` branch `strict_setting_or_callout`); under `relaxed` they are the atoms `relaxed_inline_modifiers` and `relaxed_callout`, with the shapes they always had. See [piece](rules-piece.md).

Since release `1.1.82` (`REGEX-PCRE2-FIDELITY.3.13`), `anchor` is **not** an `atom` alternative — anchors are non-quantifiable in PCRE2, so they form their own `piece` branch (see [piece](rules-piece.md)). The anchor's typed `{type:"anchor", kind}` shape inside a piece is unchanged.

## `literal`

```ebnf
literal = literal_char | literal_open_brace
```

Two disjoint branches (release `1.1.85`): `literal_char` covers every literal character except `{`, and `literal_open_brace` covers the guarded literal `{`. **Un-annotated** — the matched branch's shape passes straight through.

### Shape

`Terminal(<one-char>)` — visible as a bare string in JSON.

### Examples

For atom `a`: the `atom` content is `"a"` (JSON string). For the `{` in `a{}`: the `atom` content is `"{"` — byte-identical to pre-`1.1.85` releases.

## `literal_char`

```ebnf
literal_char = letter | digit | '!' | '"' | literal_hash | '%' | '&' | "'" | ',' | '-' | '/' | ':' | ';' | '<' | '=' | '>' | '@' | ']' | '}' | '_' | '`' | '~' | literal_unicode_char | raw_control_char
```

A single-character regex literal: one ASCII non-special char OR any non-ASCII char (`unicode_char`). Native alternation since the self-hosting conversion (no Rust-regex body).

### Shape

`Terminal(<one-char>)`.

### What's NOT a literal_char

Chars with regex-special meaning, matched by other atom alternatives or escape rules: `\`, `(`, `)`, `[`, `*`, `+`, `?`, `.`, `^`, `$`, `|`, space. Since release `1.1.85`, `{` is also not a `literal_char` — it lives in the guarded `literal_open_brace` branch below. An unmatched `}` IS a `literal_char` (PCRE2 treats it as literal in default mode).

> **A raw control character is a literal (ledger `REGEX-0150`, released in `1.1.117`).** The 28 ASCII control
> codes that are no white space (U+0000 to U+0008, U+000E to U+001F, U+007F) are read by the rule
> `raw_control_char`. Written raw, one of them is a literal outside a class, a member in a class, the end of a
> range, a character of `\Q…\E` and the character after a backslash, under both profiles, as PCRE2 compiles each
> (its manual: "There is no restriction on the appearance of non-printing characters in a pattern"). PCRE2
> refuses one as a direct member of an extended class (`(?[…])`, its error 216) and in a group name, and so does
> this parser. Releases up to `1.1.116` refused a raw control character wherever it stood; the way around then
> was an escape, `\x01`, `\x{19}`, `\e`.
>
> **`#` and five Unicode characters under the option `x` (release `1.1.117`, ledger `REGEX-0140`).** `literal_hash`
> is the `#` where the option `x` is not in force; under `x` an unescaped `#` outside a class opens a comment
> ([modifiers](rules-modifiers.md)). `literal_unicode_char` is `unicode_char` without the five characters that
> PCRE2 ignores under `x` (U+0085, U+200E, U+200F, U+2028, U+2029) while the option is in force.

## `literal_open_brace`

```ebnf
literal_open_brace = !( "{" brace_ws? ( digit+ brace_ws? ( "," brace_ws? ( digit+ brace_ws? )? )? | "," brace_ws? digit+ brace_ws? ) "}" ) "{" -> $2
```

**Annotated (`-> $2`).** Release `1.1.85` (`REGEX-PCRE2-FIDELITY.3.18`, ledger `REGEX-0093`): PCRE2's brace tokenization model — a brace whose text is syntactically-valid quantifier shape (digits with spaces/tabs anywhere inside, in the four forms `{n}` `{n,}` `{n,m}` `{,m}`) is ALWAYS a quantifier, never a literal. The inline negative lookahead encodes exactly that syntax (digit runs value-UNBOUNDED, whitespace = `brace_ws` = space + tab), so:

- a valid-syntax brace at a **non-repeatable position** (`{2,5}` at pattern start, `x|{2,5}`, `a{2}{3}`) can neither quantify nor fall back to literal ⇒ the pattern REJECTS (PCRE2 err 109);
- a valid-syntax brace with an **out-of-range value** (`a{65536}`, `a{4294967296}`) fails the quantifier ([`quant_bound_number`](rules-quantifier.md)) and is blocked here too ⇒ REJECTS (err 105);
- a **non-quantifier-shaped** brace (`{}`, `{,}`, `{ }`, `{a}`, `a{1,2,3}b`, a `\n`/`\f`/`\r`/`\v` inside, unterminated `a{65536`) matches this branch and stays a literal `{`, exactly as PCRE2 compiles it.

The `-> $2` annotation drops the zero-width guard slot and emits the bare `"{"` terminal — byte-identical to the shape the former `literal_char` arm produced.

### Shape

`Terminal("{")`.

## `whitespace_literal`

```ebnf
whitespace_literal = whitespace !xmode_on -> $1
```

A wrapper for whitespace as an atom. Mirrors `literal`'s pattern but matches `whitespace` (regex `/[ \t\n\r\f\v]/`). Since release `1.1.117` it matches only where the option `x` is not in force (`!xmode_on`): under `x` a blank outside a class is text that PCRE2 ignores, and it is no piece ([modifiers](rules-modifiers.md)).

### Shape

`Terminal(<one-whitespace-char>)`.

## `dot`

```ebnf
dot = "."
```

The `.` regex metacharacter (matches any character except newline by default).

### Shape

`Terminal(".")`. Visible as the string `"."`.

### Example

For atom `.`: the `atom` content is `"."`.

## `anchor`

```ebnf
anchor = "^"   -> {type: "anchor", kind: "start_of_line"}
       | "$"   -> {type: "anchor", kind: "end_of_line"}
       | "\\A" -> {type: "anchor", kind: "start_of_input"}
       | "\\Z" -> {type: "anchor", kind: "end_of_input_or_before_last_newline"}
       | "\\z" -> {type: "anchor", kind: "end_of_input"}
       | "\\b" -> {type: "anchor", kind: "word_boundary"}
       | "\\B" -> {type: "anchor", kind: "non_word_boundary"}
       | "\\G" -> {type: "anchor", kind: "match_start"}
       | "\\K" -> {type: "anchor", kind: "keep_out"}
```

PCRE2 anchor metacharacters. 9-way Or, **annotated** as of slice 7 (post-1.1.35).

### Shape

```json
{"type": "anchor", "kind": <kind-name>}
```

`<kind-name>` is one of: `start_of_line`, `end_of_line`, `start_of_input`, `end_of_input_or_before_last_newline`, `end_of_input`, `word_boundary`, `non_word_boundary`, `match_start`, `keep_out`.

### Example

For atom `\b`: `{"type": "anchor", "kind": "word_boundary"}`.

See [Examples: Anchors and Boundaries](examples-anchors.md) for the full set with consumer-side dispatch recipe.

## `backreference`

```ebnf
backreference = "\\" backreference_digits                              -> {type: "backreference", kind: "numeric",                index: $2}
              | "\\k" name_ref                                          -> {type: "backreference", kind: "named",                  ref:   $2}
              | "\\k" "'" name "'"                                      -> {type: "backreference", kind: "named",                  ref:   $3}
              | "\\k" braced_name_ref                                   -> {type: "backreference", kind: "named_braced",           ref:   $2}
              | "\\g" "<" name ">"                                      -> {type: "backreference", kind: "subroutine_named",       ref:   $3}
              | "\\g" "<" signed_digits ">"                             -> {type: "backreference", kind: "subroutine_numeric",     ref:   $3}
              | "\\g" "'" name "'"                                      -> {type: "backreference", kind: "subroutine_named",       ref:   $3}
              | "\\g" "'" signed_digits "'"                             -> {type: "backreference", kind: "subroutine_numeric",     ref:   $3}
              | "\\g" "{" brace_ws? name brace_ws? "}"                  -> {type: "backreference", kind: "named_braced",           ref:   $4}
              | "\\g" "{" brace_ws? signed_digits brace_ws? "}"         -> {type: "backreference", kind: "numeric_backreference",  ref:   $4}
              | "\\g" signed_digits                                     -> {type: "backreference", kind: "numeric_backreference",  ref:   $2}
```

11-way Or, **annotated** as of slice 10 (initial 4-way) + PGEN-RGX-0081 fix (post-1.1.75 expanded to 10 branches with bracket-form discrimination) + **REGEX-PCRE2-FIDELITY.4.2** (release 1.1.93: the explicit `\k'name'` quote branch — same `kind:"named"` as the angle form; previously `\k'name'` silently decomposed to a `simple_escape` shorthand + literals, a WRONG-shape accept — and `\k` is now always a named-backref introducer via the `!"k"` guard on `simple_escape`). Also as of `.4.2` the `name` rule is bounded `{0,127}` ⇒ every capture/backref NAME is ≤ 128 code-points (PCRE2 err 148), so a ≥ 129-code-unit name hard-REJECTs at the grammar layer.

### Shape

```json
{"type": "backreference", "kind": <form>, ...form-specific-fields...}
```

### Branches

| Branch | Form | Example | Output |
|---|---|---|---|
| 0 | `\1`, `\23` | `\1` | `{"type":"backreference","kind":"numeric","index":1}` (typed integer) |
| 1 | `\k<name>`, `\k'name'` | `\k<foo>` | `{"type":"backreference","kind":"named","ref":<name string>}` |
| 2 | `\k{name}` | `\k{foo}` | `{"type":"backreference","kind":"named_braced","ref":<name string>}` |
| 3 | `\g<NAME>` | `\g<foo>` | `{"type":"backreference","kind":"subroutine_named","ref":"foo"}` (PCRE2 subroutine call, named) |
| 4 | `\g<N>` | `\g<1>` | `{"type":"backreference","kind":"subroutine_numeric","ref":{"sign":[],"value":1}}` (PCRE2 subroutine call, numeric) |
| 5 | `\g'NAME'` | `\g'foo'` | Same as branch 3 (apostrophe variant) |
| 6 | `\g'N'` | `\g'1'` | Same as branch 4 (apostrophe variant) |
| 7 | `\g{NAME}` | `\g{foo}` | `{"type":"backreference","kind":"named_braced","ref":"foo"}` (back-reference per PCRE2; same kind as `\k{NAME}`) |
| 8 | `\g{N}` | `\g{1}` | `{"type":"backreference","kind":"numeric_backreference","ref":{"sign":[],"value":1}}` (numeric back-reference) |
| 9 | `\gN`, `\g+1`, `\g-2` | `\g42` | `{"type":"backreference","kind":"numeric_backreference","ref":{"sign":[],"value":42}}` (bare numeric back-reference) |

**PCRE2 semantics** (per `pcre2pattern(3)` § "Subroutine references and recursive patterns"):

- Angle/apostrophe forms (`\g<...>`, `\g'...'`) → **subroutine call** (re-execute the group)
- Brace/bare forms (`\g{...}`, `\gN`) → **back-reference** (match what the group captured)

The `kind` discriminator preserves this distinction — consumers can dispatch on `kind` to choose the right semantic. Pre-PGEN-RGX-0081 (parser releases 1.1.43 through 1.1.74) all `\g`-prefixed forms collapsed to `kind:"subroutine"`, losing this distinction.

### A group number (release `1.1.111`)

Since release `1.1.111` the default profile reads a group number as PCRE2 writes one. The shapes
above are unchanged, and `relaxed` reads every row as release `1.1.110` did.

| Text | PCRE2 | Default profile |
|---|---|---|
| `\g{1}`, `\g1`, `\g{01}`, `\g{-1}`, `\g{+1}`, `\g<1>`, `\g'1'` | a reference | ACCEPT |
| `\g<0>`, `\g'0'` | a call of the whole pattern | ACCEPT |
| `\g{0}`, `\g0` | error 115: zero names no group | REJECT |
| `\g{-0}`, `\g{+0}`, `\g<-0>` | error 126: a relative zero | REJECT |
| `\g6666666666`, `\g{123456}` | error 161: above 65535 | REJECT (six significant digits or more) |
| `\g`, `\g{3`, `\g{4df}`, `\g<5fg>`, `\g{A` | errors 157, 219, 142 | REJECT: `\g` is no escape of its own |

```ebnf
@transform: str::parse::<usize>().unwrap_or(0)
group_number_value = "0"* nonzero_digit digit{0,4}
@predicate: { name: fact_number_at_least, args: [regex_capture_group, $value, regex_group_numbering], phase: final }
group_number_existing = group_number_drawn !"0" !"1" !"2" !"3" !"4" !"5" !"6" !"7" !"8" !"9"          -> {sign: [], value: $1}
@predicate: { name: fact_number_at_least, args: [regex_capture_group, $value, regex_group_numbering], phase: post }
group_number_back  = "-" group_number_drawn !"0" !"1" !"2" !"3" !"4" !"5" !"6" !"7" !"8" !"9"      -> {sign: $1, value: $2}
@predicate: { name: fact_number_from_here_at_least, args: [regex_capture_group, $value, regex_group_numbering], phase: final }
group_number_ahead = "+" group_number_value !"0" !"1" !"2" !"3" !"4" !"5" !"6" !"7" !"8" !"9"      -> {sign: $1, value: $2}
```

The same rules read the number of a call `(?N)`, of a condition `(?(N)…)` and `(?(RN)…)`, and of
a list of groups.

**Since release `1.1.118` the group must exist** (ledger `REGEX-0163`; PCRE2's error 115). The
default profile refuses `\1` with no group, `(a)\2`, `(?1)`, `(?(1)a)` and `(a)\g{-2}`. A number is
checked when the whole pattern has been read, because the group may stand after the reference:
`\1(a)` and `(?1)(a)` are accepted. `-N` counts the groups opened before it and is checked where it
stands. `relaxed` asks neither, as before. The tree is the same: the check returns nothing.

**Since release `1.1.119` the number is the one PCRE2 gives** (ledgers `REGEX-0163` and `REGEX-0125`).
PCRE2 does not number every parenthesis that captures. Three rules decide, and the parser follows them:

| What is written | What PCRE2 numbers | Accepted | Refused (error 115) |
|---|---|---|---|
| a branch reset, `(?\|…\|…)` | each alternative starts again from the number the group opened at; after the group the highest one counts | `(?\|(a)\|(b))\1`, `(?\|(a)(b)\|(c))\2` | `(?\|(a)\|(b))\2` |
| the option `n`, `(?n)` or `(?n:…)` | a plain `(…)` has no number; a named group has one | `(?n)(a)(?<x>b)\1` | `(?n)(a)\1` |
| `+N` | the Nth group opened after this point, counted as above | `(?+1)(a)`, `(a)(?+1)(b)` | `(?+1)`, `(a)(?+1)`, `(?\|(a)(b)\|(?+3))` |

The option `n` ends with the group it was set in, and `(?-n)` and `(?^)` unset it. The recursion test of a missing
group, `(?(R1)a)`, is refused too since release `1.1.121`; until then the parser accepted it.

`backreference_digits` is itself annotated (`@transform: str::parse::<usize>`), so branch 0's `index` is a typed integer directly. Named-ref branches (1, 2, 3, 5, 7) carry a clean `name` string. Numeric-ref branches (4, 6, 8, 9) carry a `{sign, value}` object from the typed `signed_digits` rule.

**A two-digit `\N`: a reference or an octal escape** (ledger `REGEX-0125`, released in `1.1.119`). Whether `\10` is a backreference or an octal escape depends on how many groups stand before it, and the parser now counts them as PCRE2 does. Until `1.1.118` it counted every capturing parenthesis written, and returned a `backreference` node where PCRE2 compiles an octal escape. **This changes the tree of such a pattern, under both profiles:**

| Pattern | Groups PCRE2 numbers | The last atom since `1.1.119` (before: `"kind": "numeric"`) |
|---|---|---|
| `(?n)(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)\10` | 0 | `{"type":"escape","kind":"octal","digits":"10"}` |
| `(?\|(a)\|(b))(c)(d)(e)(f)(g)(h)(i)(j)\10` | 9 | `{"type":"escape","kind":"octal","digits":"10"}` |
| `(?\|(a)\|(b))(c)(d)(e)(f)(g)(h)(i)(j)(k)\10` | 10 | `{"type":"backreference","kind":"numeric","index":10}`, as before |

A one-digit `\N` is always a reference.

**A number too large for its field (release `1.1.121`, ledger `REGEX-0172`).** PCRE2 refuses a group number above 65535.
Until release `1.1.120` a run of twenty digits or more did not fit the parser's own number field and became 0, so
`\19999999999999999999` returned a reference to group 0. `\N` now reads at most nine digits; a longer run, or a number that
no group has, is the octal escape PCRE2 makes of it, or refused:

| Pattern | PCRE2 | Since `1.1.121` |
|---|---|---|
| `(a)\1999999999` | an octal escape `\1` and nine digits | the same |
| `\19999999999999999999` | an octal escape `\1` and nineteen digits | the same (until `1.1.120`: a reference with `"index": 0`) |
| `(a)\9999999999` | error 161, the number is too big | refused |
| `(a)\99999999999999999999` | error 161 | refused (until `1.1.120`: accepted) |

Zeros in front of a number do not count: `(?00000000000000000000001)(a)` calls group 1.

### Consumer extraction

```rust
fn classify_backreference(atom: &Value) -> Option<Backreference> {
    let obj = atom.as_object()?;
    if obj.get("type")?.as_str()? != "backreference" {
        return None;
    }
    match obj.get("kind")?.as_str()? {
        "numeric" => {
            // \1, \2, ...
            let index = obj.get("index")?.as_u64()?;
            Some(Backreference::Numeric(index))
        }
        "named" | "named_braced" => {
            // \k<NAME>, \k'NAME', \k{NAME}, \g{NAME}
            let name = obj.get("ref")?.as_str()?.to_string();
            Some(Backreference::Named(name))
        }
        "subroutine_named" => {
            // \g<NAME>, \g'NAME' — subroutine call (re-execute group by name)
            let name = obj.get("ref")?.as_str()?.to_string();
            Some(Backreference::SubroutineCallNamed(name))
        }
        "subroutine_numeric" => {
            // \g<N>, \g'N' — subroutine call (re-execute group N)
            let r = obj.get("ref")?;
            let sign = r.get("sign")?;
            let value = r.get("value")?.as_u64()?;
            Some(Backreference::SubroutineCallNumeric { sign: sign_str(sign), value })
        }
        "numeric_backreference" => {
            // \g{N}, \gN — numeric back-reference
            let r = obj.get("ref")?;
            let sign = r.get("sign")?;
            let value = r.get("value")?.as_u64()?;
            Some(Backreference::NumericBackref { sign: sign_str(sign), value })
        }
        _ => None,
    }
}
```

## `quoted_literal`

```ebnf
quoted_literal = "\\Q" quoted_literal_char+ "\\E"  -> {type: "atom", kind: "quoted_literal", body: $2}
```

A NON-empty TERMINATED PCRE2 `\Q...\E` quoted-literal block, as an atom (`char+` since release `1.1.89`, `REGEX-PCRE2-FIDELITY.3.23` — the empty case `\Q\E` moved to `zero_width`). Everything between `\Q` and `\E` is literal, including structural metacharacters (`\Q(?:\E`, `\Q**\E`, `\Q)\E` all accept). `body` is the array of matched chars (each `quoted_literal_char` is a single-char string; an escaped char like `\d` is the 2-element `["\\","d"]`).

### Shape — annotated

```json
{ "type": "atom", "kind": "quoted_literal", "body": [<chars>] }
```

### When this fires vs the sibling `\Q` rules

- `piece_quoted_run_quantified` (see [piece](rules-piece.md)) fires when a TERMINATED `\Q...\E` (≥1 char) is followed by a quantifier — the quantifier binds the LAST char (`\Qab\E*` = `a`, `b*`).
- `quoted_literal` fires for a non-empty terminated `\Q...\E` NOT followed by a quantifier.
- `empty_quoted_literal` (the `zero_width` in [piece](rules-piece.md#zero_width--the-transparent-stray-e-and-empty-qe)) handles `\Q\E`: bare `\Q\E` accepts (unchanged shape), `\Q\E*` REJECTS (err 109 — an empty quote is unrepeatable).
- `unterminated_quoted_literal` (below) handles a `\Q…` with no `\E`.

For `\Qab\E` (terminated, no trailing quantifier):

```json
{
  "atom": { "type": "atom", "kind": "quoted_literal", "body": ["a", "b"] },
  "quantifier": [],
  "type": "piece"
}
```

## `unterminated_quoted_literal`

```ebnf
unterminated_quoted_literal = "\\Q" quoted_literal_char*  -> {type: "atom", kind: "quoted_literal", body: $2}
```

Release `1.1.89` (`REGEX-PCRE2-FIDELITY.3.23`). A `\Q…` with NO closing `\E` quotes everything to END-OF-PATTERN as literal — so `\Q)`, `\Q(`, `\Q[`, `\Q^`, `\Q(?:`, `\Q**` are ACCEPTED as one literal run (before `1.1.89` these REJECTED, because `\Q` was mis-parsed as a shorthand escape and the tail as live regex). The empty tail (`char*` = 0) is bare `\Q` at end-of-pattern.

It is consumed ONLY by the standalone [piece](rules-piece.md#piece) branch `unterminated_quoted_literal -> {type:"piece", atom:$1, quantifier:[]}` — never as a quantifiable `atom`. That is deliberate: a non-atom greedy-to-end piece can never be the ABSORPTION branch's atom, which keeps the stimuli generator from emitting `\Q\E<quantifier>` (a duality break). Its `body` uses the same `{type:"atom", kind:"quoted_literal", body}` carrier as `quoted_literal`.

For `\Q)` (unterminated, `)` literal):

```json
{
  "atom": { "type": "atom", "kind": "quoted_literal", "body": [")"] },
  "quantifier": [],
  "type": "piece"
}
```

## `escape`

```ebnf
escape = "\\" escape_unit
```

The PCRE2 escape sequence wrapper. **Transparent** (`-> $2`, slice 17): the wrapper
contributes nothing to the output — the typed `escape_unit` object IS the atom.

### Shape

The typed escape object emitted by the matched `escape_unit` branch:

```json
{ "type": "escape", "kind": <form>, ... }
```

with `kind` ∈ `shorthand` / `control` / `hex` / `octal` / `unicode` / `property`
(payload fields per kind — see [Escape Subtree](rules-escape.md)).

### Example

For `\d` (exact probe output):

```json
{
  "atom": { "type": "escape", "kind": "shorthand", "char": "d" },
  "quantifier": [],
  "type": "piece"
}
```

The same single-object shape appears in every escape position — as an atom, inside a
character class body, and inside `class_range` endpoints. (In the pre-slice-14 era
this emitted the 2-element `["\\", <nested chain>]` sequence; that shape no longer
exists in any released artifact.)

## `posix_word_boundary_alias`

```ebnf
posix_word_boundary_alias = "[[:<:]]" -> {type: "anchor", kind: "posix_word_start"}
                          | "[[:>:]]" -> {type: "anchor", kind: "posix_word_end"}
```

PCRE2's BSD-style word-boundary aliases. 2-way Or, **annotated** as of slice 9 (post-1.1.37). Joins the same typed anchor family as the `anchor` rule.

### Shape

```json
{"type": "anchor", "kind": "posix_word_start"}    // for [[:<:]]
{"type": "anchor", "kind": "posix_word_end"}      // for [[:>:]]
```

Treated as atomic units at the parser level — NOT character classes despite the syntactic resemblance. Consumers dispatching on `obj.type == "anchor"` handle these uniformly with the regular anchor variants. See [Examples: Anchors and Boundaries](examples-anchors.md).

## `char_class`

```ebnf
char_class = "[" negation? class_initial_close? class_body "]"
```

The full character class atom. **Typed** (slice 26, post-1.1.56):

```json
{ "type": "atom", "kind": "char_class", "negated": <bool or []>,
  "initial_close": <bool or []>, "body": [<class items>] }
```

See [Character Class Subtree](rules-char-class.md) and
[Examples: Character Classes](examples-char-class.md) for the item shapes.

## `group`

```ebnf
group = capturing_group | noncapturing_group | named_group | python_named_group
```

Standard group forms. The `group` Or itself carries no annotation — each branch emits
its own typed `{type:"atom", kind:...}` carrier. See [Group Family](rules-groups.md).

## `subroutine_call`, `inline_modifiers`, `scoped_inline_modifiers`, `branch_reset_group`, `callout`, `conditional`, `lookaround`, `atomic_group`, `scan_substring_group`, `script_run_group`, `directive_verb`, `extended_class`, `code_block`, `comment_group`, `python_named_backreference`

All **typed** atom alternatives — each emits its own `{type, kind, ...}` object (the
identification table below lists every shape). Detailed per-rule documentation:

- [Group Family](rules-groups.md) — `subroutine_call`, `branch_reset_group`, `atomic_group`, `scan_substring_group`, `script_run_group`, `lookaround`, `conditional`, `python_named_backreference`.
- [Modifier Subtree](rules-modifiers.md) — `inline_modifiers`, `scoped_inline_modifiers`.
- [Anchors, Backreferences, and Misc](rules-misc.md) — `callout`, `directive_verb`, `extended_class`, `code_block`, `comment_group`.

## Identification table — what kind of atom is this?

When walking a piece's `atom` field, dispatch is: **bare string ⇒ literal text;
object ⇒ read `type` then `kind`.** The complete live-verified signature table:

| Construct | Signature in JSON | Example source |
|---|---|---|
| `literal` | bare string (single char; `"a"`, `"x"`, non-ASCII) | `a` |
| `whitespace_literal` | bare string, single whitespace char | `" "`, `"\t"` |
| `dot` | bare string `"."` | `.` |
| `anchor` (piece-level since `1.1.82`) | `{"type":"anchor","kind":"<name>"}` (`start_of_line`, `end_of_line`, `word_boundary`, `non_word_boundary`, …) | `^`, `$`, `\b`, `\B` |
| `posix_word_boundary_alias` | `{"type":"anchor","kind":"posix_word_start"\|"posix_word_end"}` | `[[:<:]]`, `[[:>:]]` |
| `escape` | `{"type":"escape","kind":"shorthand"\|"control"\|"hex"\|"octal"\|"unicode"\|"property"\|"single_byte", ...}` | `\d`, `\cA`, `\x41`, `\o{101}`, `\p{Lu}`, `\C` |
| `backreference` | `{"type":"backreference","kind":"numeric"\|"named"\|"named_braced"\|"numeric_backreference"\|"subroutine_named"\|"python_named", "ref"\|"index": ...}` | `\1`, `\k<n>`, `\k{n}`, `\g{2}`, `\g<n>`, `(?P=n)` |
| `quoted_literal` | `{"type":"atom","kind":"quoted_literal","body":[<chars>]}` | `\Qab\E`, unterminated `\Q…`, empty `\Q\E` |
| `char_class` | `{"type":"atom","kind":"char_class","negated":…,"initial_close":…,"body":[…]}` | `[a-z]`, `[^\d]` |
| `capturing_group` | `{"type":"atom","kind":"capturing_group","body":<pattern>}` | `(abc)` |
| `noncapturing_group` | `{"type":"atom","kind":"noncapturing_group","body":<pattern>}` | `(?:abc)` |
| `named_group` | `{"type":"atom","kind":"named_group","name":<str>,"body":<pattern>}` | `(?<n>a)`, `(?'n'a)` |
| `python_named_group` | `{"type":"atom","kind":"python_named_group","name":<str>,"body":<pattern>}` | `(?P<n>a)` |
| `atomic_group` | `{"type":"atom","kind":"atomic_group","body":<pattern>}` | `(?>ab)`, `(*atomic:ab)` |
| `branch_reset_group` | `{"type":"atom","kind":"branch_reset_group","body":<pattern>}` | `(?\|a\|b)` |
| `lookaround` | `{"type":"atom","kind":"lookahead"\|"lookbehind"\|"non_atomic_lookahead"\|"non_atomic_lookbehind","positive":<bool>,"body":<pattern>}` or `{"kind":"alpha_lookaround","name":<str>,"body":<pattern>}` | `(?=x)`, `(?<!x)`, `(?*x)`, `(*nla:x)` |
| `inline_modifiers` | `{"type":"atom","kind":"inline_modifiers","spec":<spec>}` | `(?i)`, `(?^x)` |
| `scoped_inline_modifiers` | `{"type":"atom","kind":"scoped_inline_modifiers","spec":<spec>,"body":<pattern>}` | `(?i-mx:foo)` |
| `callout` | `{"type":"atom","kind":"callout","arg":<[] \| int \| {payload,quote}>}` | `(?C12)`, `(?C"str")` |
| `conditional` | `{"type":"atom","kind":"conditional","condition":…,"yes_branch":…,"no_branch":…}` | `(?(1)y\|n)` |
| `subroutine_call` | `{"type":"atom","kind":"subroutine_call","target":{…}}` | `(?R)`, `(?&n)`, `(?1)` |
| `code_block` | `{"type":"atom","kind":"code_block","lang":<str\|null>,"content":[<chars>]}` | `(?{lua: …})` |
| `comment_group` | `{"type":"atom","kind":"comment","text":<str>}` | `(?#comment)` |
| `directive_verb` | `{"type":"atom","kind":"directive_verb","body":{…}}` | `(*ACCEPT)`, `(*UTF8)` |
| `extended_class` | `{"type":"atom","kind":"extended_class","body":[…]}` | `(?[ … ])` |
| `scan_substring_group` | `{"type":"atom","kind":"scan_substring_group","name":<str>,"captures":[…],"body":<pattern>}` | `(*scs:(1)ab)` |
| `script_run_group` | `{"type":"atom","kind":"script_run_group","name":<str>,"body":<pattern>}` | `(*sr:ab)` |

**Two groups of one name (release `1.1.114`, ledger `REGEX-0130`).** Under the default profile a named group whose name another group already has is refused, as PCRE2 refuses it (error 143): `(?<a>x)(?<a>y)`, `(?<a>(?<a>x))`, `(?<a>x)(?P<a>y)`. Two things lift the refusal, as in PCRE2: the option `J` set before the second group, and a branch reset open around it (the alternatives of `(?|…)` share their numbers, so `(?|(?<a>x)|(?<a>y))` names one group). The grammar states it at the name: `capture_name` asks the composed predicate `regex_group_name_is_free` before the group's open marker records the name. Since release `1.1.119` (ledger `REGEX-0165`) the option `J` ends with the group it was set in and with `(?-J)`, as in PCRE2: `(?J:(?<a>x))(?<a>y)` and `(?J)(?<a>x)(?-J)(?<a>y)` are refused, and `(?^)` leaves `J` as it was. PCRE2 also compares the groups' numbers inside a branch reset, and refuses two names for one number (its error 165); the parser asks neither, so `(?|(?<a>x)|(b)(?<a>y))` and `(?|(?<a>x)|(?<b>y))` are still accepted (four cells of the oracle, kept in the table as defects: the fact that holds a group's name does not hold its number yet). `relaxed` reads a group's name unchecked, as release `1.1.113` did. The tree of a named group is what it was.

A robust consumer-side discriminator is now a `kind` lookup:

```rust
fn classify_atom(atom: &Value) -> AtomKind {
    match atom {
        // Bare string = literal text (a literal char, the dot, or whitespace).
        Value::String(s) if s == "." => AtomKind::Dot,
        Value::String(_) => AtomKind::Literal,
        Value::Object(obj) => {
            match obj.get("type").and_then(|v| v.as_str()) {
                Some("anchor") => AtomKind::Anchor,           // read obj["kind"]
                Some("escape") => AtomKind::Escape,           // read obj["kind"] + payload
                Some("backreference") => AtomKind::Backreference,
                Some("atom") => {
                    // the structural constructs — dispatch on kind
                    match obj.get("kind").and_then(|v| v.as_str()) {
                        Some("char_class") => AtomKind::CharClass,
                        Some("quoted_literal") => AtomKind::QuotedLiteral,
                        Some("capturing_group") | Some("noncapturing_group")
                        | Some("named_group") | Some("python_named_group") => AtomKind::Group,
                        Some("lookahead") | Some("lookbehind")
                        | Some("non_atomic_lookahead") | Some("non_atomic_lookbehind")
                        | Some("alpha_lookaround") => AtomKind::Lookaround,
                        Some(k) => AtomKind::Other(k.to_string()),
                        None => AtomKind::Unknown,
                    }
                }
                _ => AtomKind::Unknown,
            }
        }
        _ => AtomKind::Unknown,
    }
}
```

> **Migration note.** Pre-typed-era consumers dispatched on structural prefixes
> (`arr[0] == "\\Q"`, `"("`-prefix walks, 2-element `["\\", …]` escapes). Those raw
> shapes no longer exist in any released artifact; the string-vs-object + `type`/`kind`
> dispatch above fully replaces them.
