# Grammar and Scope

This chapter is the precise statement of what the return-annotation language accepts, derived directly
from `grammars/return_annotation.ebnf` (version `2.0.0`).

## Entry and normalization

An annotation is, in full form, an optional arrow followed by an expression:

```ebnf
return_annotation := arrow expression
                   | arrow
                   | expression

arrow := '->'
```

The entry rule carries no return annotation. A rule-level `-> $2` that this page used to show after it was never
applied: the frontend dropped it, and `EBNF-FRONTEND-SILENT-TRUNCATION.2` removed it from the grammar (2026-09-03),
since `$2` is out of range for two of the three alternatives (corrected here 2026-12-22, `ANNOTATION-CONTRACT.14`).

Before parsing, the host normalizes the input (this is the behavior captured in
`grammars/builtin_return_annotation.ebnf` for the bootstrap backend):

1. trim leading layout: the white space ` `, tab, line feed and carriage return, and the grammar's comments
   (`/* … */`, `// …`, `# …`), which may also stand between any two tokens of a template, a reference's included;
2. if the input starts with `->`, strip that prefix;
3. trim leading/trailing layout;
4. if the result is empty, return **passthrough**.

So, inside the annotation parser, the first two of these are equivalent. Each gives *passthrough*, the rule's
default value: a one-element body gives that element, and a longer body gives all its children (the
specification's *The Shape of a Rule's Result*, item 1). The third is not the same:

```text
->            # bare arrow: passthrough
              # empty (no annotation body): passthrough
-> $1         # the first element only; the same as passthrough only for a one-element body
```

> ⚠️ **In a grammar, a bare `->` is refused.** `r := "a" "b" ->` is refused when the grammar loads, with "no
> return template follows `->`", on both backends (measured 2026-12-22, `ANNOTATION-CONTRACT.2`). The grammar's
> loader refuses it before the normalization above is reached. Write no arrow for the default return.

> **Passthrough** is the implicit default a rule gets when it has **no** explicit `-> …` and its body
> is a single element. A body of several elements returns all of its children, in order. The platform book's grammar-author guidance covers the full implicit-return
> policy (single-element body → synthetic `$1`; multi-element sequences and quantified bodies are
> *not* given an implicit `$1`). This book documents the language you write *inside* `-> …`.

## The expression hierarchy

Everything after the arrow is one **expression**. The grammar lists the expression forms from most specific
to most general. It declares no `@branch_policy`, so a choice takes its longest alternative, the default
`longest_match` (corrected 2026-12-22, `ANNOTATION-CONTRACT.8`, where this sentence called it an ordered choice):

```ebnf
expression := flat_spread_expression      # $x**
            | spread_expression           # $x*
            | extraction_expression       # $x::N , $x::first , $x::last (with optional *)
            | property_access_expression  # $x.field
            | array_access_expression     # $x[i]
            | primary_expression

primary_expression := object_literal          # { … }
                    | array_literal           # [ … ]
                    | matched_text_reference  # $text
                    | positional_reference    # $1, $2, $42, $0
                    | string_literal          # "…"  or  '…'
                    | number_literal          # 42, -2.5
                    | boolean_literal         # true, false
                    | null_literal            # null
                    | identifier              # bare name (used as a target/key)
                    | '(' expression ')'      # grouping
```

Each family has its own chapter:

- references and literals → [References and Literals](references-and-literals.md);
- objects and arrays → [Objects and Arrays](objects-and-arrays.md);
- the `::` / `*` / `**` / `.` / `[…]` operators → [Operators](operators.md).

## Why the longer form wins

The longest alternative wins, so `$2**` reads as a flatten-spread rather than `$2*` followed by a stray star.
In the same way, `$2::1` and `$1.value` bind as a whole rather than degrading to a plain `$2` or `$1`. The
grammar still lists `flat_spread_expression` (`**`) before `spread_expression` (`*`), and the extraction and
access forms before a bare `positional_reference`, but under the longest match that order does not decide.

## What the language is — and is not

| Accepted | Example |
| --- | --- |
| Passthrough (the rule's default value) | *(empty)*; `->` alone, as this parser's input only (a grammar refuses it) |
| Positional reference | `$1`, `$2`, `$42` |
| Whole-match text | `$text`, `$0` |
| String / number / boolean / null literal | `"node"`, `42`, `-2.5`, `true`, `null` |
| Object / array literal | `{type: "node"}`, `[$1, $2*]`, `{}`, `[]` |
| Extraction | `$2::2`, `$2::first`, `$2::last`, `$2::2*` |
| Spread / flatten-spread | `$2*`, `$2**` |
| Property / index access | `$1.value`, `$1[0]`, `$1.a[0].b` |
| Grouping | `($2)` |

**Not** part of this language (common misconceptions):

- **No arithmetic or binary operators.** Parentheses are *grouping around a single expression* only.
  The `( $1 + $2 )` form that appears in an illustrative comment in the grammar source is **not**
  implemented — `+` is not a token, and `($1 + $2)` does **not** parse. Use grouping only to make
  precedence explicit (e.g. `($2)*`).
- **No function calls, no conditionals, no string concatenation.** Reshaping is structural
  (objects/arrays/references/extraction/spread), not computational. Per-element value transforms live
  in the *grammar* via `@transform`, not in the return annotation.
- **No escape decoding in string literals.** The value is the text between the quotes, as written
  (see [References and Literals](references-and-literals.md)).

**A template outside this language is an error.** This grammar is the one definition of a template, for every parser PGEN
generates. Since 2026-12-17 the generator refuses a grammar file that holds another one, and writes no parser:

```text
Error: the return template `$1 + $2` is refused by grammars/return_annotation.ebnf: …
```

Until then it printed a warning, dropped the template, and generated a parser whose rule returned its raw match.
