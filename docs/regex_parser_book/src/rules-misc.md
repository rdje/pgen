# Anchors, Backreferences, and Misc

This chapter covers the remaining rule families that don't fit cleanly into the per-subtree chapters: callouts, conditionals, directive verbs, code blocks, comment groups, extended classes, and the auxiliary lexical helpers.

## `callout`

```ebnf
callout = "(?C" callout_arg? ")"
```

The PCRE2 callout construct `(?C...)`. **Typed** — the atom is:

```json
{ "type": "atom", "kind": "callout", "arg": <arg> }
```

where `arg` is `[]` for the bare `(?C)`, a typed integer for the numeric form, or a
`{"payload", "quote"}` object for the string forms (table below).

### `callout_arg`

```ebnf
callout_arg = callout_number | callout_string
```

2-way Or, folded into the parent's `arg` field. `callout_number` is the typed integer
(annotated). `callout_string` is one of 8 string-delimited forms.

### `callout_number` — the numeric argument, value-bounded to [0, 255]

```ebnf
@transform: str::parse::<usize>().unwrap_or(0)
callout_number      = callout_number_body
callout_number_body = "0"+ callout_number_core? | callout_number_core
callout_number_core = "25" ("0" | "1" | "2" | "3" | "4" | "5")
                    | "2" ("0" | "1" | "2" | "3" | "4") digit
                    | "1" digit digit
                    | nonzero_digit digit
                    | nonzero_digit
```

PCRE2 rejects a numeric callout whose **value** exceeds 255 (compile error 138), while
accepting arbitrary leading zeros — `(?C255)`, `(?C0255)`, and `(?C000000000255)` all
compile; `(?C256)` and `(?C0256)` do not (`pcre2test` 10.47). Since release 1.1.84's
follow-up (REGEX-PCRE2-FIDELITY.3.16) this bound is encoded **structurally in the
grammar**: the digit run must be leading zeros plus an optional nonzero-led core ≤ 255,
so an out-of-range run has no fully-consuming parse (the trailing `")"` fails) and the
stimuli generator can only emit in-range callout numbers by construction. Previously
the bound lived in the out-of-band compile-contract validator
(`find_invalid_numeric_callout`), invisible to generation.

The `@transform` applies to the rule's matched **span**, so the carrier stays the exact
typed integer the former `digits` branch produced: `(?C0255)` → `"arg": 255`. Rejection
for out-of-range forms is now an ordinary parse failure (`Parser did not consume full
input …`) rather than the validator's `numeric callout argument exceeds PCRE2 compile
limit 255` message — match on the error **code** (`E_PARSE_FAILURE`), not the text.

The same bound covers the condition-callout site `(?(?C255)(?=y)x|z)` — both callout
forms share `callout_arg`. String callout-args are not value-bounded (unchanged).

### `callout_string`

```ebnf
callout_string = callout_backtick_string
               | callout_single_string
               | callout_double_string
               | callout_caret_string
               | callout_percent_string
               | callout_hash_string
               | callout_dollar_string
               | callout_brace_string
```

8-way Or. Each variant uses a different delimiter pair: backtick, single quote, double quote, caret, percent, hash, dollar, brace.

Each string form emits `{"payload": <string>, "quote": <delimiter-name>}` — the
payload is the clean joined string, the quote names the delimiter. Live-verified:

| Source | Emitted atom |
|---|---|
| `(?C)` | `{"type":"atom","kind":"callout","arg":[]}` |
| `(?C12)` | `{"type":"atom","kind":"callout","arg":12}` |
| `(?C0255)` | `{"type":"atom","kind":"callout","arg":255}` (leading zeros fold into the typed value) |
| `(?C"str")` | `{"type":"atom","kind":"callout","arg":{"payload":"str","quote":"double"}}` |
| `(?C'x')` | `{"type":"atom","kind":"callout","arg":{"payload":"x","quote":"single"}}` |
| `` (?C`bt`) `` | `{"type":"atom","kind":"callout","arg":{"payload":"bt","quote":"backtick"}}` |
| `(?C^c^)` | `{"quote":"caret"}` · `(?C%p%)` → `"percent"` · `(?C#h#)` → `"hash"` · `(?C$d$)` → `"dollar"` · `(?C{br})` → `"brace"` |

## `conditional`

```ebnf
conditional = "(?(" condition ")" yes_branch ("|" no_branch)? ")"
```

PCRE2 conditional pattern. **Typed** — the atom is:

```json
{ "type": "atom", "kind": "conditional",
  "condition": <condition>,
  "yes_branch": [<pieces>],
  "no_branch": ["|", [<pieces>]] }
```

`yes_branch` is the yes-concatenation's piece array; `no_branch` is the optional
`("|" no_branch)?` slot — the 2-element `["|", [<pieces>]]` pair when present, `[]`
when absent. The `condition` value is typed per branch (table under each sub-rule
below; the one-look summary lives in [Group Family](rules-groups.md#conditional)).

### `condition`

```ebnf
condition = version_condition | condition_callout_assertion | condition_assertion | condition_behind_comment | existing_group_name_ref | recursion_condition | existing_group_name | group_ref
```

8-way Or covering the PCRE2 condition forms. Since release `1.1.117` `define_condition` is read by `conditional`'s own first
alternative, which tells a `DEFINE` group from every other conditional: inside the length of a lookbehind PCRE2
skips such a group whole and does not judge a lookbehind written in it (ledger `REGEX-0154`; `(?<=(?(DEFINE)(?<=a*))b)c`
is accepted, as releases up to `1.1.115` accepted it and `1.1.116` did not). The emitted condition, `{"kind":"define"}`,
is unchanged. (Through release `1.1.110` a ninth alternative,
`digits`, stood last; `signed_digits` matched the same text before it, so no tree came from it).
**Since release `1.1.111` a name in a condition names a group that exists** under the default
profile, as PCRE2 asks (error 115): `(?(n)a)`, `(?(<n>)a)`, `(?('n')a)` and `(?(R&n)a)` are refused
where no group of that name stands anywhere in the pattern. `DEFINE`, `R`, `R` with a group number and
`VERSION` with an operator are the condition's own words; `(?(Rx)…)` and `(?(VERSION)…)` are
names, and so is `R` with six or more significant digits, which is no group number (`(?(R100000)…)`,
since release `1.1.115`). A number follows the syntax of a group number
([`backreference`](rules-atom.md#backreference)): `(?(0)a)` and `(?(-0)a)` are refused. Since release
`1.1.118` a NUMBERED group must exist too, `(?(1)a)` being refused where the pattern has no group, and since
`1.1.119` `(?(+1)a)` where no group follows, and since `1.1.121` the recursion test `(?(R1)a)` of a group that does
not exist. `relaxed` reads all of it as before.
**After `R&` every name is a name (release `1.1.115`, ledger `REGEX-0131` and `REGEX-0132`).** Releases `1.1.111` to
`1.1.114` read the name after `R&` with the rule for a bare name, whose lookaheads keep the condition's own words
out, and so refused `(?<R>b)(?(R&R)a)`, `(?<R1>b)(?(R&R1)a)` and `(?<DEFINE>b)(?(R&DEFINE)a)` under the default
profile, which PCRE2 compiles. `recursion_condition` now reads that name with two rules of its own, one per
profile (`recursion_group_name_checked`, `recursion_group_name_unchecked`), and no lookahead. The same release narrowed the lookahead on `R` to what the recursion alternative
reads, so a group named `R` with six or more significant digits is tested by its bare name:
`(?<R100000>b)(?(R100000)a)` is accepted and its condition is the string `"R100000"`.
**`R` and `R` with a number are the condition's own words only where no group has that name.** "If there is a
capture group with a matching name, the condition tests for its being set … instead of testing for recursion"
(`pcre2pattern`, *Checking for pattern recursion*). The group may stand after the condition:

| Pattern | `condition` | PCRE2 tests |
|---|---|---|
| `(a)(?(R)b)` | `{"kind":"recursion","group":[]}` | any recursion |
| `(?<R>a)(?(R)b)`, `(?(R)b)(?<R>a)` | `"R"` | whether the group `R` is set |
| `(a)(?(R1)b)` | `{"kind":"recursion","group":1}` | a recursion into group 1 |
| `(?<R1>a)(?(R1)b)` | `"R1"` | whether the group `R1` is set |

Since release `1.1.121` under both profiles (ledger `REGEX-0133`). The releases before it returned the recursion
value in every row; there a consumer tells the case by its own table of names. The grammar writes both readings and
the engine chooses one when the whole text is read (`phase: choose` in the platform book).
Every branch folds to a typed value in
the parent's `condition` field — consumers dispatch on the value's SHAPE: a
signed-number object, a plain name string, or an object with its own `kind`. The
complete live-verified table:

| Source | `condition` value |
|---|---|
| `(?(1)…)` / `(?(+1)…)` / `(?(-1)…)` | `{"sign":[],"value":1}` / `{"sign":"+","value":1}` / `{"sign":"-","value":1}` |
| `(?(<n>)…)` / `(?('n')…)` / `(?(n)…)` | `"n"` (clean name string — all three spellings) |
| `(?(R)…)` | `{"kind":"recursion","group":[]}` |
| `(?(R2)…)` | `{"kind":"recursion","group":2}` |
| `(?(R&n)…)` | `{"kind":"recursion_named","name":"n"}` |
| `(?(DEFINE)…)` | `{"kind":"define"}` |
| `(?(VERSION>=10.4)…)` | `{"kind":"version","operator":">=","number":{"major":10,"minor":4}}` |
| `(?(?=x)…)` etc. | the assertion's own typed lookaround object (`{"kind":"lookahead","positive":true,"body":<pattern>}`, …) |
| `(?(?C1)(?=x)…)` | `{"kind":"callout_assertion","callout":{"kind":"callout","arg":1},"assertion":<lookaround object>}` |
| `(?(?#c)(?=x)…)` | the value without the comment, here the lookahead object (since release `1.1.121`) |

The sub-rules behind those branches (grammar reference):

### `define_condition`

```ebnf
define_condition = "DEFINE"
```

Emits `{"kind": "define"}`.

### `version_condition`

```ebnf
version_condition = "VERSION" version_operator version_number
version_operator  = ">=" | "="
version_number    = version_part ("." version_part)?      # each part is at most 1000, zeros in front aside
```

Emits `{"kind": "version", "operator": <op>, "number": {"major": <int>, "minor": <int>}}`
(a version without a `.minor` part has `"minor": null`).

Since release `1.1.121` a part above 1000 is refused under both profiles, as PCRE2 refuses it (error 179, ledger `REGEX-0172`):
`(?(VERSION>=1000)a)` and `(?(VERSION=0010)a)` are accepted, `(?(VERSION>=1001)a)` and `(?(VERSION>=10.1001)a)` are not.

### `condition_callout_assertion`

```ebnf
condition_callout_assertion = condition_callout transparent* "(" condition_assertion
condition_callout           = "?C" callout_arg? ")"
```

Emits `{"kind": "callout_assertion", "callout": {"kind":"callout","arg":<arg>},
"assertion": <lookaround object>}` — the callout's `arg` uses the same typed forms as
the standalone [`callout`](#callout) (the value bound to [0, 255] applies here too).

### `condition_behind_comment` (release `1.1.121`, ledger `REGEX-0187`)

```ebnf
condition_behind_comment = "?#" comment_text ")" transparent* "(" condition_asserted   -> $6
condition_asserted       = condition_callout_assertion | condition_assertion
```

PCRE2 skips a comment in front of the assertion that is the test, and between a callout and its assertion. Behind the first comment it
skips what it ignores everywhere (`transparent`): another comment, a stray `\E`, an empty quote, and under the option `x` white space and
`#` comments. None of it leaves a node.

| Pattern | Verdict | Why |
|---|---|---|
| `(?(?#c)(?<=a)b)`, `(?(?C1)(?#c)(?=a)b)`, `(?x)(?(?#c) (?=a)b)` | ACCEPT (refused through `1.1.120`) | the condition is the assertion |
| `(?(?#c) (?=a)b)` without `x` | REJECT | 128: a space is no assertion |
| `(?(?#c)1)`, `(?(?#c)(?i)a)` | REJECT | 128: behind a comment the test has to be an assertion |

### `condition_assertion`

```ebnf
condition_assertion = "?=" cond_la_open keep_out_barred? pattern cond_assert_close -> {kind: "lookahead", positive: true, body: $4}
                    | "?!" cond_la_open keep_out_barred? pattern cond_assert_close -> {kind: "lookahead", positive: false, body: $4}
                    | "?<=" cond_lb_open keep_out_barred? pattern cond_assert_close -> {kind: "lookbehind", positive: true, body: $4}
                    | "?<!" cond_lb_open keep_out_barred? pattern cond_assert_close -> {kind: "lookbehind", positive: false, body: $4}
                    | alpha_condition_assertion
alpha_condition_assertion = "*" atomic_alpha_lookahead_name ":" cond_la_open keep_out_barred? pattern? cond_assert_close -> {kind: "alpha_lookaround", name: $2, body: $6}
                          | "*" atomic_alpha_lookbehind_name cond_alpha_lb_body -> {kind: "alpha_lookaround", name: $2, body: $3}
```

Emits the same typed lookaround objects as atom-position lookarounds
(`kind: "lookahead"` / `"lookbehind"` with `positive`, or `kind: "alpha_lookaround"`
with `name`) — one shape family for both positions.

### `recursion_condition`

```ebnf
recursion_condition = recursion_test_whole                 # R
                    | recursion_test_numbered              # R and a group number
                    | recursion_test_numbered_any          # the same under relaxed
                    | "R&" recursion_group_name_checked                       -> {kind: "recursion_named", name: $2}
                    | "R&" recursion_group_name_unchecked                     -> {kind: "recursion_named", name: $2}
```

Five branches since release `1.1.121`: a bare `R`, and `R` with a group number in one alternative per profile
(`(?(R0)` is the whole pattern), and `R&` with a group's name, in one alternative per profile: the name must exist
under the default profile, and `relaxed` reads any name. After `R&` every name is a name, `R`, `R1` and `DEFINE`
too; the guards of a bare name do not stand there.

Emits `{"kind": "recursion", "group": <int or []>}` or
`{"kind": "recursion_named", "name": <string>}`. Since release `1.1.121` the first two return the plain string `"R"` or `"R1"`,
the value of a name, where a group of the pattern has that name ([above](#conditional)). The group may stand after the
condition, so the rule returns both readings and the engine keeps one when the whole pattern is read
(`phase: choose`, in the main book's page on predicates); the tree never holds both.

## `directive_verb`

```ebnf
directive_verb          = "(*" directive_body_quantifiable ")"
directive_verb_nonquant = "(*" directive_body_nonquantifiable ")"
```

Both emit `{type:"atom", kind:"directive_verb", body:<...>}` — the split (release `1.1.87`,
`REGEX-PCRE2-FIDELITY.3.20`) is purely about **quantifiability**. In PCRE2 only `(*ACCEPT)` may take
a quantifier; every other `(*...)` directive quantified is err 109. So `directive_verb` (the
quantifiable rule, an `atom` alternative) matches only the ACCEPT verb and the relaxed unknown-name
catch-all, while `directive_verb_nonquant` (matched only by the non-quantifiable
[`piece` branch](rules-piece.md#piece) `directive_verb_nonquant !quantifier`) matches every other
directive. Because `atom` no longer matches a non-ACCEPT directive, a quantified one rejects at the
grammar (`(*PRUNE)+`, `(*:x)+`, `(*UTF)+`, `(*LIMIT_HEAP=5)+` all err 109; ledger **REGEX-0096**).

### `directive_body_quantifiable` / `directive_body_nonquantifiable`

```ebnf
directive_body_quantifiable    = directive_accept_named | directive_relaxed_named
directive_body_nonquantifiable = directive_mark_named
                               | directive_verb_named
                               | directive_mark_shorthand
```

The quantifiable body is the ACCEPT verb + the `@profiles:["relaxed"]` unknown-name catch-all (so
relaxed `(*foo)+` stays accepted). The non-quantifiable body is the 6 non-ACCEPT verbs, MARK, and the
`(*:x)` shorthand. Both bodies pass their branch's object through unchanged.

**REGEX-PCRE2-FIDELITY.4.8 — the bare start options were PEELED OUT of `directive_body_nonquantifiable`.**
`directive_limit_named` / `directive_option_named` (the `(*LIMIT_HEAP=…)` / `(*UTF)`-class start
options) are no longer members of `directive_verb_nonquant`; they moved into a dedicated
`start_option_body` (`= directive_limit_named | directive_option_named`) under the
[`start_option_piece`](rules-piece.md#piece) rule, which is reachable ONLY from the distinguished
[`entry_concatenation`](rules-top-level.md). That structural move is what encodes the PCRE2
start-option **position** rule — a start option is valid only as a contiguous run at the very start of
the whole pattern (`(*CRLF)abc` ACCEPT; `a(*CR)b`, `(a)(*CRLF)`, `((*CRLF)a)`, `(*CRLF)a|(*LF)b` all
err 160) — with no semantic fact/predicate and no validator walk (`find_invalid_verb_construct` +
`is_start_option_position` DELETED). The verbs / MARK / shorthand that remain in
`directive_verb_nonquant` stay valid **anywhere** (including nested — `((*ACCEPT))`, `a(*PRUNE)b`).

### the named-directive classes — name-class-conditional argument shapes

```ebnf
directive_accept_named = "ACCEPT" directive_payload_colon?
directive_mark_named   = "MARK" directive_payload_colon_required
directive_verb_named   = directive_verb_name_nonaccept directive_payload_colon?
directive_limit_named  = directive_limit_name directive_payload_equals
directive_option_named = directive_option_name
directive_relaxed_named = ... directive_name_relaxed directive_payload_suffix?
```

**REGEX-PCRE2-FIDELITY.3.14 (release 1.1.83) — the EBNF now owns PCRE2's per-name-class ARGUMENT
shapes** (they previously lived in the host compile-contract; `.3.2` had already moved NAME
acceptance in). Every branch emits the same released carrier `{kind:"named", name:<string>,
payload:<payload>}`, so previously-accepted patterns are byte-identical. The classes, each pinned
against `pcre2test` 10.47:

| Branch | Names | Argument shape | Oracle boundary |
|---|---|---|---|
| `directive_accept_named` (quantifiable) | `ACCEPT` | optional `:`-payload, empty allowed | `(*ACCEPT)` / `(*ACCEPT:x)` ACCEPT; **quantifiable** — `(*ACCEPT)+` / `(*ACCEPT:x)+` ACCEPT |
| `directive_mark_named` | `MARK` | `:`-payload **required non-empty** | `(*MARK:x)` ACCEPT; `(*MARK)` / `(*MARK:)` REJECT (err 166); `(*MARK=x)` REJECT (err 160) |
| `directive_verb_named` | `FAIL F COMMIT PRUNE SKIP THEN` (the 6 non-ACCEPT verbs) | optional `:`-payload, empty allowed | `(*PRUNE)` / `(*PRUNE:)` / `(*PRUNE:x)` ACCEPT; `(*PRUNE=x)` / `(*SKIP=)` REJECT (err 160); **not quantifiable** — `(*PRUNE)+` REJECT (err 109) |
| `directive_limit_named` | `LIMIT_HEAP LIMIT_MATCH LIMIT_DEPTH LIMIT_RECURSION` | `=digits` **required**, value **≤ 4294967289** | `(*LIMIT_HEAP=500)` / `(*LIMIT_HEAP=4294967289)` ACCEPT; bare `(*LIMIT_HEAP)`, `(*LIMIT_HEAP=)`, `(*LIMIT_HEAP=abc)`, `(*LIMIT_HEAP:5)`, **`(*LIMIT_HEAP=4294967290)`** REJECT (err 160) |
| `directive_option_named` | the other 21 start options (`UTF UTF8 UTF16 UTF32 UCP NOTEMPTY NOTEMPTY_ATSTART NO_AUTO_POSSESS NO_DOTSTAR_ANCHOR NO_JIT NO_START_OPT CASELESS_RESTRICT TURKISH_CASING CR LF CRLF ANY NUL ANYCRLF BSR_ANYCRLF BSR_UNICODE`) | **bare only** | `(*UTF)` ACCEPT; `(*UTF:x)` / `(*UTF=5)` / `(*CR=5)` / `(*TURKISH_CASING=5)` REJECT (err 160) |
| `directive_relaxed_named` (`@profiles: ["relaxed"]`) | any **unrecognized** `[A-Za-z][A-Za-z0-9_-]*` name | any suffix (`:`/`=`/bare) | relaxed-profile catch-all; see below |

**What a start option excludes (default profile, release `1.1.121`, ledgers `REGEX-0181` and `REGEX-0182`).** Each of these options is
read alone, and the tree is the one above. What no PCRE2 library compiles beside it is refused:

| Pattern | default (`pcre2`) | Why |
|---|---|---|
| `(*UTF8)(*UTF16)a`, and any other two of `UTF8`, `UTF16`, `UTF32` | REJECT | each name is known to one library, the one of that width (error 160 in the others) |
| `(*UTF)(*UTF8)a`, `(*UTF8)(*UTF8)a` | ACCEPT | `UTF` is known to every library; one width said twice is one width |
| `(*TURKISH_CASING)(*CASELESS_RESTRICT)a`, in either order | REJECT | error 206 |
| `(*TURKISH_CASING)\x{110000}` | REJECT | without `(*UCP)` the option asks for UTF mode (error 204), where that value is an error (134) |
| `(*TURKISH_CASING)(*UCP)\x{110000}` | ACCEPT | with `(*UCP)` the 32-bit library needs no UTF mode |
| `(*UTF8)(?<=a\C)b`, `(*UTF16)(?<=(?1))(\C)` | REJECT | error 136: in UTF-8 and UTF-16 `\C` has no length in characters, and a lookbehind needs one |
| `(*UTF32)(?<=a\C)b`, `(?<=a\C)b`, `(*UTF8)(?<=(?=\C)b)a` | ACCEPT | in UTF-32 `\C` is one character; a lookahead has no length |

`relaxed` accepts all seven rows.

Name matching is **case-sensitive** (PCRE2 rejects `(*accept)`/`(*Skip)`); the name lists stay
ordered longest-first for prefix overlaps (`FAIL`>`F`, `UTF32/16/8`>`UTF`, …). This release fixed
two real accepts-invalid divergences the old validator missed (ledger **REGEX-0089**): PGEN
accepted `=digits` on non-LIMIT options (`(*UTF=5)`) and accepted bare `(*LIMIT_HEAP)` — PCRE2
rejects both (err 160).

The relaxed catch-all carries an inline negative lookahead excluding every RECOGNIZED name at a
name boundary (`:`/`=`/`)`), so the strict shapes above stay authoritative in **both** profiles
(`(*MARK)` rejects under `relaxed` too), while extended spellings (`(*LIMIT_HEAPX=5)`, `(*SKIPX)`)
still reach the catch-all under `relaxed`.

| Pattern | default (`pcre2`) | `relaxed` |
|---|---|---|
| `(*ACCEPT)` `(*FAIL:x)` `(*MARK:x)` `(*:x)` `(*UTF)` `(*LIMIT_MATCH=100)` | ACCEPT | ACCEPT |
| `(*FOO)` `(*BAR:x)` `(*FOO=x)` `(*MARKX)` `(*accept)` (unrecognized / wrong case) | REJECT | ACCEPT |
| `(*:)` `(*MARK)` `(*MARK:)` `(*SKIP=)` `(*UTF=5)` `(*LIMIT_HEAP)` (invalid shapes) | REJECT | REJECT |

**Quantifiability (release `1.1.87`, `REGEX-PCRE2-FIDELITY.3.20`, ledger REGEX-0096):** only
`(*ACCEPT)` may take a quantifier — grammar-encoded via the `directive_verb` /
`directive_verb_nonquant` split above. A quantified KNOWN non-ACCEPT directive rejects in **both**
profiles (`(*PRUNE)+`, `(*:x)+`, `(*UTF)+`, `(*LIMIT_HEAP=5)+` — err 109); a quantified UNKNOWN-name
verb (`(*foo)+`) stays `relaxed`-accepted (the catch-all is quantifiable) and default-rejected.

**LIMIT value range (release `1.1.88`, `REGEX-PCRE2-FIDELITY.3.21`, ledger REGEX-0097):** a LIMIT
`=value` is VALUE-bounded to **[0, 4294967289]** in **both** profiles — grammar-encoded on
`directive_payload_digits` (structurally, the `.3.16`/`.3.18` idiom). PCRE2's Horner overflow guard
caps the value at `429496728*10 + 9 = 4294967289` (`0xFFFFFFF9`), **not** u32 max `4294967295`
(which itself rejects, err 160). The bound is purely value-based: arbitrary leading zeros are fine
(`(*LIMIT_HEAP=00000000004294967289)` ACCEPT, `…4294967290` REJECT; all-zeros = value 0). `value`
stays the raw digit string (leading zeros preserved). This closed a latent accepts-invalid hole —
no validator ever bounded the LIMIT value.

Ownership status: the start-option **position** rule is GRAMMAR-owned since release
`1.1.102` (`REGEX-PCRE2-FIDELITY.4.8` — the `entry_concatenation` structural encoding
described above; the standalone validator walk was DELETED). The quantified-verb rule
(release 1.1.87) and the LIMIT value range (release 1.1.88) are grammar-owned too.
(Historically the position rule lived in the out-of-band validator; the `=`-form
position hole was fixed in release 1.1.83, ledger **REGEX-0090**.)

### `directive_mark_shorthand`

```ebnf
directive_mark_shorthand = ":" directive_payload_required
```

The `(*:name)` MARK shorthand — emits `{kind:"mark_shorthand", payload:<string>}`. Since `.3.14`
the payload is **required non-empty** (`(*:)` rejects, PCRE2 err 166 — this closed the
STIMULI-SIGNOFF duality-break class where the generator emitted `(*:)`).

### Payload rules

```ebnf
directive_payload_colon_required = ":" directive_payload_required   -> {separator: ":", value: $2}
directive_payload_colon  = ":" directive_payload_simple?            -> {separator: ":", value: $2}
directive_payload_equals = "=" directive_payload_digits             -> {separator: "=", value: $2}
directive_payload_digits = digit+ -> $text
directive_payload_required = directive_payload_core
                           | ( !")" builtin_any_char )+ -> $text
directive_payload_core = ( letter | digit | '_' )+ -> $text
directive_payload_simple = ( !")" builtin_any_char )* -> $text
```

All payload values are clean strings; the suffix objects are `{separator:":"|"=",
value:<string>}` — unchanged from the released carrier. `directive_payload_required` pairs a
positively-enumerated generatable core with PCRE2's full any-char-but-`)` superset; parsing is
identical to the plain superset (the longest-match tournament keeps the union exact) — the split
exists purely so stimuli generation, which has no native `builtin_any_char` emitter (tracked as
`STIMULI-SIGNOFF.14`), can emit required payloads.

`directive_payload_suffix` (`":"|"=" directive_payload_simple?` per branch) is now the
relaxed-only any-shape suffix reachable solely through `directive_relaxed_named`, and carries the
same `@profiles: ["relaxed"]` gate.

For `(*UTF8)`:

```json
"atom": {
  "type": "atom",
  "kind": "directive_verb",
  "body": { "kind": "named", "name": "UTF8", "payload": [] }
}
```

For `(*LIMIT_HEAP=500)` the payload is `{"separator": "=", "value": "500"}`; for `(*MARK:x)` it is
`{"separator": ":", "value": "x"}`; for `(*:x)` the body is `{"kind": "mark_shorthand",
"payload": "x"}`.

## `extended_class`

```ebnf
extended_class = "(?[" ecx_body "])"                  -> {type: "atom", kind: "extended_class", body: $2}
               | extended_class_kept_open !( ecx_body "])" ) &ecv_zone1 extended_class_content "])"   -> {type: "atom", kind: "extended_class", body: $4}
```

Since release `1.1.117` the second alternative, the reading `relaxed` keeps for a text that is no PCRE2
expression, asks one question before it reads the content (`&ecv_zone1`): from the opening `(?[` to the first `]`
that closes no class, no class on the way holds a range out of order or a range to an end that is no literal. The
compile-contract validator asked this until release `1.1.116`. The body is `$4` where it was `$3`; the shape is
unchanged.

PCRE2's Perl extended class, `(?[ … ])`. **Typed** at the atom level:

```json
{ "type": "atom", "kind": "extended_class", "body": [<items>] }
```

`body` is a **flat array** of the class's items in source order: a string for each blank,
operator, parenthesis and `!`; a typed escape object for each escape (`(?[\p{L}])` →
`body: [{"type":"escape","kind":"property","name":"L","negated":false}]`); and one bracket triple
`["[", [members…], "]"]` for each nested class or POSIX token (`(?[[a][b]])` is refused, see
below; `(?[[a]+[b]])` → `body: [["[",["a"],"]"], "+", ["[",["b"],"]"]]`). Read in order, with
every array walked in order and every escape rendered, the strings are the text between `(?[` and
`])`.

### What it accepts — PCRE2's expression (since release `1.1.109`)

Inside `(?[ … ])` PCRE2 reads an expression, not a class (`pcre2pattern`, PERL EXTENDED CHARACTER
CLASSES):

- **Operands**: an escape (`\n`, `\d`, `\p{L}`, `\x{41}`), a POSIX token (`[:alpha:]`,
  `[:^alpha:]`), a nested ordinary class (`[a-z]`), a parenthesised expression.
- **Operators**: `&`, `|`, `+`, `-`, `^` between two operands; `!` before one.
- **Space and tab** are skipped everywhere, also inside a nested class. An empty quote `\Q\E` and
  a stray `\E` are skipped between items.
- **No more than 15 levels nest** (PCRE2's error 207; since release `1.1.110`): 14 parentheses may
  be open around an escape or a POSIX token, 13 around a nested class. Groups side by side do not
  count, and neither do the groups and lookarounds the class stands in.

| Input | Verdict (PGEN = PCRE2) | PCRE2's error |
|---|---|---|
| `(?[\n])`, `(?[ [a] + \n ])`, `(?[ (\n) & !\d ])`, `(?[ [:alpha:] - [QW] ])` | ACCEPT | |
| `(?[])`, `(?[ \n + () ])` | REJECT | 214, an empty expression |
| `(?[a])`, `(?[a-c])`, `(?[:graph:])` | REJECT | 216, a literal outside a nested class |
| `(?[ \n \t ])`, `(?[[a][b]])`, `(?[ \n !\t ])` | REJECT | 213, two operands with no operator |
| `(?[^\n])`, `(?[ + \n ])` | REJECT | 209, an operator with no operand before it |
| `(?[(\n])`, `(?[\n)])` | REJECT | 114 and 122, parentheses that do not balance |
| 15 parentheses open around `\n`, 14 around `[a]` | REJECT | 207, nesting too deep |

Through release `1.1.108` the body was a free run of characters, escapes and bracket pairs, and
every row of this table was accepted (the last row through `1.1.109`). **The `relaxed` profile still reads each as before**, with
the same tree: that is the second alternative of the rule above, which opens with a rule that
exists under `relaxed` alone.

### A nested class

A nested class is an ordinary class with PCRE2's blank skipping:

| Input | Verdict | How PCRE2 reads it |
|---|---|---|
| `(?[ []] ])`, `(?[ [^]a] ])` | ACCEPT (refused through `1.1.108`) | a `]` right after the opening, or after `^`, is a member |
| `(?[ [a[] ])` | ACCEPT (refused through `1.1.108`) | a `[` inside a nested class is a literal |
| `(?[ [\Qa\E] ])` | ACCEPT (refused through `1.1.108`) | a quoted run holds members |
| `(?[ [a` U+0001 `] ])`, a raw control character | ACCEPT (refused through `1.1.120`, ledger `REGEX-0178`) | a member like any other |
| `(?[ [^ ] ] ])` | ACCEPT (refused through `1.1.108`) | the blank is skipped, so the `]` after it is the first member |
| `(?[ [] ])`, `(?[ [ ] ])` | REJECT (error 122) | the class is `[] ]` or `[ ] ]`, a class of `]`; the `)` that follows matches nothing |
| `(?[ [z - a] ])` | REJECT (error 108) | the blanks are skipped: a descending range |
| `(?[ [[:foo:]] ])` | REJECT (error 130) | no POSIX class of that name |

The members stay in the array as they are written: `(?[ [^ ] ] ])` has the members
`["^", " ", "]", " "]`. A consumer that classes them must know that PCRE2 skips the blanks and
that a `^` in the first place negates.

### How the grammar keeps the body flat

The expression is on the parsing path, and `body` is still a flat array. Two rules read it:

```ebnf
ecx_body = ecx_pre* ecx_simple ecx_tail* ecx_skip*                       -> [$1*, $2, $3**, $4*]
         | ecx_pre* &"(" ecx_open ecx_body{1,1} ecx_close ecx_tail* ecx_skip*   -> [$1*, $3, $4**, $5, $6**, $7*]
ecx_tail = ecx_skip* ecx_binary ecx_pre* ecx_simple                    -> [$1*, $2, $3*, $4]
         | ecx_skip* ecx_binary ecx_pre* &"(" ecx_open ecx_body{1,1} ecx_close   -> [$1*, $2, $3*, $5, $6**, $7]
```

`ecx_body` is an operand followed by any number of `ecx_tail`, each an operator and its operand.
Both return flat arrays. An operand in parentheses is `ecx_body` again, written `ecx_body{1,1}`:
the return annotations splice (`**`) a *repetition* of a rule that returns an array, and exactly
one is wanted. `$3**` in the first line splices every tail; the second line splices twice, the
inner expression and the tails after it. The two parentheses are the marker rules `ecx_open` and
`ecx_close`, which carry the nesting bound (below); the lookahead `&"("` in front counts as an
element, so the opening parenthesis is `$3`. Three things follow, and each is visible in the
grammar or measured:

- **The parentheses balance by construction.**
- **The stimuli generator draws only classes PCRE2 compiles**, because it writes from the rules
  on the parsing path. (A first candidate refused by a lookahead in front of the free run; the
  generator drew `(?[])` and the parser refused its own sample.)
- **The time to read a class grows with its length.** (A second candidate had one splice per
  array and passed the rest of the class down a chain of rules; every operand copied what
  followed it, and 800 operands took 5.4 ms.)

### The nesting bound

```ebnf
@predicate: { name: scope_kind_depth_below, args: [regex_ec_group, 14], phase: pre }
@open_scope: { kind: regex_ec_group }
ecx_open = "("                                                         -> $1
@close_scope: { kind: regex_ec_group }
ecx_close = ")"                                                        -> $1
@predicate: { name: scope_kind_depth_below, args: [regex_ec_group, 14], phase: pre }
ecx_leaf_open = "["                                                    -> $1
```

PCRE2's limit is not written as one rule per depth. `ecx_open`, the opening parenthesis, opens a
scope of the kind `regex_ec_group`, and `ecx_close` closes it. A parenthesis, or the `[` of a
nested class, may open only while fewer than 14 scopes of that kind are open. So the count at any
point is the number of parentheses open *around* it: groups side by side never add up, because a
closed scope is gone, and nothing outside the class enters the count, because the kind is this
class's own. The three markers return their own text, so `body` holds the same strings as before.

In `ecx_body` and `ecx_tail` a `&"("` stands before `ecx_open`. A rule that carries a gate and a
scope is entered as a whole; without the guard it was entered after every operator, to fail on
its first byte, and an extended class with no parenthesis at all read 60 % slower.

`scope_kind_depth_below` is a built-in of the engine's semantic store, usable by any grammar (the
platform book, *The semantic store*, *A nesting bound*). Two other forms held the same bound and
were built and timed. One pair of rules per depth cost every pattern, of every kind, about 1 % of
its parse time, because the generated parser builds structures sized by the rule count for each
parse. A count of facts behind a composed predicate cost every pattern 23 %, because the
predicate's definition was copied for each parse (the engine shares it between parses since
`ENGINE-UNIVERSAL-SERVICES.134`). This form costs a pattern with no extended
class nothing.

### The free run, kept for `relaxed`

The rules below are the reading of `1.1.108`. Under the default profile they are unreachable (the
certificate proves it); under `relaxed` they read an extended class that is not PCRE2's expression.

### `extended_class_content`

```ebnf
extended_class_content = extended_class_element*
```

Quantified-`*`.

### `extended_class_element`

```ebnf
extended_class_element = extended_class_nested
                       | escape
                       | extended_class_backspace_escape
                       | extended_class_regular
```

4-way Or. The matched alternative's shape appears.

### `extended_class_backspace_escape`

```ebnf
extended_class_backspace_escape = "\\b" -> {type: "escape", kind: "shorthand", char: "b"}
```

The class-context meaning of the dual-meaning escape `\b` (release `1.1.106`,
`PGEN-RGX-0089` / ledger `REGEX-0115`): in the pattern BODY `\b` is a
word-boundary **anchor** (and `\b*` rejects, PCRE2 err 109), but inside a
character class it means **backspace** (U+0008). Ordinary classes get that
meaning from the class escape family; the free run routes other escapes
through the generic `escape` rule (whose shorthand set deliberately excludes
the anchor letters), so this dedicated branch carries the backspace meaning
for `(?[...])` — bare or nested. Since `1.1.109` the expression reads `\b` through this rule too:

```text
(?[\b])    → body: [{"char":"b","kind":"shorthand","type":"escape"}]
(?[[\b]])  → body: [["[",[{"char":"b","kind":"shorthand","type":"escape"}],"]"]]
```

The node shape is byte-identical to ordinary-class `[\b]`'s member and to the
pre-`1.1.82` extended-class shape. `(?[\B])` / `(?[\A])` stay **rejected**
(PCRE2 err 107 — not admitted by this branch). Oracle: `pcre2test` 10.47.

### `extended_class_nested`

```ebnf
extended_class_nested = "[" extended_class_content "]"
```

3-element Sequence.

### `extended_class_regular` and `extended_class_special`

```ebnf
extended_class_regular = letter | digit | whitespace | extended_class_special | unicode_char
extended_class_special = '!' | '"' | '#' | '$' | '%' | '&' | '\'' | '(' | ')' | '*' | '+'
                       | ',' | '-' | '.' | '/' | ':' | ';' | '<' | '=' | '>' | '?' | '@'
                       | '^' | '_' | '`' | '{' | '|' | '}' | '~'
```

5-way Or and 29-way Or respectively. Each emits the matched-char Terminal.

## `code_block`

```ebnf
code_block = code_block_lang | code_block_plain
```

2-way Or; both branches emit the same **typed** carrier:

```json
{ "type": "atom", "kind": "code_block", "lang": <lang>, "content": [<chars>] }
```

- `lang` is `null` for the plain Perl-style `(?{ ... })` form, or the language name
  string (`"lua"`, `"js"`, `"javascript"`, `"rhai"`, `"native"`, `"wasm"`) for the
  `(?{lang: ...})` form.
- `content` is the per-char array of the code body (concatenate to recover the code
  string). `(?{ ab })` → `{"lang": null, "content": [" ","a","b"," "]}`;
  `(?{lua: print(1)})` → `{"lang": "lua", "content": [" ","p","r","i","n","t","(","1",")"]}`.

See [Examples: Groups and Alternations](examples-groups-alt.md#code-block--lua-print1-typed)
for the worked extraction (including the PGEN-RGX-0082 `content` fix note).

### `code_block_plain` / `code_block_lang` / `code_lang`

```ebnf
code_block_plain = "(?{" code_content "})"
code_block_lang  = "(?{" code_lang ":" ws? code_content "})"
code_lang        = "lua" | "js" | "javascript" | "rhai" | "native" | "wasm"
```

The two syntactic forms behind the one carrier above.

### `code_content`, `code_element`, `code_string_*`, `code_balanced_braces`, `code_escaped_char`, `code_regular_char`, `code_safe_special`, `code_not_quote_or_backslash`, `code_not_squote_or_backslash`

The internal grammar for parsing balanced-brace code-block bodies. All un-annotated. Consumers extracting code-block payloads typically just want the raw text between `(?{` and `})`, which can be obtained from the `span` field of the code_block atom (the original input slice).

## `comment_group`

```ebnf
comment_group = "(?#" comment_text? ")"
```

**Typed** — the comment text arrives as one clean string:

```json
{ "type": "atom", "kind": "comment", "text": "note" }
```

`(?#note)` → `text: "note"`; the empty comment `(?#)` → `text: ""`. (The
`comment_text`/`comment_char` sub-rules are folded into the joined `text` string —
no per-char walking.)

> **A comment is no piece (ledger `REGEX-0144`, released in `1.1.117`).** PCRE2 reads a comment as
> nothing: in `a(?#note)+` the quantifier belongs to `a`. Since release `1.1.117` the tree says the
> same. A comment group is matched by this rule and returns no piece: `a(?#c)b` returns the pieces
> `a` and `b`, `a(?#note)+` returns the tree of `a+`, `a+(?#c)?` the lazy `a+?`, and a pattern that is
> a comment alone, `(?#c)`, returns an empty alternative. The node `{"type":"atom","kind":"comment"}`
> is returned by no pattern any more, under either profile; a tool that needs the comments reads
> them from the source text. A quantifier with nothing before it but a comment is refused under both
> profiles, as PCRE2 refuses it with its error 109 (`(?#c)+`, `a|(?#c)+`). After an option setting
> or a callout (`(?i)+`, `(?C1)+`) the default profile refuses it and `relaxed` keeps it. Releases up
> to `1.1.116` returned the comment as a piece, gave it the quantifier, and accepted all of these.

## Auxiliary lexical helpers

| Rule | Form | Shape |
|---|---|---|
| `letter` | `/([A-Za-z])/` | `Terminal(<char>)` |
| `digit` | `/([0-9])/` | `Terminal(<char>)` |
| `nonzero_digit` | `/([1-9])/` | `Terminal(<char>)` |
| `hex_digit` | `/([0-9A-Fa-f])/` | `Terminal(<char>)` |
| `octal_digit` | `/([0-7])/` | `Terminal(<char>)` |
| `whitespace` | `/([ \t\n\r\f\v])/` | `Terminal(<char>)` |
| `unicode_char` | `/([^\x00-\x7F])/` | `Terminal(<char>)` |
| `name` | at most 128 characters: a letter or `_`, then letters, decimal digits and `_`, each by its Unicode category (`\p{L}`, `\p{Nd}`) since release `1.1.121`, ledger `REGEX-0152`. `(?<né>a)` and `(?<x٣>a)` are read, `(?<a×>x)` and `(?<x²>a)` are not. `relaxed`: any character above U+007F, as before | `Terminal(<name>)` |
| `any_char` | `/(...big char-class.../` | `Terminal(<char>)` |
| `special_char` | `/(...subset of any_char...)/` | `Terminal(<char>)` |
| `digits` | `/([0-9]+)/` with `@transform: str::parse::<usize>` | typed integer |
| `hex_digits` | `hex_digit+` | Quantified of `Terminal(<char>)` |
| `octal_digits` | `octal_digit+` | Quantified of `Terminal(<char>)` |
| `ws` | `whitespace+` | Quantified of `Terminal(<char>)` |
| `brace_ws` | `(' ' \| '\t')+` | Quantified of `Terminal(<char>)` |

`digits` is the annotated leaf (typed integer). The other lexical helpers emit raw
Terminal/Quantified shapes — but consumers rarely meet them: every typed parent above
folds its helpers into clean string/integer fields.

## Typing status — the campaign is complete

Every consumer-facing construct family is typed: the atom alternatives (literals as
bare strings; everything else as `{type, kind, ...}` objects — see the
[atom identification table](rules-atom.md#identification-table--what-kind-of-atom-is-this)),
the quantifier subtree (slice 6, post-1.1.34), anchors (slice 7), the escape subtree
(slices 14–17), the group/lookaround family (slice 23), the character class (slice 26)
and its items, and the callout/conditional/directive/code-block/comment/extended-class
constructs documented in this chapter.

The `pattern` / `alternation` / `alternative` OUTER carrier keeps its raw
`[<head>, <tail>]` nesting by design (it is the one structural shape every consumer
already walks — see [Walking the AST](walking-the-ast.md)); the shapes documented in
this book are the operative reference for it.
