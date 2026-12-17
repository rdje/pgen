# Modifier and Inline-Modifier Subtree

PCRE2 inline modifiers like `(?i)`, `(?-mx)`, `(?^x:...)` etc. **Both atom-level rules
are annotated** (the atom-subtree typed-shape campaign): consumers receive typed
`{type: "atom", kind: ...}` objects with a structured `spec` — no raw sequence walking
is needed anywhere in this subtree.

## `inline_modifiers`

```ebnf
inline_modifiers = "(?" modifier_spec? ")"
```

The setting-only form — applies from this point in the enclosing group. Typed shape:

```json
{ "type": "atom", "kind": "inline_modifiers", "spec": <spec> }
```

Live examples (exact probe output):

| Pattern | Emitted atom |
|---|---|
| `(?i)` | `{"type":"atom","kind":"inline_modifiers","spec":{"reset":false,"seq":{"set":["i"],"unset":[]}}}` |
| `(?imsx)` | `{"type":"atom","kind":"inline_modifiers","spec":{"reset":false,"seq":{"set":["i","m","s","x"],"unset":[]}}}` |
| `(?-i)` | `{"type":"atom","kind":"inline_modifiers","spec":{"reset":false,"seq":{"set":[],"unset":["i"]}}}` |
| `(?i-)` | `{"type":"atom","kind":"inline_modifiers","spec":{"reset":false,"seq":{"set":["i"],"unset":[]}}}`, since release `1.1.121` |
| `(?-)` | `{"type":"atom","kind":"inline_modifiers","spec":{"reset":false,"seq":{"set":[],"unset":[]}}}`, since release `1.1.121` |
| `(?^)` | `{"type":"atom","kind":"inline_modifiers","spec":{"reset":true,"seq":[]}}` |
| `(?^i)` | `{"type":"atom","kind":"inline_modifiers","spec":{"reset":true,"seq":{"set":["i"],"unset":[]}}}` |
| `(?)` | `{"type":"atom","kind":"inline_modifiers","spec":[]}` (absent optional spec — consumer maps `[]` to "no-op") |

## `scoped_inline_modifiers`

```ebnf
scoped_inline_modifiers = "(?" modifier_spec ":" pattern? ")"
```

The scoped form — the modifiers apply only to the embedded pattern. Typed shape:

```json
{ "type": "atom", "kind": "scoped_inline_modifiers", "spec": <spec>, "body": <pattern> }
```

For `(?i-mx:foo)`:

```json
{
  "type": "atom",
  "kind": "scoped_inline_modifiers",
  "spec": { "reset": false, "seq": { "set": ["i"], "unset": ["m", "x"] } },
  "body": [[[
    { "atom": "f", "quantifier": [], "type": "piece" },
    { "atom": "o", "quantifier": [], "type": "piece" },
    { "atom": "o", "quantifier": [], "type": "piece" }
  ]], []]
}
```

`body` is the standard inner `pattern` carrier (walk it exactly like the top-level
pattern — see [Walking the AST](walking-the-ast.md)).

## The `spec` object

Produced by `modifier_spec` and folded into the parent atom — consumers never see the
`modifier_spec`/`modifier_seq`/`modifier_group`/`modifier_item` sub-rules raw:

```ebnf
modifier_spec = "^" jmode_mark? xmode_reset_mark nmode_reset_mark modifier_reset_seq?
              | jmode_mark? xmode_mark? nmode_mark? modifier_seq
# The marks look ahead over the letters, record the options `J`, `x` and `n`, and build nothing.
jmode_mark    = &dupnames_unset_ahead … | &dupnames_option_ahead …        # `(?-J)`, `(?J)`
nmode_mark    = &nmode_unset_ahead … | &nmode_set_ahead …                  # `(?-n)`, `(?n)`
dupnames_option_ahead  = dupnames_option_before* "J"
dupnames_option_before = "i" | "m" | "s" | "U" | "n" | "r" | "x" | "a" ascii_restrict_modifier?
modifier_reset_seq = modifier_group !"-"      # the default profile
                   | modifier_seq             # relaxed
modifier_seq  = modifier_group ("-" modifier_group?)?
              | "-" modifier_group?
modifier_group = modifier_item+
modifier_item  = "a" ascii_restrict_modifier?
               | modifier_extended
               | modifier_char
modifier_extended = "xx" | "x"                # a rule of its own since the maintenance update of 2026-12-14
ascii_restrict_modifier = "D" | "S" | "W" | "P" | "T"
modifier_char = "i" | "m" | "s" | "U" | modifier_dupnames_letter | modifier_no_auto_capture | "r"
modifier_dupnames_letter = "J"
modifier_no_auto_capture = "n"                # a rule of its own since release 1.1.119
```

**The letters `xx` and `x` are read by a rule of their own (maintenance update of 2026-12-14, release `1.1.117`
kept).** `modifier_extended` returns the text the two inline alternatives of `modifier_item` returned, `"xx"` or
`"x"`, so `seq.set` and `seq.unset` hold what they held: no text is read differently and no tree changes. The rule
exists for PGEN's sample generator, the tool that writes test patterns from the grammar. Since release `1.1.117`
the letter `x` changes how the rest of a pattern is read (a blank and a `#` comment are ignored text). The parser
learns the option by a lookahead over the letters, and the generator writes nothing for a lookahead: it wrote the
letter while its own record held the option as unset, and then a blank as a literal with a quantifier (`(?x) *`),
which the parser rightly refuses, as PCRE2 does. A named rule can carry a generation-side gate, which an inline
alternative cannot; with the gate the generator writes another option letter. The parser is not concerned: it
reads `(?x)` and `(?xx)` as before, and the rule is certified by a *declared witness*, a text written beside the
rule in the grammar (`@witness: "(?xx)a"`) that the certificate parses and checks for the rule in place of a
generated sample.

**The option `J` leaves a fact (release `1.1.114`, ledger `REGEX-0130`).** Before it reads the options, `modifier_spec` looks ahead for a `J` among the options to set (before any `-`). If there is one it enters the empty rule `dupnames_option_mark`, which records that `J` was set; a later named group may then take a name already used, as PCRE2 allows (see [Atom](rules-atom.md), *Two groups of one name*). The options are then read as before: `spec` and its items are what release `1.1.113` built, `J` among them as the string `"J"`. Since release `1.1.119` (ledger `REGEX-0165`) the record ends where PCRE2 ends it: with the group the option was set in, `(?J:(?<a>x))(?<a>y)`, and with `(?-J)`, `(?J)(?<a>x)(?-J)(?<a>y)`; both are refused (error 143). A reset leaves `J` as it was, because `(?^` unsets `imnrsx` and nothing else: `(?J)(?^)(?<a>x)(?<a>y)` is accepted. `J` is a rule of its own (`modifier_dupnames_letter`) so that the grammar's certificate has a sample that sets it.

**The option `n` takes the number from a plain group (release `1.1.119`, ledgers `REGEX-0163` and `REGEX-0125`).** Under `n` a parenthesis written `(…)` groups and captures nothing; only a named group captures. `nmode_mark` records the option the way `x` is recorded, so it ends with the group it was set in, `(?-n)` unsets it, and `(?^)` unsets it unless its letters set it again. The tree does not say it: the group is still a `capturing_group` node, as it is written, and the option stands in `spec` as the string `"n"`. **A consumer that numbers groups skips a `capturing_group` that stands under `n`.** What the parser does with the option is judge a reference: `(?n)(a)\1` is refused as PCRE2 refuses it (error 115), `(?n)(a)(?<x>b)\1` is accepted, and `(?n:(a))(b)\1` names `(b)`. The letter is a rule of its own, with the same string in the tree, so that PGEN's sample generator can leave it out: it does not know yet that its own plain groups lose their numbers.

| Field | Value | Meaning |
|---|---|---|
| `reset` | `true` / `false` | `true` iff the `^` reset form was used (`(?^...)` — PCRE2 "unset everything, then set") |
| `seq` | `{set, unset}` object, or `[]` | the modifier items; `[]` when the reset form has no trailing seq (`(?^)`) |
| `seq.set` after a reset | array of items | since release `1.1.112` (`REGEX-0127`) the default profile reads after `(?^` the options to set and refuses a `-` (`(?^-i)`, `(?^x-i)`: PCRE2's error 194), so `seq.unset` is `[]` there; `relaxed` reads a whole sequence as before |
| `seq.set` | array of items | items before the `-` |
| `seq.unset` | array of items | items after the `-`; empty when there is no `-`, and since release `1.1.121` also when nothing follows it (ledger `REGEX-0175`; a second `-` stays refused, PCRE2's error 194) |

Each item in `set` / `unset` is one of:

- a **plain string** — a single modifier letter (`"i"`, `"m"`, `"s"`, `"U"`, `"J"`,
  `"n"`, `"r"`, `"x"`) or the doubled `"xx"` (PCRE2 extended-more mode);
- an **ASCII-restrict object** `{"char": "a", "restrict": <letter>}` for the
  `a`-with-restriction forms (`(?aD)` → `{"char":"a","restrict":"D"}`; restrict ∈
  `D S W P T`). A bare `a` (no restriction letter) emits with `"restrict": []`.

> **The options `x` and `xx` are applied (ledgers `REGEX-0140` and `REGEX-0141`, released in
> `1.1.117`).** The item returned for an option setting is unchanged. What changed is the reading of
> the text that follows it:
>
> - Under `x` or `xx`, outside a class, a run of white space is text that PCRE2 ignores, and so are
>   the characters U+0085, U+200E, U+200F, U+2028 and U+2029 (UTF mode is the reference). An
>   unescaped `#` opens a comment that runs to the next newline of the pattern's newline convention
>   (a line feed, or what a start option `(*CR)`, `(*LF)`, `(*CRLF)`, `(*ANYCRLF)`, `(*ANY)` or
>   `(*NUL)` names) or to the end of the pattern.
> - Under `xx`, a space or a tab inside a class is ignored too.
> - Ignored text is no piece and no class member: `(?x)a b` returns the option setting, `a` and `b`;
>   `(?xx)[a b]` returns the members `a` and `b`; `(?x)a +` returns `a` carrying the quantifier.
> - A blank or a `#` after a backslash is a character, and so is one inside `\Q…\E`.
> - The scope is PCRE2's: a setting holds to the end of the group it stands in, `(?x:…)` holds for
>   its body, a setting inside a group ends at the group's `)`, `(?-x)` and a reset `(?^)` unset it,
>   and the branches of a conditional share one scope.
>
> In the grammar the option in force is a fact of the parse, `regex_xmode`, written by the option
> setting and asked where a blank, a `#` or a class member is met (`xmode_on`, `xmode_inclass_on`).
> A comment's text is never parsed as pattern text: `(?x)a # (b`, a newline, ` c` is accepted, and so
> is a comment that holds a bracket or a range out of order. Under `xx` a class that the ignored
> blanks leave empty or out of order is refused under both profiles, as PCRE2 refuses it
> (`(?xx)[ ]`, its error 106; `(?xx)[z - a]`, its error 108). Releases up to `1.1.116` returned the
> option and did not apply it: a blank was a piece or a member, and a comment's text was parsed.

Mixed example — `(?aDx-imr)`:

```json
{ "reset": false,
  "seq": { "set": [ {"char": "a", "restrict": "D"}, "x" ],
           "unset": [ "i", "m", "r" ] } }
```

Unknown letters reject at parse time, so a consumer can trust every item in
`set`/`unset` to be a recognized modifier form.

Consumer extraction:

```rust
fn extract_modifiers(atom: &Value) -> Option<(bool, Vec<Value>, Vec<Value>)> {
    let obj = atom.as_object()?;
    let kind = obj.get("kind")?.as_str()?;
    if kind != "inline_modifiers" && kind != "scoped_inline_modifiers" {
        return None;
    }
    let spec = obj.get("spec")?;
    // absent spec (`(?)`) serializes as []
    let Some(spec_obj) = spec.as_object() else { return Some((false, vec![], vec![])) };
    let reset = spec_obj.get("reset").and_then(|v| v.as_bool()).unwrap_or(false);
    let (mut set, mut unset) = (vec![], vec![]);
    if let Some(seq) = spec_obj.get("seq").and_then(|v| v.as_object()) {
        if let Some(arr) = seq.get("set").and_then(|v| v.as_array()) { set = arr.clone(); }
        if let Some(arr) = seq.get("unset").and_then(|v| v.as_array()) { unset = arr.clone(); }
    }
    Some((reset, set, unset))
}
```

## Historical note

Before the atom-subtree campaign typed this family, both rules emitted raw sequences
(`["(?", <modifier_spec?>, ")"]` and the 5-element scoped form) and consumers walked
the nested `modifier_seq`/`modifier_group` arrays by position. If you maintain code
from that era, migrate to the `kind`/`spec` field reads above — the raw shapes no
longer exist in any released artifact. (See the [Changelog Index](changelog-index.md)
for the release-by-release record.)
