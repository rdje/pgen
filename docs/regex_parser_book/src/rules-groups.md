# Group Family

PCRE2 has a rich set of group constructs — capturing, non-capturing, named, atomic, branch-reset, lookarounds, conditionals, scan-substring groups, script-run groups, and subroutine calls. **The whole family is annotated** (the atom-subtree typed-shape campaign): every group construct emits a typed `{type: "atom", kind: ..., ...}` object with the inner pattern (where there is one) in a `body` field. Names and numeric references are folded into clean string / typed-object fields — consumers never walk raw name/`signed_digits` sequences.

## Parenthesis nesting limit (since release 1.1.77, PGEN-RGX-0085)

Every group construct nests, and the parser goes one level deeper with each. PCRE2 refuses a pattern with more
than 250 groups open at once (its error 119, "parentheses are too deeply nested"), and so does this grammar.

- **Limit: 250 open groups**, PCRE2's default. Every construct that holds a pattern counts: a plain, named,
  atomic or branch-reset group, a lookaround in any spelling, a conditional and its assertion, a scoped
  option setting, a script run.
- **What opens no group does not count:** a parenthesis after a backslash, in `\Q…\E`, in a class, in a
  comment, in the name of a verb or the string of a callout, a call such as `(?1)`, an option setting
  without a colon.
- **The refusal** has the code `E_PARSE_FAILURE`. Its `location` stands at the group that passes the limit,
  behind its opening, as PCRE2's own offset does. Its message ends in the limit and the place.
- Both profiles have the limit. `relaxed` reads `(*name:` with a name it does not know as a verb, so there
  the last of 251 alphabetic groups is one, and 252 are refused.

```text
# 250 open groups — parses
((((((((((((((((((((((((((((((…a…))))))))))))))))))))))))))))))
  →  ParseStatus::Success

# 251 open groups
  →  ParseStatus::Failure
     diagnostic.code     = "E_PARSE_FAILURE"
     diagnostic.message  = "… nested too deeply: the limit of 250 open `regex_group` was met at position 251"
     diagnostic.location = { byte_offset: 251, line: 1, column: 252 }
```

**Until release `1.1.120`** a scan of the text asked the limit before the parse. It took a `)` in a quote or a
comment for the end of a group, so `(\Q)\E` 300 times was accepted. It took a comment that holds `\)` for an open
group, so a valid pattern of 249 was refused (ledger `REGEX-0170`). Its message was another text. Before release
`1.1.77` such a pattern ended the host process (ledger `REGEX-0084`, `PGEN-RGX-0085`); since embedding API
`2.4.1` a parse and its dump always run on a stack that suffices (ledger `REGEX-0169`).

## The `body` field — the inner pattern carrier

Every group construct that embeds a pattern carries it in `body`, using the standard
`pattern` carrier `[<first-alternative>, <("|" alternative)* tail>]` — walk it exactly
like the top-level pattern (see [Walking the AST](walking-the-ast.md) and
[Examples: Groups and Alternations](examples-groups-alt.md)). An empty body
(`()`, `(?:)`) is the empty alternation `[[], []]`.

## `group`

```ebnf
group = capturing_group | noncapturing_group | named_group | python_named_group
```

4-way Or; each branch emits its own typed carrier, so the `group` rule itself adds
nothing — consumers dispatch on the atom's `kind`.

## `capturing_group`

```ebnf
capturing_group = "(" pattern? ")"
```

For `(abc)` (exact probe output, `body` abbreviated):

```json
{ "type": "atom", "kind": "capturing_group",
  "body": [[[
    { "atom": "a", "quantifier": [], "type": "piece" },
    { "atom": "b", "quantifier": [], "type": "piece" },
    { "atom": "c", "quantifier": [], "type": "piece" }
  ]], []] }
```

## `noncapturing_group`

```ebnf
noncapturing_group = "(?:" pattern? ")"
```

Same carrier with `kind: "noncapturing_group"`:

```json
{ "type": "atom", "kind": "noncapturing_group", "body": <pattern> }
```

## `named_group`

```ebnf
named_group = "(?<" name ">" pattern? ")"
            | "(?'" name "'" pattern? ")"
```

Both spellings (angle-bracket and apostrophe) collapse to ONE kind with the name as a
clean string:

```json
{ "type": "atom", "kind": "named_group", "name": "n", "body": <pattern> }
```

`(?<n>a)` and `(?'n'a)` emit identical shapes — the syntactic spelling is not
preserved (match on `kind` + `name`).

> **Which characters a name may hold (ledger `REGEX-0152`, open since 2026-12-08).** PCRE2 in UTF mode allows a
> letter or an underscore first, then letters, decimal digits and underscores (its manual gives
> `^[_\p{L}][_\p{L}\p{Nd}]*\z`). This parser accepts ANY character above U+007F in a name: `(?<a×>x)` and
> `(?'²ABC'...)` are accepted under both profiles, where every PCRE2 library refuses them (errors 142 and 162).
> `(?<aé>x)` is read as PCRE2 reads it. A consumer that needs PCRE2's verdict checks the characters of `name`
> itself until the repair. The repair narrows the default profile, keeps `relaxed` as it is, and needs a native
> terminal for a letter and a decimal digit (`ENGINE-UNIVERSAL-SERVICES.144`); it is not in the next release.

## `python_named_group`

```ebnf
python_named_group = "(?P<" name ">" pattern? ")"
```

```json
{ "type": "atom", "kind": "python_named_group", "name": "name", "body": <pattern> }
```

A distinct `kind` from `named_group`, paralleling `python_named_backreference` —
PCRE2 treats `(?P<n>...)` as equivalent to `(?<n>...)`, but tooling that reproduces
the source wants the syntactic origin. Consumers normalizing all name-based groups:
`kind in {"named_group", "python_named_group"}`; `name` carries the name in both.

## `atomic_group`

```ebnf
atomic_group = "(?>" pattern? ")" | "(*atomic:" pattern? ")"
```

Both spellings collapse to one kind:

```json
{ "type": "atom", "kind": "atomic_group", "body": <pattern> }
```

## `branch_reset_group`

```ebnf
branch_reset_open  = "(?|"
branch_reset_group = branch_reset_open branch_reset_body? ")"
branch_reset_body  = alternative (branch_reset_bar alternative)*
branch_reset_bar   = "|"
```

Since release `1.1.114` the opening `(?|` is a rule of its own. It builds nothing a consumer sees (the group's object is unchanged): it opens a scope that the group's `)` closes, and records in it that a branch reset is open, which is one of the things that let a second group take a name already used (see [Atom](rules-atom.md), *Two groups of one name*).

```json
{ "type": "atom", "kind": "branch_reset_group", "body": <pattern> }
```

The alternation the construct exists for lives inside `body` (its tail carries the
`("|" alternative)*` pairs).

**The alternatives share their numbers** (release `1.1.119`, ledger `REGEX-0163`). In `(?|(a)|(b))(c)`
both `(a)` and `(b)` are group 1, and `(c)` is group 2. The bars of a branch reset are read by a rule
of their own, which records that the numbering goes back to where the group opened; the shape of
`body` is the one `pattern` gave, so no tree moves. A reference is judged with these numbers:
`(?|(a)|(b))\1` is accepted, `(?|(a)|(b))\2` is refused as PCRE2 refuses it (error 115). See
[Atom](rules-atom.md), *backreference*.

## `lookaround`

```ebnf
lookaround = lookbehind_pos | lookbehind_neg | non_atomic_lookbehind_pos | alpha_lookbehind
```

Since release `1.1.117` `lookaround` holds the lookbehinds alone. The lookaheads are read by
`lookahead_atom` (`lookahead_pos | lookahead_neg | non_atomic_lookahead_pos | alpha_lookahead |
scan_substring_group`, and since `1.1.121` the anchor `[[:<:]]`, which PCRE2 reads as `\b(?=\w)`), a branch of [`piece`](rules-piece.md): PCRE2 gives a lookahead no length, so a
quantifier after one is never judged by the lookbehind check. The emitted atoms are unchanged.

**Every spelling of a lookbehind is judged** (release `1.1.118`, ledger `REGEX-0143`). PCRE2 refuses a
lookbehind whose length has no bound (its error 125), however it is written. Until `1.1.117` the parser
judged `(?<=` and `(?<!` alone. The default profile now refuses `(*plb:a*)b`, `(*nlb:a+)b`,
`(*naplb:a*)b`, their long names, `(?<*a*)b`, and the same assertion in a conditional,
`(?(*plb:a*)b)`. A bounded body stays accepted, `(*plb:a{1,3})b`, and a `DEFINE` group in the body
counts for nothing, `(*plb:(?(DEFINE)(?<=a*))b)c`. `relaxed` keeps every form it accepted.

**What counts for the length** (release `1.1.121`). Nothing behind a direct `(*ACCEPT)`, `(*FAIL)` or `(*F)` does, to the end of its
alternative (`REGEX-0174`), and that holds for a lookbehind written there (`REGEX-0186`). A call counts with the length of what it
calls, but a call that returns groups has no length (`REGEX-0185`):

| Pattern | Verdict |
|---|---|
| `(?<=a(*ACCEPT)b*)c`, `(?<=(*F)(?<=b+))c` | ACCEPT |
| `(?<=(*F)\|(?<=b+))c`, another alternative | REJECT, error 125 |
| `(?<=(?1))(a)` | ACCEPT, the length is 1 |
| `(?<=(?1(1)))(a)` | REJECT, error 125 (accepted through `1.1.120`, and by `relaxed`) |
| `(?<=(?=(?1(1))))(a)` | ACCEPT, a lookahead has no length |

Across the two rules the syntactic branches collapse to FOUR kinds with a `positive` boolean (plus
the alpha spelling, which keeps its name):

| Form | Emitted atom |
|---|---|
| `(?=...)` | `{"type":"atom","kind":"lookahead","positive":true,"body":<pattern>}` |
| `(?!...)` | `{"type":"atom","kind":"lookahead","positive":false,"body":<pattern>}` |
| `(?<=...)` | `{"type":"atom","kind":"lookbehind","positive":true,"body":<pattern>}` |
| `(?<!...)` | `{"type":"atom","kind":"lookbehind","positive":false,"body":<pattern>}` |
| `(?*...)` | `{"type":"atom","kind":"non_atomic_lookahead","positive":true,"body":<pattern>}` |
| `(?<*...)` | `{"type":"atom","kind":"non_atomic_lookbehind","positive":true,"body":<pattern>}` |
| `(*pla:...)`, `(*nla:...)`, `(*plb:...)`, `(*nlb:...)`, `(*napla:...)`, `(*naplb:...)` + full names | `{"type":"atom","kind":"alpha_lookaround","name":"<alpha-name>","body":<pattern>}` |

PCRE2 only supports positive non-atomic lookarounds; their `positive:true` is emitted
for consumer-code uniformity. The alpha form's `name` is the exact source spelling
(`"nla"`, `"negative_lookahead"`, …) — consumers map it to the semantic equivalent.

**`\K` is rejected inside a lookaround (release `1.1.101`, `REGEX-PCRE2-FIDELITY.4.10`).** As of `1.1.101`, each of the seven lookaround branches consumes its opener through a small **open-marker** rule (`lookahead_pos_open = "(?="`, …, `alpha_lookaround_open = "(*" alpha_lookaround_name ":"`) that opens a `lookaround` semantic scope, and closes it after the body. That scope lets the `keep_out` anchor (`\K`) reject when it is anywhere inside a lookaround body (PCRE2 error 199) — see [the anchors chapter](./examples-anchors.md#k-is-rejected-inside-a-lookaround-release-11101-regex-pcre2-fidelity410). The refactor is **AST-shape-neutral**: the marker's own output is discarded by the parent's `-> {…, body: $2}`, so every accepted lookaround AST is byte-identical to before (the alpha form's `name`/`body` still carry the alpha name and inner pattern).

## `subroutine_call`

```ebnf
subroutine_call = "(?" returned_capture_subroutine ")"
                | "(?" subroutine_target ")"
```

```json
{ "type": "atom", "kind": "subroutine_call", "target": <target> }
```

The `target` object discriminates on its own `kind`:

| Source | `target` |
|---|---|
| `(?&name)` | `{"kind":"named","name":"name"}` |
| `(?P>name)` | `{"kind":"python_named","name":"name"}` |
| `(?R)` | `{"kind":"recursion"}` |
| `(?1)` | `{"kind":"numeric","sign":[],"value":1}` |
| `(?+1)` | `{"kind":"numeric","sign":"+","value":1}` |
| `(?-1)` | `{"kind":"numeric","sign":"-","value":1}` |

`sign` is `[]` (absolute), `"+"`, or `"-"` (relative); `value` is the typed integer.

> **Named-reference resolution (`REGEX-PCRE2-FIDELITY.4.11`, ledger `REGEX-0098` — CLOSED).**
> Since release `1.1.103`, a named subroutine call (or named backreference) whose name is
> not defined by any group in the pattern REJECTS at parse completion (PCRE2 err 115) —
> `(?&zzz)`, `(?P>zzz)`, `\g<zzz>`, `\g'zzz'`, `(?P=zzz)` with no group `zzz` all reject.
> Forward references (`(?&a)(?<a>x)`) remain LEGAL: the check is a whole-input
> `phase: final` deferred obligation against the complete capture-name inventory, so it
> is order-independent. The accepted AST shape is unchanged by the gate.

## `scan_substring_group`

```ebnf
scan_substring_group = "(*" scan_substring_name ":" returned_capture_group_list scs_open keep_out_barred? pattern? scs_close ")"
```

```json
{ "type": "atom", "kind": "scan_substring_group", "name": "scs",
  "captures": ["(", {"sign": [], "value": 1}, [], ")"],
  "body": <pattern> }
```

- Since release `1.1.117` the body is read between `scs_open` and `scs_close`, two empty rules: it stands in a scope of its
  own, in which no lookbehind's length is counted, and an option setting inside it ends at the group's `)`. The shape is
  unchanged.
- Since release `1.1.121` the default profile refuses `\K` in the body, `(a)(*scs:(1)\Kb)`, as in a lookaround: PCRE2's error 199
  (ledger `REGEX-0177`). `keep_out_barred` is an empty rule that records it. `relaxed` accepts `\K` there.
- `name` is the source spelling (`"scs"` or `"scan_substring"`).
- `captures` is the capture-reference list in its raw list carrier (delimiters
  preserved): each referenced capture appears either as a typed signed-number object
  (`{"sign":[],"value":1}` for `(1)`) or as a clean name string (`"n"` for `(<n>)` /
  `('n')`).
- `body` is the scanned pattern.

A **NAMED** capture reference in the list must reference a capture name defined
SOMEWHERE in the pattern — a forward reference (defined later) is legal, an undefined
name REJECTs at parse completion (PCRE2 err 115). This is grammar-owned since
`REGEX-PCRE2-FIDELITY.4.7.a` via a whole-input `phase: final`
`has_fact(regex_defined_capture_name, $name)` gate (the second consumer of the
deferred-obligation primitive after the `.4.11` named backreferences). NUMERIC
references (`(*scs:(N))`) are asked by the grammar too since release `1.1.119`, under the default
profile; `relaxed` does not ask them, as it asks no number of a group. The
accepted AST shape is unchanged by the gate.

## `script_run_group`

```ebnf
script_run_group = "(*" script_run_name ":" pattern? ")"
```

```json
{ "type": "atom", "kind": "script_run_group", "name": "sr", "body": <pattern> }
```

`name` is the source spelling: `"sr"`, `"script_run"`, `"asr"`, or
`"atomic_script_run"`.

## `conditional`

```ebnf
conditional = "(?(" condition ")" yes_branch ("|" no_branch)? ")"
```

```json
{ "type": "atom", "kind": "conditional",
  "condition": <condition>,
  "yes_branch": [<pieces>],
  "no_branch": ["|", [<pieces>]] }
```

- `yes_branch` is the piece array of the yes-concatenation.
- `no_branch` is the optional `("|" no_branch)?` slot: the 2-element
  `["|", [<pieces>]]` pair when present, `[]` when absent (`(?(1)y)`).
- `condition` is a typed value discriminated by its own shape — see the condition
  table in [Anchors, Backreferences, and Misc](rules-misc.md#condition). Summary of
  the forms (all live-verified):

| Source | `condition` |
|---|---|
| `(?(1)…)` | `{"sign":[],"value":1}` (signed-number object; `sign` `"+"`/`"-"` for relative) |
| `(?(<n>)…)` / `(?('n')…)` | `"n"` (clean name string) |
| `(?(name)…)` | `"name"` (bare-name form — same clean string) |
| `(?(R)…)` | `{"kind":"recursion","group":[]}` |
| `(?(R2)…)` | `{"kind":"recursion","group":2}` |
| `(?(R&n)…)` | `{"kind":"recursion_named","name":"n"}` |
| `(?(DEFINE)…)` | `{"kind":"define"}` |
| `(?(VERSION>=10.4)…)` | `{"kind":"version","operator":">=","number":{"major":10,"minor":4}}` |
| `(?(?=x)…)` (assertion) | the assertion's own typed lookaround object, e.g. `{"kind":"lookahead","positive":true,"body":<pattern>}` |
| `(?(?C1)(?=x)…)` (callout-prefixed assertion) | `{"kind":"callout_assertion","callout":{"kind":"callout","arg":1},"assertion":<lookaround object>}` |

**The two `recursion` rows hold when no group of the pattern is named `R` or `R2`.** Where one is, before or after
the condition, PCRE2 tests that group, and the value is its name, `"R"` or `"R2"` (since release `1.1.121`, ledger
`REGEX-0133`): see [`condition`](rules-misc.md#condition).

## `python_named_backreference`

```ebnf
python_named_backreference = "(?P=" name ")"
```

```json
{ "type": "backreference", "kind": "python_named", "ref": "name" }
```

Note the `type` is `"backreference"` (not `"atom"`) — it joins the `\k...`/`\g...`
backreference family documented in [Atom Subtree](rules-atom.md#backreference).
`(?P=zzz)` for an UNKNOWN group name REJECTS since `1.1.103` (the `.4.11` gate above).

## Auxiliary rules — folded away

The lexical helper rules (`name`, `name_ref`, `braced_name_ref`, `subroutine_ref`,
`signed_digits`, `signed_digits_or_name`, `name_start`, `name_continue`, `brace_ws`,
`sign`) never surface raw in the typed output: every group construct folds them into
the clean fields above (`name: "foo"`, `target: {...}`, `condition: ...`). A name is
always a plain joined string; a signed number is always `{"sign", "value"}` with a
typed integer `value`.

## Walking a `(?P<foo>bar)` example

Exact probe output for `(?P<foo>bar)` (the piece around the atom shown too):

```json
{
  "atom": {
    "type": "atom", "kind": "python_named_group", "name": "foo",
    "body": [[[
      { "atom": "b", "quantifier": [], "type": "piece" },
      { "atom": "a", "quantifier": [], "type": "piece" },
      { "atom": "r", "quantifier": [], "type": "piece" }
    ]], []]
  },
  "quantifier": [],
  "type": "piece"
}
```

Consumer extraction is two field reads:

```rust
fn extract_named_group(atom: &Value) -> Option<(&str, &Value)> {
    let obj = atom.as_object()?;
    match obj.get("kind")?.as_str()? {
        "named_group" | "python_named_group" => {
            Some((obj.get("name")?.as_str()?, obj.get("body")?))
        }
        _ => None,
    }
}
```

## Historical note

Before the atom-subtree campaign (groups/lookarounds typed at slice 23, post-1.1.53;
conditionals, subroutine targets, scan-substring and script-run in follow-up slices)
this family emitted raw delimiter sequences (`["(", <pattern?>, ")"]`,
`["(?<", <name>, ">", <pattern?>, ")"]`, …) and consumers extracted names by walking
`name_start name_continue*` char arrays. Those shapes no longer exist in any released
artifact — migrate to the `kind` dispatch + field reads above. (Release-by-release
record: [Changelog Index](changelog-index.md).)
