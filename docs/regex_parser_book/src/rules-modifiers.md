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
modifier_spec = "^" ( &dupnames_option_ahead dupnames_option_mark )? modifier_reset_seq?
              | ( &dupnames_option_ahead dupnames_option_mark )? modifier_seq
dupnames_option_mark   = ""                      # emits the fact that `J` was set; builds nothing
dupnames_option_ahead  = dupnames_option_before* "J"
dupnames_option_before = "i" | "m" | "s" | "U" | "n" | "r" | "x" | "a" ascii_restrict_modifier?
modifier_reset_seq = modifier_group !"-"      # the default profile
                   | modifier_seq             # relaxed
modifier_seq  = modifier_group ("-" modifier_group)?
              | "-" modifier_group
modifier_group = modifier_item+
modifier_item  = "a" ascii_restrict_modifier?
               | "x" "x"?
               | modifier_char
ascii_restrict_modifier = "D" | "S" | "W" | "P" | "T"
modifier_char = "i" | "m" | "s" | "U" | modifier_dupnames_letter | "n" | "r"
modifier_dupnames_letter = "J"
```

**The option `J` leaves a fact (release `1.1.114`, ledger `REGEX-0130`).** Before it reads the options, `modifier_spec` looks ahead for a `J` among the options to set (before any `-`). If there is one it enters the empty rule `dupnames_option_mark`, which records that `J` was set; a later named group may then take a name already used, as PCRE2 allows (see [Atom](rules-atom.md), *Two groups of one name*). The options are then read as before: `spec` and its items are what release `1.1.113` built, `J` among them as the string `"J"`. The record is not undone by `(?-J)` or by the end of the group the option was set in (PCRE2 ends it there; `ENGINE-UNIVERSAL-SERVICES.135`). `J` is a rule of its own (`modifier_dupnames_letter`) so that the grammar's certificate has a sample that sets it.

| Field | Value | Meaning |
|---|---|---|
| `reset` | `true` / `false` | `true` iff the `^` reset form was used (`(?^...)` — PCRE2 "unset everything, then set") |
| `seq` | `{set, unset}` object, or `[]` | the modifier items; `[]` when the reset form has no trailing seq (`(?^)`) |
| `seq.set` after a reset | array of items | since release `1.1.112` (`REGEX-0127`) the default profile reads after `(?^` the options to set and refuses a `-` (`(?^-i)`, `(?^x-i)`: PCRE2's error 194), so `seq.unset` is `[]` there; `relaxed` reads a whole sequence as before |
| `seq.set` | array of items | items before the `-` |
| `seq.unset` | array of items | items after the `-` (empty when there is no `-` part) |

Each item in `set` / `unset` is one of:

- a **plain string** — a single modifier letter (`"i"`, `"m"`, `"s"`, `"U"`, `"J"`,
  `"n"`, `"r"`, `"x"`) or the doubled `"xx"` (PCRE2 extended-more mode);
- an **ASCII-restrict object** `{"char": "a", "restrict": <letter>}` for the
  `a`-with-restriction forms (`(?aD)` → `{"char":"a","restrict":"D"}`; restrict ∈
  `D S W P T`). A bare `a` (no restriction letter) emits with `"restrict": []`.

> **The options `x` and `xx` are returned and not applied (ledger `REGEX-0140` and `REGEX-0141`, open
> since 2026-12-07).** The parser returns each option as an item and does not change how it reads the
> text that follows. Under `x` or `xx` PCRE2 reads an unescaped `#` outside a class as a comment that
> runs to the next newline; the parser reads the comment's text as pattern text, so a comment that
> holds an unbalanced parenthesis or bracket, or a range out of order, is refused (`(?x)a # (b`, a
> newline, ` c`). Under `x` PCRE2 also ignores white space outside a class, and the parser returns a
> blank as a piece of its own: `(?x)a +` returns `"a"` and then a space that carries the quantifier,
> where PCRE2 reads `a+` (a wrong tree, found 2026-12-08, the same entry `REGEX-0140`).
> Under `xx` PCRE2 also ignores an unescaped space and tab inside a class; the parser
> returns the blank as a member (`(?xx)[a b]` returns `"a", " ", "b"`, a wrong tree) or takes it for
> the end of a range (`(?xx)[a- z]` is refused). Until the release that repairs both: keep the text of
> a `#` comment free of parentheses and brackets, or write `(?#…)`; under `x`, no blank and no comment
> between an item and its quantifier; no blank inside a class under `xx`. The repair changes the tree
> of a class that holds a blank under `xx`, and of every pattern that holds a blank outside a class
> under `x`: an ignored blank or comment will be no piece at all, and a quantifier will be on the
> item PCRE2 gives it to (agreed with RGX on 2026-12-08). The contract will carry the tree before
> and after.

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
