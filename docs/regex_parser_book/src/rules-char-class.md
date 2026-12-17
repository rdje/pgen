# Character Class Subtree

PCRE2 character classes (`[abc]`, `[a-z]`, `[^a-z]`, `[[:alpha:]]`, `[]x]`, …) live under
`char_class`, which emits a **typed** `{type: "atom", kind: "char_class", negated,
initial_close, body}` object. Since release `1.1.84` (`REGEX-PCRE2-FIDELITY.3.15`, ledger
`REGEX-0091`) the grammar encodes the **full PCRE2 class-open model** — member *visibility*,
negation-through-invisibles, and the initial-`]`-literal rule — all oracle-verified against
`pcre2test` 10.47.

## The PCRE2 class-open model (what the grammar encodes)

PCRE2 reads a class opening like this, and so does this grammar:

1. **Invisible items never count.** A stray `\E` and the empty `\Q\E` are zero-width — they
   can appear anywhere in a class but never make it non-empty and never affect the opening
   rules. `[\E]` is **rejected** (err 106 in PCRE2): the `\E` is invisible, so the `]` becomes
   a literal member and the class is then unterminated.
2. **The first non-invisible char after `[` is the negation caret** (if it is `^`). So
   `[\E^a]` is a *negated* class of `a` — and a `^` anywhere later is an ordinary member:
   `[^^]` is a negated class containing the literal `^`.
3. **A `]` seen before any visible member is a LITERAL member** — immediately after the
   opening (`[]]`), after the negation (`[^]]`), or after invisibles (`[\E]x]` is the class
   `]x`). Only after at least one visible member (or that initial `]`-literal) does `]` close
   the class. `[]` and `[^]` therefore reject: the `]` is a member and nothing closes.
4. **In-class `\Q` is always the quote-opener**, never a shorthand escape. `[\Q]` quotes the
   `]` and leaves the class unterminated → reject.

| Input | Verdict | Why |
|---|---|---|
| `[\E]` `[\Q\E]` `[^\E]` | REJECT | invisible-only — the `]` became a literal member, unterminated |
| `[\E]x]` `[\Q\E]]` `[^\E]x]` | ACCEPT | invisibles skipped → initial `]` is a literal member |
| `[^^]` `[^\E^]` | ACCEPT | the second caret is a member of the negated class |
| `[\E^a]` | ACCEPT | negation recognized through the invisible `\E` (`negated: true`) |
| `[\E^]` `[\Q\E^]` | REJECT | the caret negates → the class is then empty/unterminated |
| `[\Q^\E]` `[\^]` | ACCEPT | a quoted/escaped caret is a member, never negation |
| `[\Q]` `[\Qa]` `[a\Q]` | REJECT | unterminated in-class quote (the `]` is quoted) |
| `[]` `[^]` | REJECT | the first `]` is a literal member; nothing closes the class |

## `char_class`

```ebnf
char_class = "[" class_negated_open? class_zero_width* !class_initial_range !class_initial_range_invalid class_initial_close class_body "]"    -> {type: "atom", kind: "char_class", negated: $2, initial_close: $6, body: $7}
           | "[" class_negated_open? class_zero_width* !class_initial_range_invalid class_initial_range{1,1} class_item* "]"    -> {type: "atom", kind: "char_class", negated: $2, initial_close: [], body: [$5**, $6**]}
           | "[" class_negated_open class_body_nonempty "]"              -> {type: "atom", kind: "char_class", negated: $2, initial_close: [], body: $3}
           | "[" !class_bracket_token_tail !class_posix_token_tail class_body_nonempty_nocaret "]"  -> {type: "atom", kind: "char_class", negated: [], initial_close: [], body: $4}
           | "[" &class_posix_token_tail &class_open_posix_kept class_body_nonempty_nocaret "]"  -> {type: "atom", kind: "char_class", negated: [], initial_close: [], body: $4}
```

Four alternatives, one typed shape. The fourth passes under the `relaxed` profile only; it is described under
[A POSIX token where a class would open](#a-posix-token-where-a-class-would-open--error-112).

- **Alt 1 — the initial-`]`-literal form**: optional negation opening, optional invisibles,
  then a literal `]` member, then any items (`[]]`, `[^]a]`, `[\E]x]`).
- **Alt 2 — negated, ordinary body**: a negation opening (which itself absorbs surrounding
  invisibles), then a body with ≥1 *visible* member (`[^a]`, `[^^]`, `[\E^a]`).
- **Alt 3 — non-negated, ordinary body**: a body with ≥1 visible member whose *first* visible
  member is structurally caret-free — a leading bare `^` would have been the negation
  (`[abc]`, `[\Ea]`, `[a^]` — the caret is fine after the first member). Its two guards refuse a
  bracket token formed by the opening `[` itself: `[.a.]` and `[=a=]` (error 113) and, since
  release `1.1.108`, `[:x:]` (error 112).
- **Alt 4 — the same body where a POSIX token follows the `[`, under `relaxed` only**: the reading
  of `1.1.107` for `[:x:]`, kept for consumers that need time. Under the default profile this
  alternative never passes.

### Shape

```json
{
  "type": "atom",
  "kind": "char_class",
  "negated": <true when a negation caret opened the class, [] otherwise>,
  "initial_close": <true when the class opened with a literal-`]` member, [] otherwise>,
  "body": [ <class item values, in source order — see class_item> ]
}
```

The invisible items consumed by the opening slots (`class_negated_open`, the alt-1
`class_zero_width*`) are **dropped** from the typed shape (the same convention as
`class_range`'s zero-width slots). Invisibles *inside* the body (after the first visible
member) still appear as body items.

### Examples (all verified against the running parser)

| Input | Typed value |
|---|---|
| `[ab]` | `{"body": ["a", "b"], "initial_close": [], "negated": [], …}` |
| `[]]` | `{"body": [], "initial_close": true, "negated": [], …}` |
| `[\E]x]` | `{"body": ["x"], "initial_close": true, "negated": [], …}` |
| `[^^]` | `{"body": ["^"], "initial_close": [], "negated": true, …}` |
| `[\E^a]` | `{"body": ["a"], "initial_close": [], "negated": true, …}` |
| `[a-z]` | `{"body": [{"type": "class_range", "start": "a", "end": "z"}], …}` |
| `[[:alpha:]]` | `{"body": [{"type": "posix_class", "name": "alpha", "negated": []}], …}` |
| `[\Qa\E]` | `{"body": [{"type": "class_quoted_literal", "body": ["a"]}], …}` |
| `[a\Q\E]` | `{"body": ["a", {"type": "class_quoted_literal", "body": []}], …}` |
| `[a\E]` | `{"body": ["a", "\\E"], …}` (an in-body stray `\E` stays a body item) |

> **AST correction note (release `1.1.84`).** `[\E^a]`, `[\Q\E^a]` and `[\E^-z]` previously
> parsed as *non-negated* classes carrying `"\\E"` and `"^"` as members. That was
> PCRE2-unfaithful; they are now `negated: true` with the invisibles dropped, as above.

## `class_negated_open`

```ebnf
class_negated_open = class_zero_width* negation class_zero_width*    -> $2
```

The PCRE2 negation opening: the caret with its surrounding invisibles. The `-> $2`
passthrough keeps the classic `negated` slot convention — a matched optional contributes the
bare `true`, an unmatched one contributes `[]`.

## `negation`

```ebnf
@generate: "^" if $1 else ""
@semantic_value: $1 != null
negation = "^"                                                 -> true
```

Emits the typed `true`.

## `class_initial_close`

```ebnf
class_initial_close = "]"                                            -> true
```

The literal-`]`-member marker (PCRE2 quirk: a `]` before any visible member is a member, not
the terminator). Emits the typed `true` into the `initial_close` slot.

## `class_body`

```ebnf
class_body     = class_item*
```

The alt-1 body (after an initial `]`-literal): zero or more items, no visibility requirement
(the `]`-literal already made the class non-empty). Its value is the flat item list.

## `class_body_nonempty` / `class_body_nonempty_nocaret`

```ebnf
class_body_nonempty = class_zero_width* class_item_visible{1,1} class_item*   -> [$1**, $2**, $3**]
class_body_nonempty_nocaret = class_zero_width* class_item_visible_nocaret{1,1} class_item*   -> [$1**, $2**, $3**]
```

The ordinary bodies: optional invisible prefix, then **one visible member**, then any items.
The `-> [$1*, $2, $3*]` flatten keeps the value a single flat item list, byte-identical to
the pre-`1.1.84` shape for every previously-accepted input. The `_nocaret` variant (used by
the no-negation alternative) excludes a bare `^` from the *first visible* position only —
that caret would have been the negation.

## `class_item`

```ebnf
class_item = class_xx_blank -> []
           | !invalid_class_range class_item_core                   -> $2
           | !invalid_class_range class_run_range -> $2
class_item_core = posix_class
                | stray_class_end_quote
                | class_range
                | quoted_class_literal_item
                | class_member_literal
                | class_escape
```

The unrestricted item (used after the first visible member / after an initial `]`-literal).
The leading `!invalid_class_range` is a zero-width guard that rejects a class range with a
nonliteral endpoint (see [Nonliteral class-range endpoints](#nonliteral-class-range-endpoints-the-invalid_class_range-guard)
below); `-> $2` passes the matched `class_item_core` value through unchanged, so the typed
value is byte-identical to the pre-guard alternation. Branch 4 of `class_item_core` is
`class_member_literal` (a guarded one-char literal — see
[POSIX name validity](#posix-name-validity--the-class_member_literal-guard)), whose value is
the same bare-string char as the underlying `class_literal`.

| Branch | Form | Typed value |
|---|---|---|
| 0 | `[:alpha:]` etc. | `{"type": "posix_class", "name": <str>, "negated": <true \| []>}` |
| 1 | stray `\E` (zero-width) | `"\\E"` (string) |
| 2 | `a-z` etc. | `{"type": "class_range", "start": <atom>, "end": <atom>}` |
| 3 | `\Q…\E` (possibly empty) | `{"type": "class_quoted_literal", "body": [<chars>]}` |
| 4 | one literal char (`class_member_literal`) | `"<char>"` (string) |
| 5 | `\d`, `\x41`, … | the typed escape object — see [Escape Subtree](rules-escape.md) |

## `class_item_visible` / `class_item_visible_nocaret`

```ebnf
class_item_visible = !invalid_class_range class_item_visible_core       -> $2
                   | !invalid_class_range class_run_range -> $2
class_item_visible_core = posix_class
                        | class_range
                        | quoted_class_literal_member
                        | class_member_literal
                        | class_escape
class_item_visible_nocaret = !"^" !invalid_class_range class_item_visible_nocaret_core -> $3
                           | !invalid_class_range class_run_range -> $2
class_item_visible_nocaret_core = posix_class
                                | class_range
                                | quoted_class_literal_member
                                | class_member_literal_nocaret
                                | class_escape
```

`class_item` minus the invisible forms (branch 1 stray `\E`; the *empty* `\Q\E`), preserving
the same relative alternative order, each carrying the same `!invalid_class_range` guard. The
`_nocaret` variant swaps in `class_member_literal_nocaret` so a bare `^` cannot fill the
first-visible slot of a non-negated class. Their values are the same typed values as the
matching `class_item` branches — consumers never see a difference.

Since release `1.1.121` a bare `^` cannot begin a **range** there either (`!"^"`, ledger `REGEX-0184`). `[^-z-a]` is the negation of a
hyphen and a range out of order, which PCRE2 refuses (108); releases `1.1.117` to `1.1.120` read it a second time, as the range
from `^` to `z`, a hyphen and an `a`.

| Pattern | Verdict | Why |
|---|---|---|
| `[^-z-a]`, `[^-a--]` | REJECT | 108, a range out of order behind the negation |
| `[^-z-\d]` | REJECT | 150, a range that ends at a class |
| `[^-a-z]`, `[^^-z]` | ACCEPT | negated: a hyphen and `a` to `z`; the range from `^` to `z` |
| `[\^-z]`, `[\Q^\E-z]` | ACCEPT | an escaped or quoted `^` is a member, and may begin a range |


## Nonliteral class-range endpoints (the `invalid_class_range` guard)

A character-class range whose LEFT or RIGHT endpoint is a **nonliteral** shorthand
(`\d \D \h \H \s \S \v \V \w \W`) or property (`\p…` / `\P…`) escape is malformed in PCRE2
(err 150 "invalid range"): `[\d-x]`, `[a-\d]`, `[\p{Lu}-x]`, `[a-\p{Lu}]`, `[\d-\w]`. A
zero-width negative lookahead at each class-item position rejects them at the grammar layer
(they were previously rejected only by the out-of-band compile-contract validator — this
migrates the reject into the EBNF, `REGEX-PCRE2-FIDELITY.4.5.b`, ledger `REGEX-0107`):

```ebnf
invalid_class_range = class_range_nonliteral_atom class_zero_width* "-" class_zero_width* ( class_range_nonliteral_atom | class_atom )
                    | class_atom class_zero_width* "-" class_zero_width* class_range_nonliteral_atom
                    | descending_class_range
                    | posix_class class_zero_width* "-" class_zero_width* ( class_atom | class_range_nonliteral_judged )
                    | class_atom class_zero_width* "-" class_zero_width* ( posix_class | class_posix_syntax_end )
class_range_nonliteral_atom = "\\" class_range_nonliteral_shorthand
                            | "\\" property_escape
class_range_nonliteral_shorthand = 'd' | 'D' | 'h' | 'H' | 's' | 'S' | 'v' | 'V' | 'w' | 'W'
```

(The last two alternatives — the POSIX-class range endpoints — are covered in their own
subsection below.)

The guard is deliberately narrow so the **literal-dash carve-outs** stay valid: `[a-]` and
`[-a]` (dash at an edge), `[\d-]` (a nonliteral followed by a trailing dash and `]` — shape 1
requires a real endpoint atom after the `-`), `[\d\-x]` (an *escaped* dash is a literal
member — the `-` in the guard is a bare terminal), `[\da-z]` and `[-\d]` (a nonliteral member
adjacent to but not part of a range). Valid literal-escape ranges (`[\n-\r]`, `[\x30-\x39]`)
and nonliteral **members** (`[\d]`, `[\p{Lu}]`, `[\s\w]`) are unaffected — only a nonliteral
used as a range *endpoint* is rejected.

`invalid_class_range` and its `class_range_nonliteral_*` helpers are referenced only inside
the `!(…)` lookahead, so they are never positively entered; certificate-coverage certifies
them by **PROOF** (the lookahead-only / positively-unreachable class), keeping regex
`UNKNOWN=0`.

**Two ends more since release `1.1.121`** (ledger `REGEX-0176`), under the default profile. PCRE2 refuses a range before it looks at
the name of the POSIX class at its end, so `[A-[:foo:]]` has its error 150 as `[A-[:digit:]]` has; `class_posix_syntax_end` reads any
text in that syntax. And a range may not go from a POSIX class to a shorthand or a property either: `[[:digit:]-\d]`,
`[[:digit:]-\p{L}]`. Releases to `1.1.116` refused both forms and `1.1.117` to `1.1.120` accepted them; `relaxed` does, as a range
to `[` and the characters after it.

| Pattern | Verdict | Why |
|---|---|---|
| `[A-[:foo:]]`, `[A-[:digit:]]` | REJECT | 150, a range that ends at POSIX syntax |
| `[[:digit:]-\d]`, `[[:digit:]-z]` | REJECT | 150, a range that begins with a POSIX class |
| `[[:digit:]-]`, `[[:digit:]\-\d]` | ACCEPT | the hyphen is a member |
| `[A-[:]]` | ACCEPT | no POSIX syntax: a range from `A` to `[`, then `:`, then a literal `]` |

### Descending literal ranges (the `descending_class_range` alternative)

The third `invalid_class_range` alternative rejects a range of two **literal** endpoints whose
left code point exceeds the right — `[z-a]`, `[9-0]`, `[\x39-\x30]`, `[\x{100}-a]` (PCRE2 err
108 "range out of order in character class"). Unlike the nonliteral shapes, this is a **value**
constraint, so it is gated by the general `value_compare_codepoint` `@predicate`
(`RULE-SPAN-VALUE-CONSTRAINT.3`, ledger `REGEX-0108`, `REGEX-PCRE2-FIDELITY.4.5.c`):

```ebnf
@predicate: { name: value_compare_codepoint, args: [$1, gt, $5], phase: post }
descending_class_range = class_range_start_value class_zero_width* "-" class_zero_width* class_range_end_value
class_range_endpoint = class_range_endpoint_core -> $1
                     | class_range_space -> "\x20"
                     | class_range_tab -> "\x09"
class_range_decodable_atom = class_range_decodable_escape | letter | digit | class_safe_special | unicode_char | raw_control_char
class_range_decodable_escape = "\\" hex_escape | "\\" octal_escape | "\\" control_escape | "\\" codepoint_escape | "\\" !whitespace class_range_simple_escape
```

The predicate DECODES each endpoint's RAW spelling (`class_range_endpoint -> $text` re-emits
the matched text) to its Unicode code point, with the table `@character_spellings` that stands at the grammar's entry rule, and matches when left > right — so the rule
succeeds exactly for a descending range, and the `!invalid_class_range` guard blocks it. The
braced `[\x{100}-a]` is the code-point discriminator: a textual compare (`\`=92 < `a`=97) would
wrongly ACCEPT; only decoding (256 > 97) rejects. `class_range_decodable_atom` is restricted to
endpoints the decoder can recover: bare **non-whitespace** literals plus the hex/octal/control/
simple escapes. Two endpoint families are deliberately **excluded** because their `$text`
reaches the predicate as `None` or empty — making the gate inapplicable (non-blocking) and
over-blocking a *valid* range: an undecodable escape (`\Q..\E`, `\u{}`) and a **bare whitespace**
literal (a `class_literal → whitespace` match reaches the predicate with an empty raw spelling —
a latent pipeline finding). So ascending whitespace ranges (`[ -!]`, `[ --]`, `[\t-a]`) keep
ACCEPTing. Descending ranges with those endpoints are refused by the grammar since release `1.1.117`.

### POSIX-class range endpoints (the `posix_class` alternatives)

The last two `invalid_class_range` alternatives reject a range whose LEFT or RIGHT endpoint is a
valid POSIX class (`[:name:]`) — `[[:alpha:]-z]` (POSIX left) and `[!-[:alpha:]]` (POSIX right),
both PCRE2 err 150 "invalid range in character class" (`REGEX-PCRE2-FIDELITY.4.5.d`, ledger
`REGEX-0109`). Without the guard the grammar over-accepts these: `class_atom` reads the bracket's
`[` as a `class_safe_special` literal `0x5B`, so an *ascending* `!-[` range forms and the
trailing `:alpha:]` become separate members. The alternatives reference the existing
positively-reachable [`posix_class`](#posix_class) rule (so no new lookahead-only rule is added,
and certificate-coverage `total` is unchanged):

```ebnf
invalid_class_range = …
                    | posix_class class_zero_width* "-" class_zero_width* class_atom
                    | class_atom class_zero_width* "-" class_zero_width* posix_class
```

The `class_atom`-after-`-` requirement keeps the trailing-dash carve-out valid: `[[:alpha:]-]`
(a POSIX class then a trailing literal dash and `]`) has no atom after the `-`, so neither
alternative matches and it ACCEPTs — exactly like PCRE2. Ordinary POSIX-class members
(`[[:alpha:]a]`, `[a-z[:digit:]]`, `[[:alpha:][:digit:]]`) are unaffected: they carry no range
dash. The *descending* POSIX-right cases (`[x-[:alpha:]]`, where the literal `[`=0x5B is below the
left endpoint) are already rejected by `descending_class_range` above.

Only **valid POSIX names** migrate here. A range whose endpoint is a collating (`[.a.]`) or
equivalence (`[=a=]`) bracket-token is handled separately, by the `class_bracket_token` recognizer
— see [Collating-element / equivalence-class bracket-tokens](#collating-element--equivalence-class-bracket-tokens-the-class_bracket_token-guard)
below (`REGEX-PCRE2-FIDELITY.4.12`).

> **Note (behavior change, PCRE2-convergent).** This migration mostly encodes a reject the
> out-of-band validator already made, but it also closes a validator accepts-invalid hole:
> patterns like `[[:digit:]-   ]` (a POSIX class as a range left endpoint, followed only by
> whitespace before `]`) were previously **accepted** by the released parser (the validator's
> trailing-dash heuristic skipped the whitespace even for a nonliteral left endpoint), where
> `pcre2test` 10.47 rejects them (err 150). The grammar now correctly rejects that subset. The
> zero-width `[[:alpha:]-\Q\E]` carve-out (dash then an empty `\Q\E` then `]`) stays **accepted**,
> matching PCRE2.

**Scope:** shorthand + property endpoints (`.4.5.b`), descending literal ranges with a decodable
non-whitespace endpoint (`.4.5.c`), POSIX-class endpoints (`.4.5.d`), and collating/equivalence
bracket-tokens (`.4.12`, below) are rules of the grammar, and so are the quoted and bare-blank endpoints since
release `1.1.117`. Nothing outside the grammar judges a range.

### Collating-element / equivalence-class bracket-tokens (the `class_bracket_token` guard)

A POSIX **collating-element** `[.….]` or **equivalence-class** `[=…=]` bracket-token inside a
character class is rejected by PCRE2 — err 113 "POSIX collating elements are not supported" as a
standalone / member / range-LEFT token, and err 150 "invalid range" as a range-RIGHT endpoint (the
`-` triggers the range error first). PCRE2 does not support them at all
(`REGEX-PCRE2-FIDELITY.4.12`, ledger `REGEX-0110`). Without a recognizer the grammar over-accepts
every one: `class_literal` reads the token's `[` as a `class_safe_special` literal `0x5B`, so the
surrounding `.`/`a`/`=` fall through to separate literal members. The `class_bracket_token`
recognizer matches the shape from its leading `[` and a `.]` / `=]` terminator:

```ebnf
class_bracket_token      = "[" class_bracket_token_tail
class_bracket_token_tail = "." ( "\\" "]" | "\\" "\\" | !".]" !"]" !"[." builtin_any_char )* ".]"
                         | "=" ( "\\" "]" | "\\" "\\" | !"=]" !"]" !"[=" builtin_any_char )* "=]"
class_posix_token_tail   = ":" ( "\\" "]" | "\\" "\\" | !":]" !"]" !"[:" builtin_any_char )* ":]"
```

Since release `1.1.108` the three scans are one, and it is PCRE2's own (`check_posix_syntax` in
`src/pcre2_compile.c`): a backslash before `]` or before another backslash skips both characters;
an unescaped `]`, or a nested opener with the same terminator, means the `[` begins no token; the
terminator followed by `]` ends the token. Until then the `.` and `=` scans crossed a `]` that
follows `\\`, so `[[.a\\].]]` was refused where PCRE2 compiles it. The third line is the `[:…:]`
form, used by the [POSIX name validity](#posix-name-validity--the-class_member_literal-guard) guard.

It is referenced only inside `!(…)` lookaheads (and inside the lookahead-only `invalid_class_range`),
so both rules are lookahead-only / positively-unreachable → certified by PROOF. The recognizer blocks
the shape at **three** positions a class `[` can be read as a literal:

- the **member** position — `!class_bracket_token` on `class_member_literal` / `class_member_literal_nocaret`
  (the same idiom as the [POSIX name validity](#posix-name-validity--the-class_member_literal-guard)
  guard), so `[[.a.]]`, `[a[.a.]b]`, `[[.a.]-z]` reject;
- the **class-open** position — `!class_bracket_token_tail` right after the opening `"["` in the
  no-caret `char_class` alternative, because the *opening* bracket itself forms the opener: `[.a.]`
  (a single leading `[`) is err 113. The guard sits before the invisible-prefix slot, so it fires only
  when `.`/`=` is literally the first char after `[`;
- the **range-RIGHT** endpoint — a `class_atom … "-" … class_bracket_token` alternative on
  `invalid_class_range`, so an *ascending* `[!-[.a.]]` (not caught by `descending_class_range`) rejects.

The tokenization is PCRE2-exact (every case oracle-verified against `pcre2test` 10.47):

| Input | Verdict | Why |
|---|---|---|
| `[.a.]` `[=a=]` `[..]` `[[.a.]]` `[a[.a.]b]` `[[.a.]-z]` | **REJECT** | a `[.`/`[=` opener with a `.]`/`=]` terminator |
| `[!-[.a.]]` `[!-[=a=]]` | **REJECT** | ascending range with a collating/equivalence RIGHT endpoint (err 150) |
| `[.\].]` `[.a\.]` | **REJECT** | content scan crosses an escaped `\]`; `\` escapes only `]`, not the terminator dot |
| `[.]` `[=]` | ACCEPT | a lone `.`/`=` is a literal — no `.]`/`=]` terminator |
| `[[.]` `[.ab]` | ACCEPT | opener with no terminator before the class closes |
| `[.].]` `[.a].]` | ACCEPT | the class closes at the first unescaped `]`; the scan stops there |
| `[[.a\\].]]` `[[=a\\]=]]` | ACCEPT (since `1.1.108`) | `\\` is skipped as a pair, so the `]` after it is unescaped and ends the scan |
| `[^.a.]` `[\E.a.]` | ACCEPT | a `^` negation or an invisible `\E`/`\Q\E` breaks the class-open opener |
| `[a.b]` `[x.a.]` `[\.a.]` `[\[.a.]` | ACCEPT | no `[.`/`[=` opener (the `.` is not immediately after a `[`, or the `[`/`.` is escaped) |

The *descending* range-RIGHT cases (`[a-[.a.]]`, `[z-[.a.]]`, where the left endpoint's code point is
above `[`=0x5B) were already rejected by `descending_class_range`.

## Walking a class body

```rust
fn class_items(class_atom: &Value) -> Vec<&Value> {
    class_atom["body"].as_array().unwrap().iter().collect()
}

fn classify_class_item(item: &Value) -> ClassItemKind {
    match item {
        Value::String(s) if s == "\\E" => ClassItemKind::StrayEndQuote, // zero-width
        Value::String(s) => ClassItemKind::Literal(s),                  // one member char
        Value::Object(map) => match map["type"].as_str() {
            Some("posix_class") => ClassItemKind::PosixClass,
            Some("class_range") => ClassItemKind::Range,
            Some("class_quoted_literal") => ClassItemKind::QuotedLiteral,
            Some("escape") => ClassItemKind::Escape,
            _ => ClassItemKind::Unknown,
        },
        _ => ClassItemKind::Unknown,
    }
}
```

For `[abc-z]`: `body` = `["a", "b", {"type": "class_range", "start": "c", "end": "z"}]`.

> **A blank in a class under the option `xx` (ledger `REGEX-0141`, released in `1.1.117`).** PCRE2
> ignores an unescaped space and tab inside a class when `xx` is in force, and since release `1.1.117`
> so does the parser (`class_xx_blank`; a blank that is a member is `class_blank_literal`).
> `(?xx)[a b]` returns the members `"a"` and `"b"`; `(?xx)[a -z]` and `(?xx)[a- z]` return the range
> from `a` to `z`. An escaped space stays a member. Releases up to `1.1.116` returned the bare blank
> as a member, or took it for the end of a range. Inside a class nested in an extended class `(?[…])`
> PCRE2 ignores the blank with no option set; the tree returns that nested class as its run of
> tokens, blanks included, as before, and since release `1.1.116` a range written with one is no
> longer refused (`REGEX-0138`).

> **A range beside a quoted run (ledgers `REGEX-0147` and `REGEX-0155`, released in `1.1.117`).**
> PCRE2 forms a range from the LAST character of a quoted run, and to the FIRST character of one.
> Since release `1.1.117` the tree says the same (`class_run_range`). `[\Qab\E-z]` returns the quote
> of `a` alone and then the range from `b` to `z`, whose start is
> `{"type":"class_quoted_range_atom","char":"b"}`; `[a-\Qyz\E]` returns the range from `a` to `y` and
> then the quote of `z` alone. The reading chains as in PCRE2: `[\Qab\E-\Qcd\E-\Qef\E]` is `a`, `b`
> to `c`, `d` to `e`, `f`. A second hyphen after such a range is a member: `[\Qab\E-c-a]` is `a`, the
> range from `b` to `c`, the hyphen and `a`.
>
> The order of such a range is judged at the character PCRE2 uses. The default profile refuses
> `[\Qaz\E-b]` (`z` to `b`, PCRE2's error 108) and accepts `[\Qza\E-b]` (`z`, and `a` to `b`); it
> refuses a chain that ends at a class escape or a POSIX class, `[\Qab\E-\Qcd\E-\d]` (error 150: the
> range that starts at `d` has no end). `relaxed` keeps each text the default profile newly refuses.
> A quote that holds a backslash before another backslash, or ends in one, is a member like any
> other quote: `[\Q\\E]` is a class of one backslash (the page on
> [quoted literals](examples-quoted-literal.md)). Releases up to `1.1.116` returned the hyphen
> beside a run of two or more characters as a member and compared the FIRST byte of a run.

> **A range from the `]` that opens a class (ledger `REGEX-0149`, released in `1.1.117`).** PCRE2
> reads `[]-a]` as the range from `]` to `a`: it matches `^` and does not match `-`. Since release
> `1.1.117` the parser returns that range (`class_initial_range`): `"initial_close": []` and the body
> `[{"type":"class_range","start":"]","end":"a"}]`, the tree of `[\]-a]`. The same holds for
> `[^]-a]` and where the end point is quoted (`[]-\Qa\E]`). Where a second hyphen follows, the class
> is accepted: `[]-a-A]`, `[^]-a-A]`, `[]-z-a]`, `[]-a--]` and `[]-a-\d]` return the range, then the
> hyphen and the last item as members, as PCRE2 reads them. `[]-A]`, a range out of order, is
> refused, as before. `initial_close` is `true` where the `]` that opens the class is a plain member:
> `[]a]`, `[]-]`, `[]a-c]`. Releases up to `1.1.116` returned `[]-a]` with `initial_close: true` and
> the members `-` and `a`, and refused the five classes with a second hyphen.

> **Under `xx`, a class that the ignored blanks leave empty or out of order (ledger `REGEX-0141`,
> released in `1.1.117`).** `(?xx)[ ]` and `(?xx)[^ ]` are refused under both profiles, as PCRE2
> refuses them (its error 106, the class is not closed): the blank is ignored, so the `]` stands
> first in the class and is a member. `(?xx)[z - a]` is refused under both profiles too (error 108).
> Both profiles apply the option, so `relaxed` is no opt-out here. Releases up to `1.1.116` accepted
> the first two.

> **In a class nested in an extended class, a hyphen after a finished range is a member (ledger
> `REGEX-0156`, released in `1.1.117`).** `(?[[a-c-A]])` is accepted under the default profile, as
> PCRE2 compiles it: the range from `a` to `c`, the member `-` and the member `A`. So are
> `(?[[a-c-\d]])`, `(?[[0-9-/]])` and `(?[ [a-c-A] & [b-d-B] ])`. Releases up to `1.1.116` refused
> such a class under the default profile when the item after that hyphen was a character lower than
> the range's end, a class escape or a POSIX class: the grammar asked at every item of a nested
> class whether a range out of order starts there, and it asked it at the item that ends a range
> too. `relaxed` accepted these classes in every release, and a plain class was always read right.

## `posix_class`

```ebnf
@generate: generate_posix_class_check($3)
@semantic_value: {type: "posix", name: $3, negated: $2 != null}
posix_class    = "[:" posix_negation? posix_name ":]"
-> {type: "posix_class", name: $3, negated: $2}
```

Typed object. `negated` is `true` for `[[:^alpha:]]`, `[]` when no `^` was matched
(consumers map `[]` → `false`, the same convention as `quantifier.greediness`).

| Input | Value |
|---|---|
| `[[:alpha:]]` | `{"type": "posix_class", "name": "alpha", "negated": []}` |
| `[[:^digit:]]` | `{"type": "posix_class", "name": "digit", "negated": true}` |

### POSIX name validity — the `class_member_literal` guard

`posix_name` lists exactly the 14 valid POSIX names. A `[:name:]` token whose name is **not** one
of them is a compile error in PCRE2 (err 130, *"unknown POSIX class name"*), not a set of literal
characters. Since **`REGEX-0101`** (release `1.1.91`, `REGEX-PCRE2-FIDELITY.4.6`) the grammar owns
this rule — previously it lived only in an out-of-band validator, so the grammar alone wrongly
accepted `[[:foo:]]` (as the literals `[`, `:`, `f`, `o`, `o`, `:`).

The mechanism is a guard on the class-member `[` literal:

```ebnf
class_member_literal         = !( "[" class_posix_token_tail ) !class_bracket_token class_literal         -> $3
class_member_literal_nocaret = !( "[" class_posix_token_tail ) !class_bracket_token class_literal_nocaret -> $3
```

A `[` that opens a `[:…:]` token can no longer be a literal. What a token is, is decided by
`class_posix_token_tail` (shown with the collating tokens above): PCRE2's own scan. For a **valid** name
`posix_class` wins the longest-match tournament (so the guard is inert); for an **invalid** name
`posix_class` fails *and* the `[` literal is blocked, so the class cannot close and the pattern is
rejected at the grammar layer (`E_PARSE_FAILURE` — match on the code, never the message). The value
is the same bare-string char as `class_literal`, so accepted-class ASTs are byte-identical.

| Input | Verdict (PGEN = PCRE2 10.47) | Why |
|---|---|---|
| `[[:alpha:]]`, `[[:^alpha:]]`, `[[:alnum:][:digit:]]` | ACCEPT | valid name(s) → `posix_class` |
| `[[:foo:]]`, `[a[:<:]]`, `[[::]]`, `[x[:foo:]y]`, `[^[:foo:]]` | REJECT | unknown / empty name → err 130 |
| `[[:foo]`, `[[:]]`, `([[:]+)`, `[a:foo:]` | ACCEPT | no `:]` terminator → `[:` is literal |
| `[\Q[:foo:]\E]` | ACCEPT | quoted inside `\Q…\E` → literal |
| `[[:<:]]`, `[[:>:]]` | ACCEPT | word-boundary anchor aliases (matched before `char_class`) |

#### The token's boundary is PCRE2's (release `1.1.108`, ledger `REGEX-0117`)

Through release `1.1.107` the guard scanned to the first `:]` across anything. PCRE2 stops
earlier: its scan ends with "no token" at an unescaped `]` and at a nested `[:`. So PCRE2 compiled
patterns that this parser refused. Since `1.1.108` the guard uses PCRE2's scan, under both
profiles:

| Input | Verdict (PGEN = PCRE2) | How PCRE2 reads it |
|---|---|---|
| `[x[:foo]bar:]y]` | ACCEPT (refused through `1.1.107`) | the scan stops at the `]` after `foo`: the class is `[x[:foo]`, then literals |
| `[:a[:abc]b:]` | ACCEPT (refused through `1.1.107`) | the class `[:a[:abc]`, then the literals `b:]` |
| `[[:\\](?'abc')[a:]` | ACCEPT (refused through `1.1.107`) | `\\` is skipped as a pair, the `]` ends the scan: the class `[[:\\]`, a group, a class |
| `[[:al[:alpha:]]` | ACCEPT (refused through `1.1.107`) | a nested `[:` supersedes the outer one: `[`, `:`, `a`, `l` and the class `alpha` |
| `[a[:]b:]` | ACCEPT (refused through `1.1.107`) | `]` right after `[:`: no token |
| `[[:a\]b:]]` | REJECT | `\]` is skipped, `:]` is found: a token named `a\]b`, error 130 |
| `[[:al[:pha:]]` | REJECT | the outer `[:` is no token, the inner one is, and `pha` is no class name: error 130 |

### A POSIX token where a class would open — error 112

`[:x:]` with nothing around it looks like a POSIX class and is not inside a class. PCRE2 refuses
it: error 112, "POSIX named classes are supported only within a class". Through release `1.1.107`
this parser read it as a class with the members `:`, `x`, `:`. Since `1.1.108` (ledger
`REGEX-0118`) the **default profile refuses it**, as PCRE2 does: `[:x:]`, `[:alpha:]`, `[:a-z:]`,
`a[:x:]b`. The rule is the same scan: the opening `[` followed at once by a `:…:]` token.

This narrows what the default profile accepts, so the **`relaxed` profile keeps the old reading**,
with the same tree as before. The third alternative of `char_class` refuses a `[` that a token
follows; the fourth reads the class exactly there, and passes under `relaxed` alone:

```ebnf
               | "[" &class_posix_token_tail &class_open_posix_kept class_body_nonempty_nocaret "]"  -> {type: "atom", kind: "char_class", negated: [], initial_close: [], body: $4}

@profiles: ["relaxed"]
class_open_posix_kept = ":" -> true
```

`&class_posix_token_tail` asks "does a token follow?"; `&class_open_posix_kept` asks "is this the
`relaxed` profile?" (it reads the `:` the scan has just proved, and it exists under `relaxed`
alone). Neither consumes anything. The class body is then read as in the third alternative, so the
tree is the one of `1.1.107`.

| Input | Default profile (= PCRE2) | `relaxed` |
|---|---|---|
| `[:x:]`, `[:alpha:]`, `[:a-z:]`, `a[:x:]b` | REJECT (error 112) | ACCEPT, a class of the literal members |
| `[:x]`, `[x:]`, `[^:x:]`, `[]:x:]` | ACCEPT | ACCEPT: no token right after the opening `[` |
| `[:a[:abc]b:]` | ACCEPT | ACCEPT: the scan says "no token" (a nested `[:`) |

Four details of the grammar are worth knowing if you write a profile-gated rule yourself. Each
was learned from a form of this rule that failed a measurement.

- **The profile choice cannot sit inside a negative lookahead.** The engine evaluates `!rule` with
  profile gates off, so that a narrower profile never accepts more; a guard whose rule is gated to
  one profile stays in force under the other. A positive lookahead keeps the gate: `&rule` fails
  where `rule` is gated away.
- **A gated rule should reference nothing it does not own.** A rule gated to a profile is outside
  the generator's fast path, and it takes each rule it references with it. A form whose gated rule
  parsed the class body made every pattern that holds a class 12.8 % slower; a form whose gated
  rule referenced only the token scan, 6.5 %. Here the gated rule reads one character.
- **A rule read in lookaheads only is certified by proof.** The generator cannot aim a class body at
  a lookahead, so a `relaxed`-only rule on the parsing path stayed unknown to the certificate.
  `class_open_posix_kept` is read inside `&` only, as `class_posix_token_tail` and
  `class_bracket_token` are, and the certificate proves it.
- **Order the lookaheads by cost.** In the fourth alternative the scan stands before the gated
  rule. Nearly every class has no token after its `[`, so the alternative fails on the scan and the
  gated rule is not entered.

The oracle gate holds this opt-out: the pattern's cell is listed in
`rust/test_data/grammar_quality/regex_pcre2_relaxed_optouts_v0.tsv`, and the gate checks on every
run that PCRE2 refuses it, the default profile refuses it, and `relaxed` accepts it.

### Escape validity inside a class — the escape-in-class guards

Inside a character class PCRE2 forbids the anchor / assertion / special escapes
`\A \B \C \G \K \R \X \Z \z`, and allows `\N` only in its braced named-codepoint form `\N{…}`
(bare `\N` is invalid). Since **`REGEX-0102`** (release `1.1.92`, `REGEX-PCRE2-FIDELITY.4.4`) the
grammar owns this rule — previously it lived only in the out-of-band validator, so the grammar alone
wrongly accepted `[\B]`, `[\C]`, and even `[\A-x]` (via the range path). Three edits close the three
reach paths:

1. Both `class_simple_escape` variants carry the guards
   `!"A" !"B" !"C" !"G" !"K" !"R" !"X" !"Z" !"z" !( "N" !"{" )` — the only conditional one,
   `!( "N" !"{" )`, rejects a bare `\N` while a following `{` keeps `\N{…}` a valid member.
2. `single_byte_escape` (`\C`) is dropped from the class-context `class_escape_unit` (it stays valid
   in the pattern body via `escape_unit`).
3. `A`, `G`, `z` are dropped from `class_range_literal_escape_letter_strict` — they were reachable as
   a range *endpoint* (`[\A-x]`, `[\z-\x{FFFF}]`), which the member-side guards do not cover.
4. `V`, `v` are dropped from `class_range_literal_escape_letter_strict` (`.4.5.a.1`, `REGEX-0106`) — the
   vertical-whitespace shorthands are NONLITERAL (like `\h`/`\H`), so PCRE2 rejects them as a range
   *endpoint* (err 150) even though they are valid class *members*. They stay valid members via
   `class_simple_escape`; removing the range endpoint (paired with the validator's `is_nonliteral_class_escape`
   gaining `v`/`V`) makes `\v`/`\V` behave byte-identically to `\h`/`\H`.

| Input | Verdict (PGEN = PCRE2 10.47) | Why |
|---|---|---|
| `[\B]`, `[\K]`, `[\C]`, `a[\NB]c`, `[\A-x]`, `[a-\B]`, `[\z-\x{FFFF}]` | REJECT | escape invalid as a class member (err 137/108) |
| `[\v-x]`, `[\V-x]`, `[a-\v]` | REJECT | vertical-whitespace shorthand is a NONLITERAL range endpoint (err 150) |
| `[\d]`, `[\w]`, `[\s]`, `[\b]` (backspace), `[\n]`, `[\a]`, `[\e]`, `[\v]`, `[\V]` | ACCEPT | legal class shorthand / c-escape (member) |
| `[\N{U+00E9}]`, `[\pL]`, `[\x41]`, `[\x0b-\x0c]`, `[\g]`, `[\j]`, `[\k]` | ACCEPT | braced `\N{…}` / property / hex range / literal-transport letter |
| `[\I-x]`, `[\a-x]`; body `\B`, `\K`, `\A`, `\z` (outside a class) | ACCEPT | valid literal range / valid pattern-body anchor |

Behavior-neutral: every accept/reject verdict is byte-identical to `1.1.91` (validator rejected these
before, the grammar rejects them now — only the message moved). `\N{…}` and all lowercase / non-reject
letters (`\g`, `\j`, `\k`, `\r`, …) stay literal-transport members, so accepted-class ASTs are
unchanged.

## `class_range`

```ebnf
class_range    = class_atom class_zero_width* "-" class_zero_width* class_atom   -> {type: "class_range", start: $1, end: $5}
```

Typed object; the two zero-width slots (PCRE2 `\E`/`\Q\E` markers around the dash, e.g.
`[a\E-z]`) are dropped from the typed shape. `start`/`end` are the typed `class_atom` values.

| Input | Value |
|---|---|
| `[a-z]` | `{"type": "class_range", "start": "a", "end": "z"}` |
| `[\Qa\E-\Qz\E]` | `{"type": "class_range", "start": {"type": "class_quoted_range_atom", "char": "a"}, "end": {…"z"}}` |
| `[a\E-z]` | `{"type": "class_range", "start": "a", "end": "z"}` (the stray `\E` dropped) |

## `class_atom`

```ebnf
class_atom     = quoted_class_range_atom | class_range_escape | class_literal
```

Range endpoints. Each branch emits its own typed value (see below / the escape subtree).

## `class_literal` / `class_literal_nocaret`

```ebnf
class_literal = letter | digit | class_whitespace | class_safe_special | unicode_char | raw_control_char
class_literal_nocaret = letter | digit | class_whitespace | class_safe_special_nocaret | unicode_char | raw_control_char
```

One member character; the value is the 1-char string. The `_nocaret` variant excludes `^`
(see `class_item_visible_nocaret`).

## `class_escape`

```ebnf
class_escape   = "\\" class_escape_unit -> $2
```

Transparent passthrough — emits the matched escape-unit's typed object (see
[Escape Subtree](rules-escape.md)). Class context admits `\<digit>` octal forms (`[\8]`) and,
since `1.1.84`, **excludes `\Q` and `\E`** from the shorthand catch-alls in *both* profiles —
those two are always the quote-opener / quote-end marker (`[\Q]` rejects as an unterminated
class; a lone `\E` is the zero-width `stray_class_end_quote`).

## `quoted_class_literal` / `quoted_class_literal_nonempty`

```ebnf
quoted_class_literal = "\\Q" quoted_class_literal_char* "\\E"        -> {type: "class_quoted_literal", body: $2}
quoted_class_literal_nonempty = "\\Q" quoted_class_literal_char+ "\\E"        -> {type: "class_quoted_literal", body: $2}
```

The in-class quoted run. Both emit the same typed shape; the `_nonempty` variant (≥1 char)
fills the visible-member slot, while the possibly-empty form remains available after the
first visible member (`[a\Q\E]` → `body: ["a", {"type": "class_quoted_literal", "body": []}]`).

| Input | Value |
|---|---|
| `[\Qa\E]` | `{"type": "class_quoted_literal", "body": ["a"]}` |
| `[ab\Q^$.\E]` | `["a", "b", {"type": "class_quoted_literal", "body": ["^", "$", "."]}]` (body) |

## `quoted_class_range_atom`

```ebnf
quoted_class_range_atom = "\\Q" quoted_single_char "\\E"      -> {type: "class_quoted_range_atom", char: $2}
```

A single-character `\Q<char>\E` as a range endpoint (`[\Qa\E-\Qz\E]`).

## `stray_class_end_quote`

```ebnf
stray_class_end_quote = "\\E"
```

A bare `\E` inside a class — PCRE2-invisible (zero-width). As a *body* item it emits the
string `"\\E"`; in the opening slots (`class_negated_open`, the alt-1 invisible prefix) it is
consumed and dropped. It never counts toward class non-emptiness.

## `empty_quoted_class_literal`

```ebnf
empty_quoted_class_literal = "\\Q" "\\E"   -> {type: "class_quoted_literal", body: []}
```

The empty `\Q\E` — also PCRE2-invisible. Typed like `quoted_class_literal` with an empty
`body`, so a `\Q\E` routed through `class_zero_width` is byte-identical to one routed through
`class_item`.

## `class_zero_width`

```ebnf
class_zero_width = stray_class_end_quote | empty_quoted_class_literal | class_xx_blank
```

The two invisible forms, used by the opening slots, the visible-body prefixes, and the
`class_range` dash surroundings.

## `class_safe_special` / `class_safe_special_nocaret`

```ebnf
class_safe_special = '[' | '!' | '@' | '#' | '$' | '%' | '^' | '&' | '*' | '(' | ')' | '-' | '+' | '=' | '{' | '}' | '|' | ':' | ';' | '"' | "'" | '<' | '>' | ',' | '.' | '?' | '/' | '`' | '~' | '_'
class_safe_special_nocaret = '[' | '!' | '@' | '#' | '$' | '%' | '&' | '*' | '(' | ')' | '-' | '+' | '=' | '{' | '}' | '|' | ':' | ';' | '"' | "'" | '<' | '>' | ',' | '.' | '?' | '/' | '`' | '~' | '_'
```

ASCII punctuation that is a literal member inside a class without escaping (note: **no
backslash** — escapes go through `class_escape`). The `_nocaret` variant is the same set
minus `^`, used only for the first-visible slot of a non-negated class.

## `class_range_escape`

```ebnf
class_range_escape = "\\" class_range_escape_unit                     -> $2
```

Transparent passthrough for escapes acting as range endpoints.

## `class_range_escape_unit`

```ebnf
class_range_escape_unit = hex_escape
                        | hex_escape_braced
                        | unicode_escape
                        | octal_escape
                        | octal_escape_braced
                        | control_escape
                        | codepoint_escape
                        | class_range_letter_escape   # \a \b \e \f \n \r \t, since release 1.1.121
                        | class_range_simple_escape
```

The restricted escape set valid as a range endpoint; the matched unit's typed object surfaces
through the `class_range_escape` passthrough.

## `class_range_simple_escape`, `class_range_any_char_no_orphan_quote_end`, `class_range_literal_escape_letter`

Inner sub-rules controlling which escaped letters can act as class-range endpoints (the
strict variant already excludes `E`/`Q`, the six `.3.1` PCRE2-unsupported letters, `A`/`G`/`z`
(`.4.4`), and `V`/`v` (`.4.5.a.1` — the nonliteral vertical-whitespace shorthands); the
`relaxed` profile re-admits the six `.3.1` letters only). Consumers rarely walk these — the outer
`class_range_escape` passthrough is the shape that surfaces.

> **A letter escape at an end of a range is typed (release `1.1.121`, ledger `REGEX-0136`).** `\a \b \e \f \n \r \t`
> name control characters, so `[\t-z]` is not `[t-z]`. The endpoint is the node that the same escape has as a member:
>
> | Pattern | `class_range` node |
> |---|---|
> | `[t-z]` | `{"type":"class_range","start":"t","end":"z"}` |
> | `[\t-z]` | `{"type":"class_range","start":{"type":"escape","kind":"shorthand","char":"t"},"end":"z"}` |
> | `[\n-\r]` | `{"type":"class_range","start":{…"char":"n"},"end":{…"char":"r"}}` |
>
> `\b` is the backspace here, as everywhere in a class. An escaped character that stands for itself stays a text:
> `[\!-a]` starts at `"!"`. Until release `1.1.120` the endpoint was the bare letter under both profiles, and nothing
> in the tree told `[\t-z]` from `[t-z]`.
>
> **A range from an escaped whitespace character (release `1.1.115`, ledger `REGEX-0135`).** Through release
> `1.1.114` a range whose start or end is a backslash before a whitespace character was refused when its other end
> was a character or an escape the order check reads (`[\ -a]`, `[\ -\ ]`, `[\t-\ ]`, `[\ -~]`), where PCRE2
> compiles each: the order check (`descending_class_range`) received that endpoint as a lone backslash, could not
> compare it, and a check with no answer let the refusing rule match. Such an endpoint is no longer one the order
> check reads (`!whitespace` in the last alternative of `class_range_decodable_escape`), and the range is accepted
> with the whitespace character as its `start` or `end`: `[\ -a]` returns the node of `[ -a]`.
>
> **A range out of order whose end is a blank written bare (ledger `REGEX-0137`, released in `1.1.117`).**
> `[!- ]`, `[~- ]`, `[a- ]` and `[b-␉]` (`␉` is a tab) are refused under the default profile since release
> `1.1.117`, as PCRE2 refuses them with its error 108; `relaxed` keeps each with its tree of `1.1.116`. Releases up
> to `1.1.116` accepted the bare spelling where the blank stood directly before the class's `]`, and refused the
> spelling after a backslash (`[a-\ ]`, `[!-\ ]`, `[\ -\t]`, `[\x21-\ ]`), which the grammar reads since release
> `1.1.115`. `[a- b]`, where a member follows the blank, was refused already. Under `(?xx)`, where PCRE2 ignores
> the blank, `(?xx)[b- ]` stays accepted and returns the members `b` and `-`: the tree of `(?xx)[b-]`.
> In release `1.1.115` alone two places were an exception to the refusal of the escaped spelling: a class that follows
> an escaped parenthesis and a question mark (`\(?[a-\ ]`), and a class nested in an extended class with a blank
> before the hyphen (`(?[[a - \ ]])`). Release `1.1.116` refuses both again, as `1.1.114` did; under `relaxed` the
> nested class is accepted, by that profile's own reading of a blank.

## `posix_negation`, `posix_name`, `letter_no_upper_e`

Inner POSIX sub-rules (`posix_negation -> true`; `posix_name` emits the matched name string).
`letter_no_upper_e` is the quoted-run letter set excluding `E` (so `\E` always terminates a
quoted run).
