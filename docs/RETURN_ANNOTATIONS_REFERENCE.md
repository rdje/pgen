# Return Annotations Reference Guide

> **A guide to return annotations in the PGEN parser generator.** It explains the normative contract,
> `docs/reference/PGEN_ANNOTATION_NORMATIVE_SPEC.md`. Where the two differ, the specification decides (decided
> 2026-12-22, `ANNOTATION-CONTRACT.1`). The points still being settled are listed in `docs/tasks/ANNOTATION-CONTRACT.md`.

**Status:** Return annotations are implemented in the Rust AST pipeline and fully supported by the tracked return-annotation proof stack. Broad cross-grammar adoption still varies by parser family, but the feature itself is no longer just a design-stage concept.

Return annotations are a powerful feature that allows you to transform the raw parse tree into meaningful data structures. This document serves as the complete reference for understanding, writing, and debugging return annotations.

## Table of Contents

1. [Introduction](#introduction)
2. [Basic Concepts](#basic-concepts)
3. [Syntax Reference](#syntax-reference)
4. [Positional References](#positional-references)
5. [Arrays and Spreading](#arrays-and-spreading)
6. [Objects and Properties](#objects-and-properties)
7. [Quantified Groups and Extraction](#quantified-groups-and-extraction)
8. [Bootstrap Mode Support](#bootstrap-mode-support)
9. [Advanced Patterns](#advanced-patterns)
10. [Common Pitfalls](#common-pitfalls)
11. [Migration Guide](#migration-guide)
12. [Implementation Details](#implementation-details)

---

## Introduction

Return annotations transform parse results at parse time, eliminating the need for separate AST transformation passes. They are specified using the `->` operator after rule definitions.

### Quick Example
```ebnf
# Without return annotation - returns raw parse tree
identifier := /[a-zA-Z_]\w*/

# With return annotation - returns just the matched text
identifier := /([a-zA-Z_]\w*)/ -> $1
```

### Why Return Annotations Matter

1. **Simplify AST construction** - Build the exact data structure you need
2. **Reduce post-processing** - Transform data during parsing, not after
3. **Self-documenting grammar** - The return structure is visible in the grammar
4. **Type-safe generation** - Generate parsers with predictable return types

---

## Basic Concepts

### The Arrow Operator (`->`)

The `->` operator separates the pattern from its return annotation:

```ebnf
rule_name := pattern -> return_annotation
```

### Implicit Passthrough

When no return annotation is specified, a rule or alternative whose body is one element returns that element (an implicit `-> $1`). A body of several elements returns all of its children, in order: `r := "a" "b"` gives `["a", "b"]`, and `r := num "+" num` gives `["1", "+", "2"]` for `1+2`. A bare `->` with nothing after it is refused when the grammar loads ("no return template follows `->`"). This is item 1 of the specification's *The Shape of a Rule's Result* (`docs/reference/PGEN_ANNOTATION_NORMATIVE_SPEC.md`), measured on both backends; corrected 2026-12-22, `ANNOTATION-CONTRACT.2`, where this paragraph said the implicit `-> $1` applies to every rule.

> ⚠️ A left-recursive alternative with no `->` returns its left operand only today: `e := e "+" num | num` gives `"1"` for `1+2+3` (`ENGINE-UNIVERSAL-SERVICES.199`). Give each left-recursive alternative its own template until that leaf lands.

**For regex patterns:**
```ebnf
# These are equivalent:
simple_token := /regex/
simple_token := /regex/ -> $1

# $1 returns the whole match or first capture group
```

**For terminal alternatives:**
```ebnf
# These are equivalent:
simple_choice := "option1" | "option2"
simple_choice := ("option1" | "option2") -> $1

# Both branches return their matched text
```

### Return Annotation Scoping Rules

**CRITICAL**: Return annotations (`->`) attach to **branches**, not rules. Understanding this is essential for correct grammar writing.

#### Branch-Level Attachment

```ebnf
# ❌ WRONG: Only the last branch (C) gets the annotation
RULE := A | B | C -> annotation

# ✅ CORRECT: All branches get the annotation  
RULE := (A | B | C) -> annotation
```

#### Default Annotations

**For terminal rules/simple patterns**: Each branch gets the default `-> $1` implicitly:
```ebnf
# These are ALL equivalent for terminals:
RULE := "terminal1" | "terminal2"
RULE := "terminal1" | "terminal2" -> $1
RULE := ("terminal1" | "terminal2") -> $1

# Regex patterns work the same way:
RULE := /pattern1/ | /pattern2/
RULE := /pattern1/ | /pattern2/ -> $1
```

**For complex sequences**: Each branch needs explicit annotation to specify collection behavior:
```ebnf
# Complex branches need explicit annotations:
complex_rule := (A B C) -> [$1, $2, $3]     # Collect as array
               | (X Y) -> {first: $1, second: $2}  # Collect as object
               | Z -> $1                          # Simple passthrough
```

#### Per-Branch Annotations

For different annotations per branch, specify them individually:

```ebnf
# Different behavior per branch
RULE := A -> "branch_a"
       | B -> {type: "branch_b", value: $1}  
       | C -> [$1, $2, $3]
```

#### Common Mistakes

```ebnf
# ❌ Only C gets the annotation (A and B get default $1)
RULE := A | B | C -> custom_annotation

# ❌ Grouping branch with annotation is NOT supported
RULE := A | B | (C -> annotation)

# ✅ All branches get the same annotation
RULE := (A | B | C) -> annotation

# ✅ Only C gets the annotation (explicit)
RULE := A | B | C -> annotation

# ✅ Terminal rules work without any annotations (implicit -> $1)
RULE := "terminal1" | "terminal2"
```

#### When Parentheses Are Needed

- **Multiple branches with same annotation**: Use `(A | B | C) -> annotation`
- **Complex sequences**: Use explicit annotations to control collection behavior
- **Terminal alternatives**: Parentheses optional when using default `-> $1`

---

## Syntax Reference

### Core Return Types

| Syntax | Description | Example |
|--------|-------------|---------|
| `$N` | Positional reference to Nth element | `$1`, `$2`, `$3` |
| `"string"` | String literal | `"array"`, `"object"` |
| `number` | Number literal, read exactly: an integer is an `i64` (`9007199254740993` stays exact), a float a finite `f64`, written as an integer when it is whole (`1.0e3` gives `1000`). A float needs a fractional part (`1e3` is refused). A literal that does not fit, `9223372036854775808` or `1.0e400`, refuses the grammar at load, and so does an index `$N` past `i64` or `::N` past `usize` (`ANNOTATION-CONTRACT.15`) | `42`, `3.14`, `0`, `-2` |
| `true`/`false` | Boolean literal | `true`, `false` |
| `null` | Null literal: JSON `null` in the tree (`{min: $1, max: null}` gives `"max": null`) | `null` |
| `[...]` | Array construction | `[$1, $2]` |
| `{...}` | Object construction | `{type: "node", value: $1, optional: null}` |
| `identifier` | A bare identifier is a string (`-> node_kind` gives `"node_kind"`, `{kind: node_kind}` gives `{"kind": "node_kind"}`) | `node_kind` |

**A child without `->`, inside a value.** A reference is written as the child's own value, by the default return:
a terminal is its text (`r := "a" "b" -> {x: $2}` gives `{"x": "b"}`), a sequence is the list of its children (with
`pair := "b" "c"`, `r := "a" pair -> {x: $2}` gives `{"x": ["b", "c"]}`), and a choice is the chosen alternative's
value. Measured on both backends 2026-12-22; the specification's *The Shape of a Rule's Result*, items 6 and 10
(`ANNOTATION-CONTRACT.7`, `.11`).

### Special Operators

| Operator | Description | Example |
|----------|-------------|---------|
| `*` | Spread operator (single-level) | `$2*` spreads all elements of $2 |
| `**` | Flatten-spread (recursive one-level unwrap) | `$2**` spreads $2 and unwraps each child whose content is itself Sequence/Quantified |
| `::` | Extraction operator | `$2::3` extracts element 3 from each in $2 |
| `.` | Property access | `$1.value` accesses the value property |
| `[N]` | Array indexing | `$1[0]` accesses first element |

---

## Positional References

Positional references (`$N`) refer to elements in the parsed sequence, using **1-based indexing**.

### Basic Positional References

```ebnf
# Pattern with 3 elements
pair := key ':' value -> {key: $1, value: $3}
#       $1   $2  $3

# Pattern with whitespace
spaced := word /\s+/ word -> [$1, $3]
#         $1    $2    $3
```

### Counting Elements

Each element in the pattern gets a position number:

```ebnf
complex := '(' identifier operator number ')' -> {
    op: $3,      # The operator
    left: $2,    # The identifier  
    right: $4    # The number
}
# Positions: $1='(', $2=identifier, $3=operator, $4=number, $5=')'
```

### Important Notes

- **Whitespace patterns count**: `/\s*/` is an element and gets a position
- **Literals count**: Every quoted string gets a position
- **Groups count as one**: `(a b c)` is one element, not three
- **A reference past the alternative refuses the grammar.** An alternative that is not a sequence (`r := "a"`) is
  one element, `$1`. `pair := key ':' value -> {v: $4}` refuses the grammar when it loads: "the return template
  `{v: $4}` of rule 'pair', alternative 1, reads $4, and that alternative has 3 parts, `$1` to `$3`". So does an
  extraction past its group: `$2::3*` on `item (',' item)*`, whose group has two parts. Until 2026-12-22 the tree
  held `"<invalid_sequence_access>"` (`ANNOTATION-CONTRACT.15`).
- **There are no labeled elements.** A reference names a position (`$2`) or a field of the rule's own template
  (`$min` with `-> {min: $2, max: $4}`). `min:number` in a rule body is refused when the grammar loads ("`:number …`
  is no element of the notation"; measured 2026-12-22).

### Whole-Match Text — `$text` (alias `$0`)

`$text` (and its alias **`$0`**) returns the rule's **entire matched source text** as a single string
`Terminal`, regardless of the body's internal structure. It is the native, Rust-regex-free equivalent
of a `/.../`-with-capture. This mirrors the **Perl5 convention** — `$0` is the whole match,
`$1`..`$N` are the captured children:

```ebnf
# Build a multi-character token from single-char rules and recover it as ONE flat string:
octal_digits := octal_digit+            -> $text     # "777", not ["7","7","7"]
hex_escape   := 'x' hex_digit hex_digit -> $0        # "xFF"  ($0 == $text)
```

Use `$text`/`$0` when a quantified or multi-element body must yield the matched substring as a string
(the shape a `/.../` capture used to produce) instead of the structured `Quantified`/`Sequence` a
bare `$1`/passthrough would yield. Codegen emits `ParseContent::Terminal(&input[start..end])` for the
rule's span — no `regex` engine, no allocation. Any index-0 spelling (`$0`, `$00`, `$+0`) is the
whole match.

> **Composition rule.** The whole match is a *flat string with no children*, so you may use `$text`/`$0`
> only as a **base value** (bare, or inside `[...]`/`{...}`). Composing extraction/accessor on it —
> `$0::first`, `$0.field`, `$0[i]` — is a **semantic error** (`E_RET_WHOLE_MATCH_NOT_COMPOSABLE`):
> there is no "0th child" to index, since `$0` *is* the whole thing. Use `$1`..`$N` to compose on a
> captured child.

> Introduced by REGEX-SELF-HOSTING.3 (`$text`) / .3a (`$0` alias) to let a grammar drop `/.../` and
> still emit clean string payloads.

---

## Arrays and Spreading

### Array Construction

Arrays are created using square brackets:

```ebnf
# Simple array
list := item item item -> [$1, $2, $3]

# Mixed types
mixed := number identifier string -> [$1, $2, $3]
```

### Spread Operator (`*`)

The spread operator unpacks array/sequence contents:

```ebnf
# Spreading a quantified group
items := first rest* -> [$1, $2*]
# If rest matches [a, b, c], result is [first, a, b, c]

# An iteration of several elements stays whole, separators included (measured on both backends):
l := num ("," num)* -> [$1, $2*]
# Input: "1,2,3"   Result: ["1", [",", "2"], [",", "3"]]
l := num ("," num)* -> [$1, $2::2*]
# Input: "1,2,3"   Result: ["1", "2", "3"]   (extract the items, then spread)

# Combining spreads
merged := list1 list2 -> [$1*, $2*]      # the spread syntax
```

`*` and `**` are the only spread suffixes. `$N+`, `$N?` and `[...$1]` are refused when the grammar loads, by the
interpreter and by code generation alike: "the return template `[$1, $2+]` is refused by
grammars/return_annotation.ebnf" (measured 2026-12-22, `ANNOTATION-CONTRACT.14`).

`*` does NOT recursively unwrap. If the spread base contains nodes whose `content` is itself `Sequence`/`Quantified`, those nested wrappers stay intact in the resulting array — each pushed element keeps its own structure. Use `**` if you need one extra level of unwrapping.

### Flatten-Spread Operator (`**`)

`**` is the recursive-spread variant. It spreads like `*` and additionally unwraps any pushed child whose `content` is itself `Sequence`/`Quantified`, pushing that wrapper's children inline (one level of recursion only).

Use `**` when a child rule may produce *either* a single value *or* an array of values that should appear flat under the parent's accumulator.

```ebnf
# Canonical motivating case (from grammars/regex.ebnf, PGEN-RGX-0074):
# `piece` has two branches — one returns a single piece object, the other
# returns an array of piece objects. `concatenation` flattens both shapes
# uniformly so consumers see a flat array regardless of which branch matched.
concatenation = piece+ -> [$1**]

piece = piece_quoted_run_quantified -> $1
      | atom quantifier? -> {type: "piece", atom: $1, quantifier: $2}

piece_quoted_run_quantified
   = "\\Q" quoted_run_inner_piece* quoted_literal_char "\\E" quantifier
   -> [$2**, {type: "piece", atom: $3, quantifier: $5}]
```

#### When `*` vs `**`

- `*`: the spread base's iterations are themselves your final array elements. This is the common case (e.g. `(',' item)*` extracted-and-spread).
- `**`: only when one of the iterations may itself wrap another array of items that need to flatten. `**` is more powerful but you should not reach for it preemptively — `*` is the correct default.

#### Bootstrap caveat

The hand-written bootstrap parser in `rust/src/ast_pipeline/unified_return_ast.rs::parse_bootstrap` historically parses `$N**` as nested `Spread(Spread($N))` — semantically different from `FlattenSpread`. Bootstrap-chain grammars (`return_annotation.ebnf`, `semantic_annotation.ebnf`, `builtin_*.ebnf`) do not use `**`, so this divergence is benign. If a future bootstrap grammar needs `**`, the bootstrap parser will need to be aligned in a separate slice.

### Nested Arrays

Arrays can contain any return expression:

```ebnf
matrix := row row row -> [
    [$1],
    [$2],
    [$3]
]

nested := item (',' item)* -> [$1, [$2*]]
```

---

## Objects and Properties

### Object Construction

Objects are created using curly braces with key-value pairs:

```ebnf
# Simple object
node := type ':' value -> {type: $1, value: $3}

# Multiple properties
detailed := name age city -> {
    name: $1,
    age: $2,
    location: $3
}
```

### Property Keys

Property keys can be:
- **Identifiers**: `{type: $1}`
- **String literals**: `{"type": $1}` 
- **Computed** (future): `{[$1]: $2}`

### Nested Objects

Objects can contain any return expression:

```ebnf
person := name address -> {
    name: $1,
    address: {
        street: $2.street,
        city: $2.city
    }
}
```

---

## Operators and their levels (`@operator_levels`)

A rule may be written as a standard writes its operators, left-recursive, with the levels declared once
(`ENGINE-UNIVERSAL-SERVICES.168`):

```ebnf
@operator_levels: ["left: power", "left: star slash", "left: plus minus", "right: conditional", "right: implies"]
expr := expr op expr                -> {kind: "binary", op: $2, left: $1, right: $3}
      | expr "?" expr ":" expr      -> {kind: "conditional", condition: $1, then_expr: $3, else_expr: $5}
      | num                         -> $1
op := "**" -> {kind: "power"} | "*" -> {kind: "star"} | "/" -> {kind: "slash"}
    | "+" -> {kind: "plus"} | "-" -> {kind: "minus"} | "->" -> {kind: "implies"}
```

`1 + 2 * 3` gives `{kind: "binary", op: {kind: "plus"}, left: "1", right: {kind: "binary", op: {kind: "star"}, …}}`, and
`1 -> 2 ? 3 : 4` gives `1 -> (2 ? 3 : 4)`.

- The first level binds tightest. `left` groups `a - b - c` as `(a - b) - c`, `right` groups `a -> b -> c` as `a -> (b -> c)`.
- A rule may name another rule instead of a list, `@operator_levels: expr`, and groups by its table. Several chains of one
  language, an expression and a constant expression for example, then keep one table.
- An alternative finds its level by the `kind` its own template writes (`conditional` above), or else by the `kind` its
  first part after the rule returns (`op`). Every `kind` that part can return must stand on one level; the generator
  refuses the grammar otherwise, and names the kind.
- An alternative that ends in the rule, `expr op expr`, takes as its right operand what the grouping gives it. One that
  does not, `expr "!"`, is a postfix operator of its level.
- The rule is read as `operand step*`, as every left-recursive rule is, so this costs no more than a chain. A rule
  without the directive is folded from the left as before.

The tie directives `@priority`, `@precedence` and `@associativity` do not group a chain; they choose between
alternatives of equal length (`docs/reference/PGEN_ANNOTATION_NORMATIVE_SPEC.md`, *Semantic Leverage Contract*).
Without `@operator_levels`, `expr := expr op expr | num` reads `1-2-3` as `(1-(2-3))`, and `@associativity: right` or
`@precedence` changes nothing there (measured 2026-12-22). `@operator_levels` alone groups the chain.

## Quantified Groups and Extraction

This is where return annotations become incredibly powerful.

### Understanding Quantified Groups

When a quantified group contains a sequence, each repetition includes all elements in that sequence:

```ebnf
# Pattern with quantified group
index_list := index (',' /\s*/ index)*
#             $1     $2 (entire quantified group)

# Each repetition of $2 contains 3 elements:
# [1] ','
# [2] /\s*/  
# [3] index  <-- Often we want just these
```

### Extraction Operators

Use the double colon operator (`::`) to extract specific elements from quantified groups:

```ebnf
# Extract the third element (the index; indices count from 1) from each repetition
index_list := index (',' /\s*/ index)* -> [$1, $2::3*]

# Without spreading (keeps as nested array)
index_list := index (',' /\s*/ index)* -> [$1, $2::2]

# Extract last element from each repetition
items := item (sep meta data)* -> [$1, $2::last*]
```

#### How It Works

On a repeated group (`*`, `+`, `{m,n}`):

- `$2::1` - Extract first element from each repetition (array index 0)
- `$2::2` - Extract second element from each repetition (array index 1)
- `$2::1*` - Extract first element and spread into parent array
- `$2::first` - Extract first element from each repetition
- `$2::last` - Extract last element from each repetition

On an optional group (`?`) there is at most one occurrence, so the result is the element itself and no list:

```ebnf
declaration := name ( '=' value )? -> {name: $1, value: $2::2}
# Input: "a = 5"   Result: {name: "a", value: "5"}
# Input: "a"       Result: {name: "a", value: []}
```

A group without a quantifier, `( '=' value )`, gives the element in the same way. `[]` is what `$2` alone gives for an absent group too. ⚠️ If the element may be empty itself, as in `( '(' args? ')' )?`, then an absent
group and an empty one look alike. Put such a group into a rule of its own, with a named field: `arguments := '(' args? ')' -> {items: $2}`.

`::` needs a group of several parts without alternatives. Anything else, such as `name::2` on a rule, is refused by `--lint-grammar`
(`slice_base`). Until `ENGINE-UNIVERSAL-SERVICES.167` an optional group, and a group without a quantifier, put the text `<not_quantified>` into the tree.

### Extraction Examples

```ebnf
# Extract the third element (the item) from each repetition: the group has three, ',' /\s*/ item
list := item (',' /\s*/ item)* -> [$1, $2::3*]
# Input: "a, b, c, d"
# Result: ["a", "b", "c", "d"]
# (Corrected 2026-12-22, ANNOTATION-CONTRACT.6: this example used ::4*, past the group's three
# elements, which gives ["a"] with no diagnostic; ANNOTATION-CONTRACT.15 makes it an error.)

# Keep extracted elements as nested array
grouped := item (',' item)* -> [$1, $2::1]
# Input: "a, b, c"
# Result: ["a", [",", ","]]

# Extract from complex patterns
params := param (',' param)* -> {
    params: [$1, $2::2*]  # Extract second element (param) from each repetition
}
```

---

## Bootstrap Mode Support

The bootstrap parser supports an essential subset of return annotation features for self-hosting.

### Supported Features

```ebnf
# Positional references
simple := a b c -> $2

# Arrays with spreading
list := first rest* -> [$1, $2*]

# Simple objects (≤3 properties)
node := type value -> {type: $1, value: $2}

# Basic extraction with double colon operator
indices := num (',' num)* -> [$1, $2::2*]

# String literals
constant := anything -> "fixed_value"
```

### Bootstrap Mode Limitations

- Nested objects limited to depth 1
- Maximum 3 properties per object  
- Complex property access chains not supported
- Only `::` extraction operator supported

These limits are the bootstrap parser's, which reads only the bootstrap-chain grammars. A user grammar's templates are
read by the generated return-annotation parser, which has none of them. Measured on the interpreter (2026-12-22):
`{p: $1, q: $2, r: $3, s: {t: $4, u: {v: $1}}}`, four properties nested three deep, gives the tree as written.

---

## Planned Features

### Conditional Returns
```ebnf
value := number | string | 'null' -> $1 ? $1 : "default"
```

### Computed Property Names  
```ebnf
pair := key '=' value -> {[$1]: $2}
```

### Transform Functions
```ebnf
number := /\d+/ -> parseInt($1)
upper := /\w+/ -> toUpper($1)  
```

---

## Implementation Details

### AST Node Types

Return annotations are parsed into a unified AST with these node types:

```rust
enum UnifiedReturnAST {
    // Basic types
    PositionalRef { index: usize },
    StringLiteral { value: String },
    NumberLiteral { value: f64 },
    BooleanLiteral { value: bool },
    
    // Collections
    Array { elements: Vec<UnifiedReturnAST> },
    Object { properties: HashMap<String, Box<UnifiedReturnAST>> },
    
    // Operators
    Spread { base: Box<UnifiedReturnAST> },          // $N* — single-level
    FlattenSpread { base: Box<UnifiedReturnAST> },   // $N** — recursive one-level
    PropertyAccess { base: Box<UnifiedReturnAST>, property: String },
    ArrayAccess { base: Box<UnifiedReturnAST>, index: Box<UnifiedReturnAST> },
    
    // Extraction from quantified groups
    QuantifiedExtraction {
        base: Box<UnifiedReturnAST>,
        extraction_type: ExtractionType,
        target: ExtractionTarget,
    },
    
    // Default
    Passthrough,
}
```

### Code Generation

Return annotations generate runtime code that transforms parse results:

```rust
// For: {type: "object", key: $3, value: $7}
let mut json_obj = serde_json::json!({});
json_obj[r#"type"#] = serde_json::json!(r#"object"#);
json_obj[r#"key"#] = serde_json::json!(
    match &sequence_elements[2].content {
        ParseContent::Terminal(s) => s.to_string(),
        // ... extraction logic
    }
);
// ... etc
```

### Captured Variables

The system tracks available captured variables:

- **Sequences**: `sequence_elements[0]`, `sequence_elements[1]`, etc.
- **Alternatives**: `result` for each branch
- **Quantified**: Special handling for `*`, `+`, `?`

---

## Examples Gallery

### Basic Patterns

```ebnf
# Simple passthrough
identifier := /\w+/ -> $1

# String literal: the group gives "keyword" for both words
keyword := ('class' | 'function') -> "keyword"
# Without the group, -> belongs to the last alternative only:
# 'class' | 'function' -> "keyword" gives "class" for class and "keyword" for function

# Array construction
pair := left right -> [$1, $2]

# Object construction  
node := op arg1 arg2 -> {operation: $1, args: [$2, $3]}
```

### Working with Lists

```ebnf
# Extract items from comma-separated list (::2 is the item; ::1 would be the separator)
list := '[' item (',' item)* ']' -> [$2, $3::2*]

# Build structured result
function_call := name '(' arg (',' arg)* ')' -> {
    name: $1,
    args: [$3, $4::2*]
}
```

### Complex Structures

```ebnf
# Parse key-value pairs
object := '{' pair (',' pair)* '}' -> {
    type: "object",
    pairs: [$2, $3::2*]
}

# Extract from nested patterns
statement := 'if' '(' condition ')' block 'else' block -> {
    type: "if_else",
    condition: $3,
    then_block: $5,
    else_block: $7
}
```

---

## Quick Reference

### Syntax Summary

| Pattern | Description | Example |
|---------|-------------|----------|
| `$N` | Position reference | `$1`, `$2`, `$3` |
| `[...]` | Array | `[$1, $2]` |
| `{...}` | Object | `{key: $1, val: $2}` |
| `*` | Spread (single-level) | `$2*` |
| `**` | Flatten-spread (recursive one-level unwrap) | `$2**` |
| `::` | Extract from quantified | `$2::1*` |
| `"..."` | String literal | `"keyword"` |

---

## File Locations

- **Grammar**: `grammars/return_annotation.ebnf`
- **Implementation**: `rust/src/ast_pipeline/unified_return_ast.rs`
- **Proof gate**: `rust/scripts/return_annotation_support_gate.sh`
- **Round-trip / parser test spine**: `rust/src/test_runner/round_trip_tests.rs`
- **Bootstrap parser**: `rust/src/ast_pipeline/unified_return_ast.rs`

## Historical Architecture Notes

This document now subsumes the most useful surviving content from:

- `docs/RETURN_ANNOTATION_PARSER.md`
- `docs/return_annotation_self_hosting.md`
- `docs/universal_return_annotation_system.md`

The important retained takeaways are:

- PGEN did prove out self-hosted return-annotation parsing historically, but the active implementation surface is now the Rust AST pipeline plus `grammars/return_annotation.ebnf`.
- The old Perl wrapper/generated-parser split is historical background, not the modern integration contract.
- The notation itself remains intentionally language-agnostic at the semantic level (`$N`, arrays, objects, extraction, spreading), even though the maintained implementation and proof surface are now Rust-first.

---

*This document is a guide to return annotations in pgen. Where it and the specification,
`docs/reference/PGEN_ANNOTATION_NORMATIVE_SPEC.md`, differ, the specification decides.*
