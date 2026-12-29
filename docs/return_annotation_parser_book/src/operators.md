# Extraction, Spread, and Access Operators

These operators reach *into* a capture and reshape it. They are listed here in the order the grammar
lists them. That order does not decide: a choice in the grammar takes its longest alternative (see
[Why the longer form wins](grammar-and-scope.md#why-the-longer-form-wins)).

## Extraction — `$N::target`

Extraction pulls one element out of a **quantified/group capture**:

```ebnf
extraction_expression := positional_reference '::' extraction_target spread_suffix?
-> {type: "extraction", base: $1, target: $3, spread: $4}

extraction_target := positive_integer   # 1-based index
                   | 'first'
                   | 'last'

positive_integer := /[1-9][0-9]*/   # kept as text; the loader reads a usize and refuses one past it

spread_suffix := '*'
-> "true"
```

- The **base** must be a positional reference (`$N`) — not an arbitrary expression.
- The **target** is a 1-based index (`positive_integer`, i.e. `1`, `2`, … — never `0`), or the keyword
  `first` or `last`.
- An optional trailing `*` marks the extraction as **spread** (`spread` becomes `"true"`).

| You write | Parsed node | Meaning |
| --- | --- | --- |
| `$2::2` | `{type: "extraction", base: $2, target: 2}` | element 2 of `$2` |
| `$2::first` | `{type: "extraction", base: $2, target: "first"}` | first element of `$2` |
| `$2::last` | `{type: "extraction", base: $2, target: "last"}` | last element of `$2` |
| `$2::2*` | `{…, target: 2, spread: "true"}` | element 2 of *each* tuple, then spread |

The canonical use is the **`X (sep X)*` flat-list idiom**: `[$1, $2::2*]` builds a flat list of the
`X`s (see [Objects and Arrays](objects-and-arrays.md)). Here `$2` is the list of `(sep, X)` tuples and
`::2` selects the `X` (index 1 = the separator, index 2 = the item).

An index past the group's parts refuses the grammar when it loads, on both backends: `l := id ("," id)* -> [$1,
$2::3*]` gives "the return template `[$1, $2::3*]` of rule 'l', alternative 1, reads `$2::3*`, part 3 of the repeated
group at $2, and that group has 2 part(s)" (`ANNOTATION-CONTRACT.15`). `::first` and `::last` name no fixed part and
are not checked. An optional group is read the same way: `("as" id)?` with `$3::2*` gives `["ns"]` after `as ns`, and
`[]` without it.

## Spread — `$N*`

```ebnf
spread_expression := spreadable_expression '*'
-> {type: "spread", base: $1}
```

A trailing `*` **spreads** a capture's children into the surrounding accumulator (array or object
member list). `[$1, $2*]` produces a head `$1` followed by the children of `$2`. On a repetition, each
child is one iteration, kept whole: `l := num ("," num)* -> [$1, $2*]` gives `["1", [",", "2"], [",", "3"]]`
for `1,2,3`. A **cons shape** (`[head, [next, …]]`) comes from a rule that calls itself: `l := num "," l ->
[$1, $3*] | num` gives `["1", ["2", "3"]]`. Contrast the flat extraction-spread above. (Corrected 2026-12-22,
`ANNOTATION-CONTRACT.5`, where this paragraph gave a repetition the cons shape; both backends measured.)

```text
-> [$1, $2*]        # head, then one element per iteration of $2
```

## Flatten-spread — `$N**`

```ebnf
flat_spread_expression := spreadable_expression '**'
-> {type: "flat_spread", base: $1}
```

`**` is like `*`, but it **additionally unwraps** any pushed child whose own `content` is a
`Sequence`/`Quantified`, pushing that wrapper's children inline. Use it when a child rule may return
*either* a single value *or* an array of values that must appear flat under the parent's accumulator.

The motivating case is `regex.ebnf`'s `piece` rule: the `\Q…\E quantifier?` branch returns a
`Sequence` of pieces that must flatten into `concatenation = piece+`'s output. A plain `*` would leave
the inner sequence nested; `**` flattens it.

> `$2**` is recognized as one flatten-spread rather than a spread `$2*` followed by a stray `*`, because a
> choice in the grammar takes its longest alternative. The grammar does list `**` before `*`, but under the
> longest match that order does not decide.

## Property access — `$N.field`

```ebnf
property_access_expression := accessor_base '.' identifier
-> {type: "property_access", base: $1, property: $3}
```

Access a named property of a captured (shaped) value: `$1.value` →
`{type: "property_access", base: $1, property: "value"}`.

## Index access — `$N[i]`

```ebnf
array_access_expression := accessor_base '[' expression ']'
-> {type: "array_access", base: $1, index: $3}
```

Access an element by index: `$1[0]` → `{type: "array_access", base: {type: "positional", index: "1"}, index: {type: "number", text: "0"}}`
(read on the interpreter on 2026-12-22). The index is an expression (usually a non-negative integer literal).

## Chaining access

```ebnf
accessor_base := positional_reference
               | property_access_expression
               | array_access_expression
               | '(' expression ')'
```

Because the accessor base may itself be a property/index access, the two access forms **chain**, and
they chain at **unbounded depth**:

```text
-> $1.value             # one hop
-> $matrix[0][1]        # two index hops
-> $a.b[0].c[1].d.e[2]  # mixed property + index, deep
```

This dotted-property + non-negative-integer indexing is a deliberate **subset** — it is *not* full
JSONPath (no wildcards, slices, filters, or descendant selectors).

## Known limitations of spread forms

A few real, tool-confirmed constraints to design around:

- **A flatten-spread mixes with other elements.** On `l := num ("," num)*` and `1,2,3`:

  | Template | Result |
  | --- | --- |
  | `[$2**]` | `[",", "2", ",", "3"]` |
  | `[$1, $2**]` | `["1", ",", "2", ",", "3"]` |
  | `[$2**, $1]` | `[",", "2", ",", "3", "1"]` |

  Measured 2026-12-22 on both backends, with the same tree on each (`ANNOTATION-CONTRACT.14`, cases `m_flat_*` of
  `docs/tasks/artifacts/annotation_contract/both_backends.py`). Until that date this bullet said the mixed forms do
  not work. The separators stay in the list; `[$1, $2::2*]` keeps only the items.
- **Binary-operator / op-chain lists: an inline operator group gives its token.** In a `next (OP next)*` chain, an
  inline alternation as the operator takes none of the rule's templates, so each iteration is the operator's text and
  the operand: `e := num (("+" | "-") num)* -> {first: $1, rest: $2}` gives `{"first": "1", "rest": [["+", "2"],
  ["-", "3"]]}` on `1+2-3` and `{"first": "1", "rest": []}` on `1` (case `p189a` of
  `docs/tasks/artifacts/annotation_contract/point_cases.py`, measured on both backends 2026-12-23). Capture a bare `rest: $2`, not `$2*` / `$2**` /
  `$2::2*`, which drop the pairing of operator and operand.
  - Until `ENGINE-UNIVERSAL-SERVICES.189` (2026-12-23) the rule's annotation was applied again inside the group's first
    alternative and gave `<invalid_sequence_access>`, so this bullet asked for a *named* operator rule (`additive_op :=
    plus | minus`, the `systemverilog.ebnf` `binary_operator` idiom). A named rule is still the way to give the
    operator a template of its own, such as `{kind: "plus"}`.
- **Pure lists use `::N*`.** For a plain `X (sep X)*` list, the flat idiom `[$1, $2::2*]` is the
  correct, supported form (Category A); see [Objects and Arrays](objects-and-arrays.md).
