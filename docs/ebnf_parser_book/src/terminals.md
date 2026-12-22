# Terminals

A **terminal** matches literal input text. PGEN's EBNF supports string and character literals, regex
literals, and the native `builtin_any_char` built-ins. This chapter is the authoritative list of what the codegen
actually matches — and one important footgun about character classes.

## String literals

Double-quoted and single-quoted string literals match their contents exactly
(`rust/src/ebnf_frontend.rs`):

```ebnf
kw_module  := "module"
semicolon  := ";"
quote_char := '"'        # a single-quoted literal can hold a double-quote
apostrophe := "'"        # …and vice-versa
```

Both quote styles are first-class and used throughout the shipped grammars. Choose whichever avoids
escaping the delimiter (e.g. `'"'` for a double-quote, `"'"` for an apostrophe — both appear in
`grammars/regex.ebnf`).

### Raw strings

A raw string `r"…"` matches its contents with **no escape processing** — backslashes are literal:

```ebnf
literal_backslash_d := r"\d"     # matches the two characters backslash, d
```

### Escapes in ordinary strings

Inside an ordinary (non-raw) string literal, double-quoted or single-quoted, the frontend
(`decode_quoted_literal_body`, `rust/src/ebnf_frontend.rs`) reads these escapes:

| Written | Character |
| --- | --- |
| `\n` | line feed (U+000A) |
| `\r` | carriage return (U+000D) |
| `\t` | tab (U+0009) |
| `\f` | form feed (U+000C) |
| `\v` | vertical tab (U+000B) |
| `\\` | a backslash |
| `\"` and `\'` | the quote |
| `\u{h…}` | the character with that code point: one to six hexadecimal digits that name a Unicode scalar value (at most `10FFFF`, no surrogate) |

A backslash before any other character gives that character: `"\q"` matches `q`.

**The code-point escape** (since 2026-12-08) names a character that must not stand raw in a grammar
file: a control code, a line separator, a mark that changes the direction of the text. It is read in
every position of a literal and beside the other escapes. A text that is no code-point escape keeps
the reading of the line above, the letter `u` and what follows it:

| Literal | Matches |
| --- | --- |
| `"\u{41}"`, `"\u{0041}"` | `A` |
| `'\u{0}'` | the character NUL |
| `"a\u{2029}b"` | `a`, the paragraph separator U+2029, `b` |
| `"\u0041"` | the five characters `u0041` |
| `"\u{}"`, `"\u{zz}"`, `"\u{41"` | `u{}`, `u{zz}`, `u{41` |
| `"\u{1234567}"`, `"\u{110000}"`, `"\u{D800}"` | the text after the backslash, as written: seven digits, a value above `10FFFF`, a surrogate |
| `"\\u{41}"` | a backslash, then `u{41}`: a backslash pair is read first |

```ebnf
newline        := "\n"
tab            := "\t"
line_separator := "\u{2028}"
nul            := '\u{0}'
```

> **Corrected on 2026-12-08.** This page said until then that `\uXXXX` (four hexadecimal digits) and
> `\UXXXXXXXX` (eight) were decoded. No version of the frontend decoded them: `"\u0041"` has always
> matched the text `u0041`, and `"\U00000041"` the text `U00000041`. The page did not list `\f` and
> `\v`, which are decoded. The escape with braces is the one that exists.

## Regex literals

A regex literal `/pattern/` matches against a regular expression:

```ebnf
identifier := /[a-zA-Z_][a-zA-Z0-9_]*/
number     := /\d+(\.\d+)?/
ws         := /\s+/
```

Nothing may follow the closing `/`: an option is written inside the pattern, `/(?i)select/`. A `/` inside the pattern is escaped, `/\//`, or
stands in a class, `/[^/]*/`. White space inside the slashes belongs to the pattern, so `/ +/` matches blanks.

Regex literals are where **character classes** (`[abc]`, `[^abc]`), **ranges** (`[a-z]`), and the regex
shorthands (`\d`, `\w`, `\s`, …) live in a PGEN grammar. They are the most concise way to express a
lexical token.

### The pattern dialect

A pattern is written in the syntax of Rust's `regex` crate, which compiles it. Both backends compile it
the same way: as `\A(?:pattern)`, searched in the input from the parse position, so a match must begin
there (read in the code: `with_anchored_regex` in the interpreter, `compile_regex_slot` in a generated
parser). Each row below was read with the interpreter; all 15 gave the predicted verdict
(`docs/tasks/artifacts/engine_universal_services/c194_regex_terminal_probe.py`). In the inputs, `⏎` is a
line break, which the default layout skips before the string terminal `"b"`.

| What the row shows | `document :=` | Input | Verdict |
| --- | --- | --- | --- |
| `$` without `m` holds only at the end of the input | `/a$/ "b"` | `a⏎b` | refused |
| with `(?m)`, `$` holds before a line break | `/(?m)a$/ "b"` | `a⏎b` | accepted |
| `$` holds at the end of the input | `/a$/` | `a` | accepted |
| the first alternative that matches wins, not the longest | `/a\|ab/` | `ab` | refused |
| the longer alternative written first | `/ab\|a/` | `ab` | accepted |
| a lazy quantifier stops at its shortest match | `/a+?/` | `aa` | refused |
| `.` stops at a line break without `s` | `/a.b/` | `a⏎b` | refused |
| with `(?s)`, `.` crosses a line break | `/(?s)a.b/` | `a⏎b` | accepted |
| `\d` is Unicode: ARABIC-INDIC DIGIT THREE, U+0663 | `/\d/` | `٣` | accepted |
| `[0-9]` is ASCII | `/[0-9]/` | `٣` | refused |
| `(?-u:\d)` is ASCII | `/(?-u:\d)/` | `٣` | refused |
| `\w` is Unicode: U+00E9 | `/\w/` | `é` | accepted |
| `^` holds at the parse position (a defect, below) | `"x" /^y/` | `xy` | accepted |
| `\b` sees no text before the parse position (a defect, below) | `"x" /\by/` | `xy` | accepted |
| the control: `\B` at the same place | `"x" /\By/` | `xy` | refused |

So a regex alternation is not a grammar choice: a grammar's `|` reads the longest alternative
(*Rules and expressions*), while a pattern's `|` takes the first one that matches.

#### A pattern matches once

A `/…/` terminal is one token. It is matched once at the parse position, and the regex engine decides
the match. What follows the terminal in the grammar never makes the pattern match again: not shorter,
not longer, and not by another alternative. If what follows fails, the terminal's sequence fails. Inside
one pattern, the engine backtracks as any regex engine does. This is the contract on both backends; a
generated parser makes one search per attempt, as the interpreter does (read in the code).

| What the row shows | `document :=` and its rules | Input | Verdict |
| --- | --- | --- | --- |
| a pattern gives back nothing | `/a+/ "a"` | `aaa` | refused |
| what follows never makes the pattern try another alternative | `name`, with `name := !reserved /[A-Za-z_][A-Za-z_0-9]*/`, `reserved := /(?:else\|elseif)/ !word_continue`, `word_continue := /[A-Za-z_0-9]/` | `elseif` | accepted: `reserved` matched `else`, then failed |
| the control: the longer alternative first | the same, with `/(?:elseif\|else)/` | `elseif` | refused |
| inside one pattern the engine backtracks | the same `name`, with `reserved := /(?:else\|elseif)(?-u:\b)/` | `elseif` | refused |

Read with the interpreter, as the dialect rows above (part 3 of the same probe). A name that is not a
reserved word, written with this in mind, is in *Lookaheads*.

**Refused when the pattern compiles: look-around and backreferences.** `(?=…)`, `(?!…)`, `(?<=…)`,
`(?<!…)` and `\1` are not in the crate's syntax. Write a look-around as a grammar-level `&rule` or
`!rule` (*Lookaheads*). Where a backreference would repeat what an opener chose, as in a closer
`]==]` that must match its opener `[==[`, use the lexical fact idiom of *Quantifiers*, idiom 3.

> ⚠️ **An uncompilable pattern is not yet refused when the grammar loads.**
> - **Today:** the grammar loads, and every attempt at that terminal fails. `--interpret-parse` prints `accepted=false` and
>   exits 1, with the engine's reason inside the verdict line, for example *"look-around, including look-ahead and
>   look-behind, is not supported"*. A generated parser reports *"Invalid regex pattern"* for the attempt, and
>   `--generate-parser` writes the parser all the same.
> - **The check:** `--lint-grammar` refuses such a grammar, with `does NOT COMPILE`, exit 1.
> - **The fix:** `ENGINE-UNIVERSAL-SERVICES.194` makes the grammar refused at load on every door: no `accepted=` line,
>   exit 2, and no generated parser.

> ⚠️ **A defect: `^` and `\b` see no text before the parse position.** The search runs in the input from
> the parse position onward, so `^` holds there, and a leading `\b` treats the parse position as a word's
> edge. A trailing `\b`, as in `/define\b/`, sees the text after it and is right. No shipped grammar
> begins a terminal with `^`, `\b` or `\B`. `ENGINE-UNIVERSAL-SERVICES.194` gives the pattern the whole
> input: `^` will hold only at the start of the input (with `m`, of a line), and `\b` will read the
> character before the parse position.

> **Self-hosting guidance.** The regex grammar (`grammars/regex.ebnf`) deliberately avoids `/…/` literals
> so the generated regex parser does not call Rust's own regex engine (the `REGEX-SELF-HOSTING` campaign).
> For a *general* grammar that is not trying to be regex-engine-independent, `/…/` literals are perfectly
> idiomatic and widely used (e.g. `grammars/systemverilog.ebnf`). If you specifically need to avoid the
> embedded regex engine, prefer string literals and the `builtin_any_char` built-ins below.

## The `builtin_any_char` built-ins

PGEN provides native single-character matchers that need no regex engine
(`rust/src/ast_pipeline/ast_based_generator.rs`). You reference them by name like a rule, but they
are built in — you do **not** define them:

| Built-in | Matches |
| --- | --- |
| `builtin_any_char` | any single UTF-8 character |
| `builtin_ascii_char` | any single ASCII character |
| `builtin_unicode_<CATEGORY>` | one character of a Unicode general category, ASCII included (since 2026-12-17) |

**A character by its category.** The suffix is the short name that the Unicode Standard gives a general category: `L` (a
letter), `LC`, `Lu`, `Ll`, `Lt`, `Lm`, `Lo`, `M`, `Mn`, `Mc`, `Me`, `N`, `Nd` (a decimal digit), `Nl`, `No`, `P`, `Pc`, `Pd`, `Ps`, `Pe`, `Pi`, `Pf`, `Po`, `S`,
`Sm`, `Sc`, `Sk`, `So`, `Z`, `Zs`, `Zl`, `Zp`, `C`, `Cc`, `Cf`, `Co`, `Cn`. An identifier of most modern languages is two of them:

```ebnf
identifier := ( builtin_unicode_L | '_' ) ( builtin_unicode_L | builtin_unicode_Nd | '_' )* -> $text
```

`né`, `日本` and `x٣` are read; `x²`, `€` and `٣x` are not. The tables are those of Unicode 17.0.
A regex terminal such as `/\p{L}/` still reads the Unicode 16.0 tables of its library, and differs on the 4,804 characters that 17.0 added or changed. Another suffix,
`builtin_unicode_Letter` for one, is an undefined name: the linter's error shows the form that exists.

> ⚠️ **The `builtin_` prefix is part of the name, not decoration.** There is no un-prefixed
> `any_char` / `ascii_char` built-in. `grammars/regex.ebnf` defines its *own* ordinary rule named
> `any_char` (`any_char = letter | digit | whitespace | special_char | unicode_char`, line 2239),
> which is why the un-prefixed spelling appears throughout that grammar. Copy it into a grammar that
> does not define it and you get a hard error — measured:
> `[error] … rule 'start' references UNDEFINED rule 'any_char' — codegen emits a never-matching stub`.
> The prefix exists (director 2026-06-07) precisely so a primitive can never be shadowed by a
> same-named grammar rule like that one.

The canonical idiom — used all over `grammars/regex.ebnf` — is "match a run of characters until a
delimiter", combined with a [negative lookahead](lookaheads.md) and the `$text`
[whole-match capture](return-annotations.md):

```ebnf
# match every char up to (but not including) a closing ')'
comment_text := ( !")" builtin_any_char )* -> $text

# a single shorthand escape: backslash already consumed, take the next char
control_escape := "c" builtin_any_char -> {type: "escape", kind: "control", char: $2}
```

This pair plus lookaheads is how a self-hosting grammar expresses "any character except …" without a
character class.

## The complete built-in list

The `builtin_any_char` pair (`AstBasedGenerator::NATIVE_UNRESOLVED_REFERENCE_BUILTINS`) and the categories are the *whole* list:

| Name | What it is |
| --- | --- |
| `builtin_any_char` | the single-UTF-8-character matcher above |
| `builtin_ascii_char` | the single-ASCII-character matcher above |
| `builtin_unicode_<CATEGORY>` | the matchers of a Unicode general category above |

> **This list used to be longer, and every name that left it was hiding a bug.** Until
> `LANG-CAPABILITY-AUDIT.10.4` it also carried `true` and `false`, which compiled to matchers that
> *always succeeded and consumed nothing* — `probe := "T" true "T"` accepted `TT`. Until
> `LANG-CAPABILITY-AUDIT.10.3` it carried `semantic_annotation`, an `@`-to-end-of-line matcher that
> existed only because the EBNF meta-grammar referenced that name without defining it; the entry
> stood in for a broken `include` and, being line-bounded, could not match a multi-line
> `@dispatch: { … }` payload at all. `grammars/ebnf.ebnf` now defines the rule itself, and all
> three names are ordinary undefined references — the linter reports them and codegen emits a
> never-matching stub. If your grammar needs to *parse* annotation lines, define a rule for them,
> the way the meta-grammar does; if it merely needs to *carry* annotations, see
> [Semantic annotations](semantic-annotations.md) — those are read by PGEN, not by your parser.
>
> The reason this matters to *you*, not just to PGEN's maintainers, is the coupling: the linter's
> allowlist **is** this list, so anything on it is invisible to `undefined_references`. A short
> list is a check you can trust.

**Every other undefined name is an error.** A reference to a rule you never defined is reported by
`--lint-grammar` as `undefined_references=N (error)` naming the exact rule and reference, and
codegen emits a never-matching stub plus an unconditional warning — so the production dies loudly
rather than silently.

To match literal words like `true`, quote them. This is what every shipped grammar does:

```ebnf
# ✅ quoted terminals — ordinary, unambiguous, and unrelated to the list above
boolean_literal := ("true" | "false")
```

> **History (`LANG-CAPABILITY-AUDIT.10.4`).** `true` and `false` used to be on that list, and they
> compiled to matchers that **always succeeded and consumed nothing** — `probe := "T" true "T"`
> accepted `TT`, and `--lint-grammar` still reported `undefined_references=0`, because the linter
> consumes the same list as codegen. No tracked grammar referenced either name. Both were removed,
> so those names are now ordinary rule names you may use freely.

## The character-class footgun: `[ … ]` is OPTIONAL, not a class

This is the single most important terminal rule to internalize:

> At the **grammar-element level**, `[ … ]` means **optional** — it is exactly equivalent to `( … )?`.
> It is **not** a character class.

The EBNF frontend lowers a `[` to a group-open `(` and a `]` to a group-close `)` followed by the `?`
quantifier (`rust/src/ebnf_frontend.rs`). So:

```ebnf
# WRONG if you meant "one lowercase letter": a bare `-` is no element of a rule, so
# the grammar is refused. Without the `-`, `[ a z ]` is the optional sequence of the
# two rules `a` and `z`.
maybe := [ a-z ]

# RIGHT — a character class belongs inside a regex literal:
lower := /[a-z]/

# RIGHT — [ expr ] as optional:
signed := [ "-" ] digits        # same as ( "-" )? digits
```

Keep the two `[ … ]` meanings straight:

| Where it appears | Meaning |
| --- | --- |
| grammar-element level (`rule := [ X ] Y`) | **optional** — `( X )?` |
| inside a regex literal (`/[a-z]/`) | a **character class** |
| inside a `-> …` return annotation (`-> [ $1, $2 ]`) | an **array** literal (see [Return Annotations](return-annotations.md)) |

When you see `[]` in `grammars/regex.ebnf`'s return annotations (e.g. `quantifier: []`), that is the
return-annotation **empty array**, not a character class and not an optional — context disambiguates all
three.
