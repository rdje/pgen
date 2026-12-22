# References and Literals

These are the atoms of the return-annotation language: the things you reference from the match, and
the constant values you write inline.

## Positional references — `$N`

A `$` followed by an integer refers to the **Nth captured element** of the rule body (1-based):

```ebnf
positional_reference := '$' integer
-> {type: "positional", index: $2}
```

| You write | Means | Parsed node |
| --- | --- | --- |
| `$1` | the first captured element | `{type: "positional", index: "1"}` |
| `$3` | the third captured element | `{type: "positional", index: "3"}` |
| `$42` | the 42nd captured element | `{type: "positional", index: "42"}` |

The index is the digits as written, a string; the template loader reads it as an `i64` and refuses an index past
that range at load (`ANNOTATION-CONTRACT.15`; until 2026-12-22 a `@transform` read it, and `$99999999999999999999`
became `$0`). Indices count the **top-level elements of the rule body** — a sequence
`a b c` exposes `$1 $2 $3`; what a group or quantifier exposes is covered in
[Operators](operators.md).

An alternative that is not a sequence is one element: `r := "a" -> $1` names the `"a"`. A reference past the
alternative refuses the grammar when it loads, on both backends, with a message that names the rule, the alternative
and its count:

| Rule | Message at load |
| --- | --- |
| `imp := "import" q ("as" id)? -> {path: $2, alias: $4}` | the return template `{path: $2, alias: $4}` of rule 'imp', alternative 1, reads $4, and that alternative has 3 parts, `$1` to `$3` |
| `r := "a" -> $2` | the return template `$2` of rule 'r', alternative 1, reads $2, and that alternative has one part, which `$1` names |

A `$N` counts the same under `.prop`, `[i]` or an extraction (`$3.name` on two parts is refused). Until 2026-12-22
such a reference gave `"<invalid_sequence_access>"` in the tree and a warning under `--trace` only
(`ANNOTATION-CONTRACT.15`). The EBNF meta-grammar's own `import_statement` read `$4` of three parts; it now reads
`$3::2*`.

## Whole-match text — `$text` (and `$0`)

`$text` references the rule's **entire matched source text** as a single string — the native
equivalent of writing a `/…/` capture just to recover the raw span:

```ebnf
matched_text_reference := '$' 'text'
-> {type: "matched_text"}
```

`$0` is an accepted **alias** for `$text`: it parses as `positional_reference` with index `0`, and the
host maps index `0` to the same whole-match-text node. Both lower to `UnifiedReturnAST::MatchedText` in
`rust/src/ast_pipeline/unified_return_ast.rs`.

```text
-> $text      # the whole matched text as one string
-> $0         # identical
```

This is the idiomatic way to return the matched text of a quantified or multi-element body without
keeping the structural tree (introduced by REGEX-SELF-HOSTING so a grammar need not depend on Rust's
regex engine just to recover a span).

## String literals — `"…"` and `'…'`

Either quote style is accepted; the parsed value is the **inner content**, with the surrounding quotes
removed:

```ebnf
string_literal := ('"' string_content_double '"' | "'" string_content_single "'")
-> {type: "string", value: $2}

@glued: true
string_content_double := /[^"]*/
@glued: true
string_content_single := /[^']*/
```

`@glued: true` says that the text begins right behind its quote, so a blank there belongs to it.

| You write | Parsed value |
| --- | --- |
| `"node"` | `{type: "string", value: "node"}` |
| `'x'` | `{type: "string", value: "x"}` |
| `""` | `{type: "string", value: ""}` |
| `" a"` | `{type: "string", value: " a"}` |

Two important constraints:

- **No escape decoding.** The content is matched by `[^"]*` / `[^']*` — every character except the
  closing quote is taken literally. A backslash is a literal backslash; there is **no** `\n`, `\t`, or
  `\"` decoding.
- **No embedded matching quote, and `\"` is not an escape.** Because the content stops at the first
  closing quote, you cannot place a `"` inside a `"…"` string. The annotation language does **not**
  support a `\"` escape: `"a\"b"` is refused on both backends. Until 2026-12-22 the bootstrap backend read it as the
  string `a\"b`, where the generated one refused it (`ANNOTATION-CONTRACT.16`). A string may end with a backslash:
  `["a\", $1]` holds the string `a\` and `$1`. If you need a sentinel that would contain a quote, use the other quote
  form (`'a"b'`) or a plain identifier/text label instead of an embedded-quote string.

Both quote forms produce the *same* typed `{type: "string", value: …}` node. (This was not always
true — see the `string_literal` broadcast fix in [Schema and Versioning](schema-and-versioning.md);
single-quoted strings briefly produced a raw sequence shape. Consumers should expect the typed shape.)

## Number literals — `42`, `-2.5`

```ebnf
number_literal := float -> {type: "number", text: $1}
                | integer -> {type: "number", text: $1}

float := /[-+]?[0-9]+\.[0-9]+(?:[eE][-+]?[0-9]+)?/

integer := /[-+]?[0-9]+/
```

- An **integer** (`42`, `-7`, `+3`) is read as an `i64`, exactly.
- A **float** (`-2.5`, `1.0e9`) is read as a finite `f64`. A float requires a fractional part — `2.` and `.5`
  are not floats; `2` is an integer. The optional exponent (`e`/`E` with optional sign) is supported; `1e3`
  has no fractional part and is refused. A float that is whole is written as an integer: `1.0e3` gives `1000`.

The grammar keeps the literal's text, and the template loader reads it (`ANNOTATION-CONTRACT.15`). A literal that
does not fit refuses the grammar at load, on both backends, and the message names it. Measured 2026-12-22 with
`docs/tasks/artifacts/annotation_contract/number_probe.py`, the same on the interpreter and the generated parser:

| Template | Value in the tree, or the refusal |
| --- | --- |
| `{n: 9007199254740993}` | `9007199254740993`, exact |
| `{n: 9223372036854775807}` | `9223372036854775807` |
| `{n: -9223372036854775808}` | `-9223372036854775808` |
| `{n: 9223372036854775808}` | refused: "the integer literal '9223372036854775808' is outside the 64-bit range, -9223372036854775808 to 9223372036854775807" |
| `{n: 1.0e400}` | refused: "the number literal '1.0e400' is outside the range of a 64-bit float" |
| `{n: $99999999999999999999}` on `ab` | refused: "the reference '$99999999999999999999' is outside the 64-bit range, at most 9223372036854775807" |
| `[$1, $2::99999999999999999999*]` | refused: "the extraction index '::99999999999999999999' is outside the range of a usize, at most 18446744073709551615" |

Until 2026-12-22 three `@transform` lines read these values with `unwrap_or` defaults: an integer past 2^53 was
rounded, one outside `i64` became `0`, `1.0e400` became the string `"inf"`, `$99999999999999999999` became `$0`, the
whole match, and `::99999999999999999999` became `::1`, the separators. None of these said anything.

In the template parser's own tree a number is `{type: "number", text: "42"}` (see [AST Envelope](ast-envelope.md)).
Use number literals for constant fields, e.g. `{min: 0, max: 7}`.

## Boolean and null literals

```ebnf
boolean_literal := 'true' | 'false'
null_literal    := 'null'
-> {type: "null"}
```

- `true` / `false` are boolean literals and lower to native JSON booleans.
- `null` is the language's sixth value type. In a user's tree it is JSON `null`: `r := "a" -> null` gives `null`,
  and `r := "a" -> {min: $1, max: null}` gives `{"max": null, "min": "a"}` (measured 2026-12-22 on both backends,
  `ANNOTATION-CONTRACT.14`). The `{type: "null"}` above is the node the return-annotation grammar's own tree writes
  for the literal, not the value a user's tree holds. Typed-AST shape annotations use `null` to mark an absent or
  unbounded field, for example `{min: $1, max: null}` for an open-ended `{n,}` quantifier in `regex.ebnf`.

## Identifiers

```ebnf
identifier := /[a-zA-Z_][a-zA-Z0-9_]*/
```

A bare identifier is an alphanumeric/underscore name beginning with a letter or underscore.
Identifiers appear in two roles you will actually use:

- as **object property keys** — `{key: $1}` (the `key` is an identifier); see
  [Objects and Arrays](objects-and-arrays.md);
- as the **property name** in property access — `$1.value` (the `value` is an identifier); see
  [Operators](operators.md).
