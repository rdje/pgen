# Escape Subtree

PCRE2 escape sequences (`\d`, `\w`, `\xFF`, `\u{1F}`, `\o{777}`, `\cA`, `\p{Lu}`, etc.). **The whole subtree is annotated** (slices 14–17): every escape form emits a flat typed `{type: "escape", kind: ..., ...}` object — one field read per payload, no chain walking.

## `escape`

```ebnf
@type: "context_sensitive_escape_sequence"
escape = "\\" escape_unit
```

**Transparent** (`-> $2`): the matched `escape_unit` branch's typed object IS the output — the wrapper adds nothing. (The `@type`/`@description`/`@effect`/etc. are semantic annotations, not return annotations.)

## `escape_unit`

```ebnf
escape_unit = single_byte_escape
            | hex_escape
            | unicode_escape
            | octal_escape
            | control_escape
            | property_escape
            | codepoint_escape
            | simple_escape
```

8-way Or; the Or itself carries no annotation — each branch emits its own typed object.

### Branches and shapes (all live-verified)

| Branch | Form | Example | Emitted object |
|---|---|---|---|
| 0 (`single_byte_escape`) | `\C` | `\C` | `{"type":"escape","kind":"single_byte"}` |
| 1 (`hex_escape`) | `\xFF`, `\x{FFFF}` | `\xFF` | `{"type":"escape","kind":"hex","digits":"FF"}` |
| 2 (`unicode_escape`, `relaxed` only) | `\u{FFFF}` | `\u{1F}` | `{"type":"escape","kind":"unicode","digits":"1F"}` |
| 3 (`octal_escape`) | `\o{777}`, `\377` | `\o{101}` | `{"type":"escape","kind":"octal","digits":"101"}` |
| 4 (`control_escape`) | `\cA` | `\cA` | `{"type":"escape","kind":"control","char":"A"}` |
| 5 (`property_escape`) | `\p{Lu}`, `\P{Lu}`, `\pL`, `\PL` | `\pL` | `{"type":"escape","kind":"property","name":"L","negated":false}` |
| 6 (`codepoint_escape`, default profile only, since `1.1.113`) | `\N{U+hex}` | `\N{U+41}` | `{"type":"escape","kind":"codepoint","digits":"41"}` |
| 7 (`simple_escape`) | `\<char>` (catch-all) | `\d`, `\.`, `\\` | `{"type":"escape","kind":"shorthand","char":"d"}` |

The branches are tried in order; `simple_escape` is the catch-all that matches any unrecognized `\<char>` escape. **Profile note (REGEX-PCRE2-FIDELITY.3.1):** branch 2 (`unicode_escape`, `\u{…}`) is `@profiles: ["relaxed"]` — active only under the `relaxed` profile; branch 6 (`simple_escape`)'s letter component carries the strict/relaxed split. In the default (`pcre2`) profile the six PCRE2-unsupported escape letters `\i \F \l \L \u \U` are rejected. See [Profiles — strict default vs `relaxed`](#profiles--strict-default-vs-relaxed). **Anchor note (REGEX-PCRE2-FIDELITY.3.13, release 1.1.82):** the 7 escape-anchor spellings `\A \Z \z \b \B \G \K` are NOT reachable through `simple_escape` at the pattern level in either profile — they are anchors, owned by the `anchor` rule (their own non-quantifiable `piece` branch), which is how `\b*`-style quantified escape-anchors reject PCRE2-faithfully (err 109).

## `single_byte_escape`

```ebnf
single_byte_escape = "C"
```

PCRE2's `\C` — match one code unit. `Terminal("C")`.

> **Pattern-body only (REGEX-PCRE2-FIDELITY.4.4, release 1.1.92).** `single_byte_escape` is reachable
> from `escape_unit` (the pattern body) but **not** from `class_escape_unit` — PCRE2 forbids `\C`
> inside a character class, so `[\C]` hard-REJECTS at the grammar layer (together with the
> escape-in-class guards on `class_simple_escape_*` and the `A`/`G`/`z` drop from the class-range
> escape letters; see the Character Class chapter → *Escape validity inside a class*). This migrated
> the escape-in-class rejects (`\A \B \C \G \K \N`-unbraced `\R \X \Z \z`) out of the out-of-band
> validator into the EBNF — behavior-neutral, `E_PARSE_FAILURE` unchanged.

## `simple_escape`

```ebnf
simple_escape  = !"o{" !"x{" !"p" !"P" !"k" simple_escape_tail
simple_escape_tail = simple_escape_letter | whitespace | special_char | unicode_char | raw_control_char
simple_escape_letter = simple_escape_letter_strict | simple_escape_letter_relaxed
```

The catch-all single-char escape. Emits the typed shorthand object `{type: "escape", kind: "shorthand", char: <char>}` (positional ref `char: $6`) — the character that follows the backslash.

> **A backslash before an underscore (release `1.1.115`, ledger `REGEX-0134`).** `special_char`, the punctuation a
> backslash may precede, holds the 32 ASCII punctuation characters. Through release `1.1.114` it held 31: the
> underscore was missing, so `\_`, `[\_]` and `[\_-a]` were refused under both profiles and `\c_` under the default
> profile, where PCRE2 compiles each: "it is always safe to precede a non-alphanumeric with backslash to specify
> that it stands for itself" (`pcre2pattern`, *Backslash*). `\_` returns
> `{"type":"escape","kind":"shorthand","char":"_"}`, as every punctuation escape does. Under the default profile
> `\c_` is a control escape; `relaxed` reads it as it did (the escape of `c`, then an underscore), by a guard on
> `control_escape_char_relaxed`.

> **`\k` note (REGEX-PCRE2-FIDELITY.4.2, release 1.1.93):** lowercase `k` is excluded from the
> catch-all (the `!"k"` guard + its drop from `simple_escape_letter_strict`) — `\k` is ALWAYS a
> named-backreference introducer (owned by `backreference`'s `\k<…>`/`\k'…'`/`\k{…}` branches,
> see [Named backreferences](rules-misc.md)), never a bare shorthand. A malformed `\k`
> (`\k`/`\kabc` err 169, empty `\k''`/`\k<>`/`\k{}` err 162 in PCRE2) now hard-REJECTs at the
> grammar layer — the exact `\p`/`\P` precedent from `.4.1`.

For `\d`: the inner shape is `{type:"escape",kind:"shorthand",char:"d"}` — the standard PCRE2 metacharacter is just text from the parser's perspective; semantic interpretation (`\d` = digit-class) is downstream.

**Since release 1.1.82 (REGEX-PCRE2-FIDELITY.3.13)** the letter component is a **positive enumeration** instead of negative-lookahead guards over `any_char` (the stimuli generator is lookahead-blind, so guard-based exclusions were invisible to generation; a positive set is generation-faithful). Same accepted set per profile as before, minus the 7 escape-anchor letters (see below):

- `simple_escape_letter_strict` (always active): 19 letters since release `1.1.112` (`REGEX-0126`): `C D H R S V W X a d e f h n r s t v w`. `N` has rules of its own (`simple_escape_letter_n`, a third alternative of `simple_escape_letter`): the shorthand unless a `{` follows that opens no quantifier (`\N{name}` is PCRE2's error 137; `\N{U+hex}` is kept, being valid in UTF mode), and under `relaxed` the shorthand whatever follows. It stands apart so that the two lists of letters begin with different letters: the generated parser then chooses between them on the first byte. The ten letters PCRE2 refuses after a backslash (`j m q y I J M O T Y`, its error 103) left it, and so did `c`, `o` and `x`, which are escapes in their forms alone (`\cA`, `\o{101}`, `\x41`; a bare one is error 102, 155 or 178). Before that: 33 letters since release `1.1.111`, when `g` left it (a `\g` that is no reference is PCRE2's error 157, 219 or 142; `REGEX-0124`) — every ASCII letter EXCEPT the 7 escape-anchor spellings `A B G K Z b z` (those are anchors, never shorthand escapes — REGEX-PCRE2-FIDELITY.3.13), the six PCRE2-unsupported letters `F L U i l u` (REGEX-PCRE2-FIDELITY.3.1), the uppercase `E` (a stray `\E` is a PCRE2 zero-width end-of-quote, re-homed to `stray_end_quote_escape` / the `zero_width` piece — REGEX-PCRE2-FIDELITY.3.19, release 1.1.86), the uppercase `Q` (uppercase `\Q` is a QUOTE-OPENER, never a bare shorthand — PCRE2 quotes `\Q…\E` or `\Q…` to end-of-pattern as literal; re-homed to `quoted_literal` / `unterminated_quoted_literal` / `empty_quoted_literal` — REGEX-PCRE2-FIDELITY.3.23, release 1.1.89), and the two Unicode-property introducers `P p` (`\p`/`\P` are ALWAYS property escapes owned by `property_escape`, never bare shorthands — a bare non-category / at-EOF form like `\pA`/`\P_`/`\p` now REJECTS at the grammar layer; REGEX-PCRE2-FIDELITY.4.1, release 1.1.90). The LOWERCASE `\e` (ESC) and `\q` stay shorthands. See the [piece chapter's `zero_width`](rules-piece.md#zero_width--the-transparent-stray-e-and-empty-qe) section, the [`quoted_literal`](rules-atom.md#quoted_literal) atom, and the [`property_escape`](#property_escape) rule below.
- `simple_escape_letter_relaxed` (`@profiles: ["relaxed"]`): re-admits `\i \F \l \L \u \U`, since release `1.1.111` `\g`, and since release `1.1.112` the ten letters, `c`, `o` and `x`. The anchor letters, `E`/`Q`, and the property introducers `p`/`P` stay excluded in BOTH profiles.
- Digits are excluded positively (no `digit` alternative — the PGEN-RGX-0087 rule: `\<digit>` is always backref/octal/error, never shorthand); the `\o{`/`\x{` brace-form leads remain **2-char** negative lookaheads (`o`/`x` ARE shorthand letters, so only the `{`-braced octal/hex forms need excluding — a "not followed by `{`" condition has no positive spelling), while `\p`/`\P` are **whole-letter** negative lookaheads (`!"p"`/`!"P"`, REGEX-PCRE2-FIDELITY.4.1 — never shorthand letters at all).

## Profiles — strict default vs `relaxed`

**REGEX-PCRE2-FIDELITY.3.1.** PGEN's regex parser is **PCRE2-faithful by default**. The six escape letters PCRE2 does not support — `\i \F \l \L \u \U` (and the braced `\u{…}` form) — are **rejected in the default (`pcre2`) profile** and re-admitted only under the opt-out **`relaxed`** profile. This rule lives entirely in the grammar (the EBNF is the single source of truth); it was previously enforced by an out-of-band host validator.

Three escape catch-alls carry the strict/relaxed split so the six letters are rejected in **every** context (PCRE2 rejects them in all three — verified against `pcre2test` 10.47):

| Context | Rule | Default (`pcre2`) | `relaxed` |
|---|---|---|---|
| atom (`\u`) | `simple_escape` | REJECT | accept (`{kind:"shorthand",char}`) |
| atom (`\g` that is no reference, since `1.1.111`) | `simple_escape` | REJECT | accept (`{kind:"shorthand",char:"g"}`) |
| char class (`[\u]`) | `class_simple_escape` | REJECT | accept |
| class range bound (`[\u-\x7f]`) | `class_range_literal_escape_letter` | REJECT | accept |
| braced (`\u{41}`) | `unicode_escape` | REJECT | accept (`{kind:"unicode",digits}`) |

Selecting the profile:

```bash
# default — strict PCRE2: \u rejected
ast_pipeline grammars/regex.ebnf --generate-stimuli ...
parseability_probe --parse regex pattern.re

# relaxed opt-out: \u / \u{41} / \i / \F / \l / \L / \U accepted
parseability_probe --parse regex pattern.re --profile relaxed
```

> **Where the default is declared (DEFAULT-PROFILE.2, 2026-07-07).** The "unspecified profile =
> strict `pcre2`" resolution is declared **in the grammar** — `grammars/regex.ebnf` carries the
> grammar-level `@default_profile: pcre2` directive, and the generated parser embeds it (a
> `DEFAULT_GRAMMAR_PROFILE` constant; the constructor starts on it, and `set_grammar_profile(None)`
> restores it). Observable behavior is unchanged from the prior engine-side default; it is now
> grammar-declared rather than engine-hard-coded, per the EBNF-single-source-of-truth doctrine.

> **Downstream note (RGX):** the stable `pgen::embedding_api` host surface currently exposes only the strict `regex_default` profile, so embedded consumers get PCRE2-faithful default behavior. A rejected `\u` (etc.) surfaces as diagnostic code `E_PARSE_FAILURE` with a machine-localizable location — match on the **code**, not the message text. Selecting `relaxed` through the embedding API is a planned follow-on.

> **Scope.** This covers exactly the six letters above. PCRE2 also rejects other unrecognized `\<letter>` escapes (e.g. `\I`, `\J`) that the default profile still accepts — the full recognized-escape whitelist is tracked separately (REGEX-PCRE2-FIDELITY.3.11).

## `hex_escape`

```ebnf
hex_escape        = "x" hex_escape_short_payload
hex_escape_braced = "x{" brace_ws? hex_braced_value brace_ws? "}"
```

Two rules since release `1.1.118`, one for each syntactic form (two alternatives of one rule
before). Both emit the SAME typed object with the digit string joined:

```json
{ "type": "escape", "kind": "hex", "digits": <hex-digit-string> }
```

Live-verified: `\xF` → `digits:"F"`; `\xFF` → `digits:"FF"`; `\x{1F}` →
`digits:"1F"` (the braced form's whitespace and delimiters are folded away).
Consumers parse `digits` as a hex integer; the source spelling (short vs braced) is
not preserved.

**The value of a braced escape has a bound** (release `1.1.118`, ledgers `REGEX-0129` and
`REGEX-0162`; the same for `\o{…}`):

| Text | PCRE2 | Default profile |
|---|---|---|
| `\x{10ffff}`, `\x{0000000000041}` | a character; leading zeros are free | ACCEPT |
| `\x{110000}`, `\x{d800}`, `\x{ffffffff}` | no Unicode scalar value: a 16-bit or a 32-bit library compiles it without UTF | ACCEPT |
| `(*UTF)\x{110000}`, `(*UTF)\x{d800}`, `(*UTF)[\x{d800}]` | errors 134 and 173 in every library | REJECT: the pattern's own text states UTF |
| `\x{100000000}`, `\o{40000000000}` | error 134: wider than 32 bits | REJECT |

`(*UTF8)`, `(*UTF16)` and `(*UTF32)` count as `(*UTF)` does. The parser does not see an option set
from outside the pattern: a caller that compiles in UTF mode checks the value itself. `relaxed`
reads any run of digits, as before, except that a value wider than 32 bits is refused in a class.

## `unicode_escape`

```ebnf
@profiles: ["relaxed"]
unicode_escape = "u{" hex_digits "}"
```

Typed object `{type: "escape", kind: "unicode", digits: <hex_digits>}`.

**Profile-gated (REGEX-PCRE2-FIDELITY.3.1):** `\u{…}` is PCRE2-unsupported in the default (`pcre2`) profile (`pcre2test` 10.47 → error 137; only `PCRE2_ALT_BSUX` gives it meaning), so `unicode_escape` is tagged `@profiles: ["relaxed"]` and is **only active under the `relaxed` profile**. In the default profile it backtracks, and `\u{41}` is rejected (the strict `simple_escape` excludes `\u`, so the whole pattern fails to parse). Under `relaxed`, `\u{1F600}` yields `{type:"escape",kind:"unicode",digits:"1F600"}`.

## `codepoint_escape`

```ebnf
codepoint_escape_form = "N{" brace_ws? "U+" codepoint_scalar brace_ws? "}"
@profiles: ["pcre2"]
codepoint_escape      = codepoint_escape_form
```

Typed object `{type: "escape", kind: "codepoint", digits: <codepoint_scalar>}`: the character whose code point is the hex number `digits`. Since release `1.1.113` (ledger `REGEX-0128`).

PCRE2 reads `\N{U+hex}` in UTF mode alone and refuses it outside (its error 193). The grammar does not know the mode, so it reads the form; a host that compiles outside UTF mode refuses the node. What the grammar does know is that the pattern now needs UTF mode: since release `1.1.121` (ledger `REGEX-0181`) a value that UTF mode refuses, a surrogate or anything above `10FFFF`, cannot stand in the same pattern. `\N{U+41}\x{110000}` is refused in either order, and so is `\N{U+41}\x{D800}`; a group name with a character outside ASCII asks for UTF mode as well, so `(?<nä>\x{110000})` is refused too; `\x{110000}` alone stays accepted, because the 32-bit library compiles it without UTF. A blank or a tab may stand after `{` and before `}`, never after `U+`. `digits` is the hex text as written, leading zeros kept, blanks left out.

`codepoint_scalar` holds the value by the form of its digits, as `quant_bound_number` holds a quantifier's bound: at most `10FFFF`, and no surrogate (`D800` to `DFFF` have no alternative, so no text the rule can write is one). `\N{U+110000}` and `\N{U+D800}` are refused, as every PCRE2 library refuses them.

The same rule is read as a class member (`class_escape_unit`), as an endpoint of a range (`class_range_escape_unit`; the range is ordered by the code points, so `[\N{U+5A}-\N{U+41}]` is refused) and, through `class_escape`, in an extended class.

The shorthand `\N` is a different thing and keeps its rules (`simple_escape_letter_n`): any character but a newline, alone or with a quantifier (`\N{3}`). It no longer stands before `{U+`.

**Profile note.** The rule is tagged for the default profile. `relaxed` reads `\N{U+41}` as every release up to `1.1.112` did: the shorthand `\N`, then the braces' text as literal characters (and `U+` as `U` under a quantifier). That reading is kept for a consumer that needs time, and for nothing else.

## `octal_escape`

```ebnf
octal_escape        = octal_escape_short_payload
octal_escape_braced = "o{" brace_ws? octal_braced_value brace_ws? "}"
```

Two rules since release `1.1.118`, bare (1 to 3 digits) and braced (two alternatives of one rule
before). Both emit the SAME typed object with the digit string joined and leading zeros preserved:

```json
{ "type": "escape", "kind": "octal", "digits": <octal-digit-string> }
```

Live-verified: `\o{101}` → `digits:"101"`; `\0` → `digits:"0"`. (The digits
fold into the joined `digits` string — no per-char walking.) The braced value has the bound of
[`hex_escape`](#hex_escape)'s.

## `control_escape`

```ebnf
control_escape = "c" control_escape_char
control_escape_char = !unicode_char any_char      # the default profile
                    | any_char                    # relaxed
```

Since release `1.1.112` the character after `\c` is a character of ASCII under the default profile: PCRE2 refuses `\c` at the end of the pattern (error 102) and before a character outside ASCII (error 168). Since release `1.1.121` the character is a printing one, as PCRE2 asks: `\c` before a raw tab, line feed, vertical tab, form feed or carriage return is refused too (ledger `REGEX-0179`), and `\c ` with a space is accepted. `relaxed` reads any character, as before, and the object is the same under both. The two forms stand below the literal `c`, so an escape that is not `\c` is read as it was.

Typed object:

```json
{ "type": "escape", "kind": "control", "char": <char> }
```

Live-verified: `\cA` → `{"type":"escape","kind":"control","char":"A"}`.

## `property_escape`

```ebnf
property_escape = "p{" prop_name "}"
                | "P{" prop_name "}"
                | "p" short_prop_letter
                | "P" short_prop_letter
```

4 branches (braced vs short-form × lower vs upper `p`) — all four emit the SAME typed
object; the upper-case `P` surfaces as `negated: true`:

```json
{ "type": "escape", "kind": "property", "name": <string>, "negated": <bool> }
```

Live-verified: `\p{Lu}` → `{"kind":"property","name":"Lu","negated":false}`; `\pL` →
`name:"L"`; `\PN` → `{"name":"N","negated":true}`. `name` is the clean joined
property name (braced) or the single category letter (short form).

**The name between the braces is one PCRE2 knows** (since release `1.1.121`, ledger `REGEX-0151`). The default profile
refuses any other, as PCRE2 does with its error 147; the profile `relaxed` accepts any run of letters, digits, white space
and `_ : - = & ^`, as both did before. The tree holds the name as it was written, so a consumer compares it as the table says.

| Form | The names | Examples |
|---|---|---|
| bare | 45 general categories and the like (`Lu`, `L&`, `Any`, `Xan`, …), 106 properties, 344 scripts, long and short | `\p{Lu}`, `\p{Alphabetic}`, `\p{Greek}`, `\p{Grek}` |
| `sc`, `script`, `scx`, `scriptextensions`, then `:` or `=` | a script | `\p{sc:Greek}`, `\p{script=Grek}` |
| `bc`, `bidiclass`, then `:` or `=` | 23 bidirectional classes | `\p{bc:AL}` |
| `bidi` and the class as one word | the same 23 | `\p{bidiAL}`, `\p{bidi_AL}` |

Case, white space, `-` and `_` do not count, and one `^` in front negates: `\p{^ s-c : La_tin}` is `\p{^sc:Latin}`. PCRE2 has
no long names of the general categories and no key for them, so `\p{Letter}`, `\p{Uppercase_Letter}` and `\p{gc=Lu}`, which Perl
reads, are refused. The names are those of PCRE2 10.48 with Unicode 17.0 (`pcre2test -LP` and `-LS` print them, all but the one-word bidirectional classes). 10.47 lacks four of the scripts:
`Beria_Erfe`, `Sidetic`, `Tai_Yo` and `Tolong_Siki`.

**Bare short-form validity (REGEX-PCRE2-FIDELITY.4.1, release 1.1.90).** In PCRE2 a bare (un-braced) `\p`/`\P` MUST be one of the 14 one-letter general categories in [`short_prop_letter`](#short_prop_letter). `\p`/`\P` are ALWAYS property introducers — they are excluded from `simple_escape` (dropped from `simple_escape_letter_strict`; the `!"p"`/`!"P"` whole-letter lookaheads on `simple_escape` / `class_simple_escape`), so a bad-letter (`\pA`, `\P_`), at-EOF (`\p`, `\P`), or class-context (`[\pA]`) form has **no fully-consuming parse and hard-REJECTS** rather than decomposing into `\p` + a literal. This is grammar-owned (the acceptance rule migrated out of the out-of-band `regex_compile_validation.rs::find_invalid_property_escape` — the EBNF is now the single source of truth). Behavior-neutral for downstream: these forms were rejected by the validator before and by the grammar now.

## `short_prop_letter`

```ebnf
short_prop_letter = 'C' | 'L' | 'M' | 'N' | 'P' | 'S' | 'Z'
                  | 'c' | 'l' | 'm' | 'n' | 'p' | 's' | 'z'
```

14-way Or. `Terminal(<letter>)`.

## `prop_name`

```ebnf
prop_name       = prop_name_known          # the default profile: the table above
                | prop_name_any            # relaxed: any run of the characters
prop_name_known = prop_ignored* "^"? ( prop_word_bare
                                     | prop_key_script ( ":" | "=" ) prop_word_script
                                     | prop_key_bidi   ( ":" | "=" ) prop_word_bidi )
prop_name_any   = ( letter | digit | whitespace | '_' | ':' | '-' | '=' | '&' | '^' )+
```

`Terminal(<the name as written>)`. Each `prop_word_…` and `prop_key_…` is one run of characters that a composed question
compares with its list of names (`loosely(…) in […]`, the platform book's page on the semantic store).

## Walking a `\d+` example

Exact probe output for `\d+`:

```json
{
  "atom": { "type": "escape", "kind": "shorthand", "char": "d" },
  "quantifier": { "type": "quantifier", "min": 1, "max": null, "greediness": [] },
  "type": "piece"
}
```

Extraction is a single field read:

```rust
fn extract_shorthand_escape_char(atom: &Value) -> Option<&str> {
    let obj = atom.as_object()?;
    if obj.get("type")?.as_str()? != "escape" { return None; }
    if obj.get("kind")?.as_str()? != "shorthand" { return None; }
    obj.get("char")?.as_str()
}
```

## Walking a `\x{1F}` example

Exact probe output:

```json
{
  "atom": { "type": "escape", "kind": "hex", "digits": "1F" },
  "quantifier": [],
  "type": "piece"
}
```

`digits` is the clean joined hex string — `u32::from_str_radix(digits, 16)` recovers
the code point. The same one-object read applies to every escape kind (`octal`
digits, `control` char, `property` name/negated, `unicode` digits under `relaxed`).

## Historical note

In the pre-slice-14 era the escape subtree emitted raw shapes — the 2-element
`["\\", <escape_unit chain>]` with deeply-nested un-annotated wrappers that consumers
descended level by level. Those shapes no longer exist in any released artifact; every
escape form now emits the flat typed `{type: "escape", kind, ...}` objects documented
above (see the [Changelog Index](changelog-index.md) for the slice-by-slice record).
