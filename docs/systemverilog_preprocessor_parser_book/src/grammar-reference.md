# Grammar Reference — Every Rule, Derived from the EBNF

This chapter lists **every rule** of `grammars/systemverilog_preprocessor.ebnf`, the grammar this parser is generated
from, so a downstream consumer can see everything the parser offers: each directive and line form, each lexical piece,
each profile-gated form and each typed AST shape. [Top-Level Rules](rules-top-level.md) is the curated companion: it
groups the shapes a walker dispatches on and explains them. This page is exhaustive and explains nothing it cannot
derive.

## How this page is kept true

Everything between the `BEGIN DERIVED` and `END DERIVED` markers below is **generated** by
`scripts/report_grammar_reference.sh systemverilog_preprocessor --write` from the grammar's raw AST, which is what the
code generator reads. It is never edited by hand. The parser book gate checks it in two tiers:

1. **Tier 1** compares the sha256 of the grammar file's bytes with the one the page names. Any edit to the grammar, even a
   comment, makes the page stale, so a grammar change cannot be committed without this page.
2. **Tier 2** runs when the debug `ast_pipeline` binary is present. It re-derives the page and diffs it against what is
   published.

The doctrine and its history are in the leaf `PARSER-BOOK-LOCKSTEP` (`docs/tasks/PARSER-BOOK-LOCKSTEP.md`).

## How to read an entry

- **live under** — the profiles the rule exists in. A rule with no `@profiles` line exists under every profile. A gated
  rule exists only under the profiles it lists: under any other profile the parser behaves as if the rule were not in
  the grammar. The editions and the opt-in tolerant profile are explained in [Editions and Profiles](profiles.md).
- **referenced by** — the rules whose definitions name this one. A rule no other rule names is a root: the entry rule,
  or a rule kept for another entry point.
- **emits** — `a typed shape` when an alternative carries a `->` return annotation (an object, an array or a scalar,
  see [The Json Carrier](json-carrier.md)); `the default envelope` when none does, the recursive shape
  described in [AST Envelope Structure](ast-envelope.md).
- **the definition** — rendered back from the raw AST: rule-level annotations (`@…`, and `[>! …]`, the characters that
  may not follow the token) above the rule, each top-level alternative on its own line, an alternative's `->`
  annotation at its end. Because comments never reach the raw AST, the rationale the grammar file gives in comments
  (the IEEE 1800 clause, the ledger row) is in the grammar file itself, linked in the first table.

<!-- BEGIN DERIVED: scripts/report_grammar_reference.sh systemverilog_preprocessor --markdown -->

## At a glance

| fact | value |
|---|---|
| grammar file | [`grammars/systemverilog_preprocessor.ebnf`](https://github.com/rdje/pgen/blob/main/grammars/systemverilog_preprocessor.ebnf) |
| grammar bytes (sha256) — tier 1 compares this with the file | `7f8d18250daf31c47da300e5e7d15c82cf492830dba14e6366bd8e3beb1d09fc` |
| raw AST (sha256 of what the code generator reads; comments never reach it) | `be49986d8a073ade860e5fcdb9db38341a858661294501411a027dbafb5d6f7b` |
| rules | 245 |
| first rule | [`systemverilog_preprocessor_file`](#systemverilog_preprocessor_file) |
| rules marked `@entry: true` | [`systemverilog_preprocessor_file`](#systemverilog_preprocessor_file) |
| `@default_profile` | `sv_2017` |
| profiles a rule is gated to (`@profiles`) | `sv_2017`, `sv_2023`, `sv_2023_tolerant`, `verilog_2005` |
| profile-gated rules | 43 |
| rules with a return annotation (`->`) | 68 |
| `->` annotations written in the grammar | 125: 101 `return_object`, 3 `return_array`, 21 `return_scalar` (one per `->`; the generator's per-branch inventory lists one entry per alternative an annotation types, so it can count more) |
| AST `type` / `kind` values the annotations emit | 55 |

## Profiles

A rule with no `@profiles` line is live under every profile. A gated rule is live only under the profiles it lists; under any other profile the parser behaves as if the rule did not exist.

| profile | gated rules that list it |
|---|---:|
| `sv_2017` (the default) | 20 |
| `sv_2023` | 30 |
| `sv_2023_tolerant` | 31 |
| `verilog_2005` | 11 |

| gated rule | live only under |
|---|---|
| [`pp_undefineall`](#pp_undefineall) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`version_specifier_2023`](#version_specifier_2023) | `sv_2023`, `sv_2023_tolerant` |
| [`version_specifier_2017`](#version_specifier_2017) | `sv_2017` |
| [`version_specifier_2005`](#version_specifier_2005) | `verilog_2005` |
| [`formal_default`](#formal_default) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`macro_default_chunk_multiline`](#macro_default_chunk_multiline) | `verilog_2005`, `sv_2017` |
| [`macro_body_text_line`](#macro_body_text_line) | `verilog_2005`, `sv_2017` |
| [`macro_text_run_line`](#macro_text_run_line) | `verilog_2005`, `sv_2017` |
| [`macro_text_chunk_line`](#macro_text_chunk_line) | `verilog_2005`, `sv_2017` |
| [`macro_body_text_2023`](#macro_body_text_2023) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_text_run_2023`](#macro_text_run_2023) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_text_chunk_2023`](#macro_text_chunk_2023) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_token_paste`](#macro_token_paste) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`macro_stringize`](#macro_stringize) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`macro_escaped_quote`](#macro_escaped_quote) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`macro_escaped_formals_name`](#macro_escaped_formals_name) | `sv_2023`, `sv_2023_tolerant` |
| [`directive_name_word_sv`](#directive_name_word_sv) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`directive_name_word_2005`](#directive_name_word_2005) | `verilog_2005` |
| [`angle_path`](#angle_path) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`block_comment_multiline`](#block_comment_multiline) | `verilog_2005`, `sv_2017` |
| [`bang`](#bang) | `sv_2023`, `sv_2023_tolerant` |
| [`logical_or`](#logical_or) | `sv_2023`, `sv_2023_tolerant` |
| [`logical_and`](#logical_and) | `sv_2023`, `sv_2023_tolerant` |
| [`kw_undefineall`](#kw_undefineall) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`directive_keyword_word_sv`](#directive_keyword_word_sv) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`p_layout_multiline`](#p_layout_multiline) | `verilog_2005`, `sv_2017` |
| [`formal_newline`](#formal_newline) | `verilog_2005`, `sv_2017` |
| [`tolerated_formal_newline`](#tolerated_formal_newline) | `sv_2023_tolerant` |
| [`p_directive_word_sv`](#p_directive_word_sv) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`text_triple_string`](#text_triple_string) | `sv_2023`, `sv_2023_tolerant` |
| [`ifdef_paren_expression`](#ifdef_paren_expression) | `sv_2023`, `sv_2023_tolerant` |
| [`ifdef_implication`](#ifdef_implication) | `sv_2023`, `sv_2023_tolerant` |
| [`ifdef_or`](#ifdef_or) | `sv_2023`, `sv_2023_tolerant` |
| [`ifdef_and`](#ifdef_and) | `sv_2023`, `sv_2023_tolerant` |
| [`ifdef_unary`](#ifdef_unary) | `sv_2023`, `sv_2023_tolerant` |
| [`ifdef_primary`](#ifdef_primary) | `sv_2023`, `sv_2023_tolerant` |
| [`implication_op`](#implication_op) | `sv_2023`, `sv_2023_tolerant` |
| [`pp_define_escaped_formals`](#pp_define_escaped_formals) | `sv_2023`, `sv_2023_tolerant` |
| [`escaped_name_end`](#escaped_name_end) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_directive_word_sv`](#macro_directive_word_sv) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`macro_directive_word_2005`](#macro_directive_word_2005) | `verilog_2005` |
| [`macro_block_comment_line`](#macro_block_comment_line) | `verilog_2005`, `sv_2017` |
| [`macro_block_comment_2023`](#macro_block_comment_2023) | `sv_2023`, `sv_2023_tolerant` |

## AST shapes: every `type` / `kind` value and the rules that emit it

| value | field | emitted by |
|---|---|---|
| `angle` | `kind` | [`include_path`](#include_path) |
| `begin_keywords` | `kind` | [`pp_item`](#pp_item) |
| `binary` | `kind` | [`ifdef_implication`](#ifdef_implication), [`ifdef_or`](#ifdef_or), [`ifdef_and`](#ifdef_and) |
| `blank` | `kind` | [`pp_blank_line`](#pp_blank_line) |
| `blank_line` | `kind` | [`pp_item`](#pp_item) |
| `celldefine` | `kind` | [`pp_item`](#pp_item) |
| `colon` | `kind` | [`macro_default_leaf`](#macro_default_leaf), [`macro_body_fragment`](#macro_body_fragment) |
| `comma` | `kind` | [`macro_default_group_atom`](#macro_default_group_atom), [`macro_body_fragment`](#macro_body_fragment) |
| `conditional` | `kind` | [`pp_item`](#pp_item) |
| `curly_group` | `kind` | [`macro_default_curly_group`](#macro_default_curly_group) |
| `default_nettype` | `kind` | [`pp_item`](#pp_item) |
| `define` | `kind` | [`pp_item`](#pp_item) |
| `directive` | `kind` | [`macro_body_fragment`](#macro_body_fragment) |
| `end_keywords` | `kind` | [`pp_item`](#pp_item) |
| `endcelldefine` | `kind` | [`pp_item`](#pp_item) |
| `escaped_quote` | `kind` | [`macro_body_fragment`](#macro_body_fragment) |
| `expression` | `kind` | [`ifdef_paren_expression`](#ifdef_paren_expression) |
| `group` | `kind` | [`ifdef_primary`](#ifdef_primary) |
| `identifier` | `kind` | [`pragma_value`](#pragma_value), [`nettype_value`](#nettype_value), [`ifdef_primary`](#ifdef_primary) |
| `ifdef` | `kind` | [`pp_if_keyword`](#pp_if_keyword) |
| `ifndef` | `kind` | [`pp_if_keyword`](#pp_if_keyword) |
| `include` | `kind` | [`pp_item`](#pp_item) |
| `keyword` | `kind` | [`pragma_expression`](#pragma_expression) |
| `keyword_value` | `kind` | [`pragma_expression`](#pragma_expression) |
| `line` | `kind` | [`pp_item`](#pp_item) |
| `line_continuation` | `kind` | [`macro_body_fragment`](#macro_body_fragment) |
| `list` | `kind` | [`pragma_value`](#pragma_value) |
| `lparen` | `kind` | [`macro_body_fragment`](#macro_body_fragment) |
| `macro` | `kind` | [`include_path`](#include_path) |
| `macro_reference` | `kind` | [`macro_default_leaf`](#macro_default_leaf), [`macro_body_fragment`](#macro_body_fragment) |
| `macro_usage` | `kind` | [`p_macro_usage`](#p_macro_usage), [`line_macro_usage`](#line_macro_usage) |
| `malformed_directive` | `kind` | [`pp_group_item`](#pp_group_item) |
| `non_directive_line` | `kind` | [`pp_item`](#pp_item) |
| `not` | `kind` | [`ifdef_unary`](#ifdef_unary) |
| `nounconnected_drive` | `kind` | [`pp_item`](#pp_item) |
| `number` | `kind` | [`pragma_value`](#pragma_value) |
| `paren_group` | `kind` | [`macro_default_paren_group`](#macro_default_paren_group) |
| `pragma` | `kind` | [`pp_item`](#pp_item) |
| `pull0` | `kind` | [`p_pull_drive`](#p_pull_drive) |
| `pull1` | `kind` | [`p_pull_drive`](#p_pull_drive) |
| `question` | `kind` | [`macro_default_leaf`](#macro_default_leaf), [`macro_body_fragment`](#macro_body_fragment) |
| `quoted` | `kind` | [`include_path`](#include_path) |
| `resetall` | `kind` | [`pp_item`](#pp_item) |
| `rparen` | `kind` | [`macro_body_fragment`](#macro_body_fragment) |
| `square_group` | `kind` | [`macro_default_square_group`](#macro_default_square_group) |
| `string` | `kind` | [`pragma_value`](#pragma_value) |
| `stringize` | `kind` | [`macro_default_leaf`](#macro_default_leaf), [`macro_body_fragment`](#macro_body_fragment) |
| `systemverilog_preprocessor_file` | `type` | [`systemverilog_preprocessor_file`](#systemverilog_preprocessor_file) |
| `text` | `kind` | [`macro_default_atom`](#macro_default_atom), [`macro_default_leaf`](#macro_default_leaf), [`macro_default_in_square`](#macro_default_in_square), [`macro_default_in_curly`](#macro_default_in_curly), [`macro_body_fragment`](#macro_body_fragment) |
| `timescale` | `kind` | [`pp_item`](#pp_item) |
| `token_paste` | `kind` | [`macro_default_leaf`](#macro_default_leaf), [`macro_body_fragment`](#macro_body_fragment) |
| `unconnected_drive` | `kind` | [`pp_item`](#pp_item) |
| `undef` | `kind` | [`pp_item`](#pp_item) |
| `undefineall` | `kind` | [`pp_item`](#pp_item) |
| `value` | `kind` | [`pragma_expression`](#pragma_expression) |

## Every rule, in grammar order

Each definition below is rendered from the raw AST, so it shows what the code generator reads: rule-level annotations above the rule (`@…`, `[>! …]`), each top-level alternative on its own line, and the `->` return annotation that types an alternative's output. A rule without `->` emits the default envelope. A rule the grammar writes as several statements shows each statement, in order.

### `systemverilog_preprocessor_file`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
@whitespace_sensitive: { regex_tokens: true, trailing: true }
@profile_alias: { "2017": sv_2017, "ieee1800-2017": sv_2017, "ieee_1800_2017": sv_2017 }
@profile_alias: { "2023": sv_2023, "ieee1800-2023": sv_2023, "ieee_1800_2023": sv_2023 }
@profile_alias: { "1364-2005": verilog_2005, "ieee1364-2005": verilog_2005, "ieee_1364_2005": verilog_2005 }
@default_profile: sv_2017
@entry: true
systemverilog_preprocessor_file := pp_item* -> {type: "systemverilog_preprocessor_file", items: $1}
```

### `pp_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`systemverilog_preprocessor_file`](#systemverilog_preprocessor_file), [`pp_group_item`](#pp_group_item)
- emits: a typed shape (return_object)

```ebnf
@quantified_separator: { insert: "\n", satisfied_by: ["\n", "\r\n"] }
pp_item := pp_define -> {kind: "define",              body: $1}
        | pp_undef -> {kind: "undef",               body: $1}
        | pp_include -> {kind: "include",             body: $1}
        | pp_timescale -> {kind: "timescale",           body: $1}
        | pp_default_nettype -> {kind: "default_nettype",     body: $1}
        | pp_celldefine -> {kind: "celldefine",          body: $1}
        | pp_endcelldefine -> {kind: "endcelldefine",       body: $1}
        | pp_resetall -> {kind: "resetall",            body: $1}
        | pp_undefineall -> {kind: "undefineall",         body: $1}
        | pp_unconnected_drive -> {kind: "unconnected_drive",   body: $1}
        | pp_nounconnected_drive -> {kind: "nounconnected_drive", body: $1}
        | pp_pragma -> {kind: "pragma",              body: $1}
        | pp_line -> {kind: "line",                body: $1}
        | pp_begin_keywords -> {kind: "begin_keywords",      body: $1}
        | pp_end_keywords -> {kind: "end_keywords",        body: $1}
        | pp_conditional -> {kind: "conditional",         body: $1}
        | pp_non_directive_line -> {kind: "non_directive_line",  body: $1}
        | pp_blank_line -> {kind: "blank_line",          body: $1}
```

### `pp_define`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_item`](#pp_item)
- emits: a typed shape (return_object)

```ebnf
pp_define := pp_define_escaped_formals
          | kw_define macro_simple_name macro_formals macro_body? define_end -> {name: $2, formals: $3, body: $4, end: $5}
          | kw_define macro_object_name !formals_open macro_body? define_end -> {name: $2, formals: [], body: $4, end: $5}
```

### `pp_undef`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_item`](#pp_item)
- emits: a typed shape (return_object)

```ebnf
pp_undef := kw_undef undef_name directive_comment_tail newline? -> {name: $2, comment: $3}
```

### `pp_include`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_item`](#pp_item)
- emits: a typed shape (return_object)

```ebnf
pp_include := kw_include include_path directive_comment_tail line_end -> {path: $2, comment: $3}
```

### `pp_timescale`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_item`](#pp_item)
- emits: a typed shape (return_object)

```ebnf
pp_timescale := kw_timescale timescale_value p_slash timescale_value directive_comment_tail newline? -> {unit: $2, precision: $4, comment: $5}
             | kw_timescale p_macro_usage directive_comment_tail newline? -> {macro: $2, comment: $3}
```

### `pp_default_nettype`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_item`](#pp_item)
- emits: a typed shape (return_object)

```ebnf
pp_default_nettype := kw_default_nettype nettype_param directive_comment_tail newline? -> {nettype: $2, comment: $3}
```

### `pp_celldefine`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_item`](#pp_item)
- emits: a typed shape (return_object)

```ebnf
pp_celldefine := kw_celldefine directive_comment_tail newline? -> {comment: $2}
```

### `pp_endcelldefine`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_item`](#pp_item)
- emits: a typed shape (return_object)

```ebnf
pp_endcelldefine := kw_endcelldefine directive_comment_tail newline? -> {comment: $2}
```

### `pp_resetall`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_item`](#pp_item)
- emits: a typed shape (return_object)

```ebnf
pp_resetall := kw_resetall directive_comment_tail newline? -> {comment: $2}
```

### `pp_undefineall`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`pp_item`](#pp_item)
- emits: a typed shape (return_object)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
pp_undefineall := kw_undefineall directive_comment_tail newline? -> {comment: $2}
```

### `pp_unconnected_drive`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_item`](#pp_item)
- emits: a typed shape (return_object)

```ebnf
pp_unconnected_drive := kw_unconnected_drive drive_param directive_comment_tail newline? -> {drive: $2, comment: $3}
```

### `pp_nounconnected_drive`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_item`](#pp_item)
- emits: a typed shape (return_object)

```ebnf
pp_nounconnected_drive := kw_nounconnected_drive directive_comment_tail newline? -> {comment: $2}
```

### `pp_pragma`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_item`](#pp_item)
- emits: a typed shape (return_object)

```ebnf
pp_pragma := kw_pragma pragma_name pragma_expression_list? directive_comment_tail line_end -> {name: $2, expressions: $3, comment: $4}
```

### `pp_line`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_item`](#pp_item)
- emits: a typed shape (return_object)

```ebnf
pp_line := kw_line line_number line_filename line_level line_terminator -> {number: $2, filename: $3, level: $4}
```

### `pp_begin_keywords`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_item`](#pp_item)
- emits: a typed shape (return_object)

```ebnf
pp_begin_keywords := kw_begin_keywords version_param directive_comment_tail newline? -> {version: $2, comment: $3}
```

### `pp_end_keywords`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_item`](#pp_item)
- emits: a typed shape (return_object)

```ebnf
pp_end_keywords := kw_end_keywords directive_comment_tail newline? -> {comment: $2}
```

### `pragma_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_pragma`](#pp_pragma)
- emits: the default envelope (no `->` annotation)

```ebnf
pragma_name := identifier
```

### `pragma_keyword`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pragma_expression`](#pragma_expression)
- emits: the default envelope (no `->` annotation)

```ebnf
pragma_keyword := identifier
```

### `pragma_expression_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_pragma`](#pp_pragma), [`pragma_value_list`](#pragma_value_list)
- emits: a typed shape (return_array)

```ebnf
pragma_expression_list := pragma_expression (comma pragma_expression)* -> [$1, $2::2*]
```

### `pragma_expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pragma_expression_list`](#pragma_expression_list)
- emits: a typed shape (return_object)

```ebnf
pragma_expression := pragma_keyword assign pragma_value -> {kind: "keyword_value", keyword: $1, value: $3}
                  | pragma_keyword -> {kind: "keyword", keyword: $1}
                  | pragma_value -> {kind: "value", value: $1}
```

### `pragma_value`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pragma_expression`](#pragma_expression)
- emits: a typed shape (return_object)

```ebnf
pragma_value := pragma_value_list -> {kind: "list", expressions: $1}
             | pragma_number -> {kind: "number", text: $1}
             | quoted_string -> {kind: "string", text: $1}
             | identifier -> {kind: "identifier", name: $1}
```

### `pragma_value_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pragma_value`](#pragma_value)
- emits: a typed shape (return_scalar)

```ebnf
pragma_value_list := lparen pragma_expression_list rparen -> $2
```

### `pragma_number`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pragma_value`](#pragma_value)
- emits: the default envelope (no `->` annotation)

```ebnf
pragma_number := directive_trivia /[0-9][0-9_]*\.[0-9][0-9_]*(?:[eE][+-]?[0-9][0-9_]*)?|[0-9][0-9_]*[eE][+-]?[0-9][0-9_]*|(?:[1-9][0-9_]*[ \t]*)?'[sS]?(?:[dD][ \t]*(?:[0-9][0-9_]*|[xXzZ?]_*)|[bB][ \t]*[01xXzZ?][01xXzZ?_]*|[oO][ \t]*[0-7xXzZ?][0-7xXzZ?_]*|[hH][ \t]*[0-9a-fA-FxXzZ?][0-9a-fA-FxXzZ?_]*)|[0-9][0-9_]*/
```

### `line_space`

- live under: every profile (no `@profiles` gate)
- referenced by: [`line_number`](#line_number), [`line_filename`](#line_filename), [`line_level`](#line_level), [`line_terminator`](#line_terminator), [`kw_line`](#kw_line), [`line_macro_usage`](#line_macro_usage)
- emits: the default envelope (no `->` annotation)

```ebnf
line_space := space_or_tab*
```

### `line_number`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_line`](#pp_line)
- emits: the default envelope (no `->` annotation)

```ebnf
line_number := line_space /0*[1-9][0-9]*/
            | line_macro_usage
```

### `line_filename`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_line`](#pp_line)
- emits: the default envelope (no `->` annotation)

```ebnf
line_filename := line_space /"([^"\\\r\n]|\\.)*"/
              | line_macro_usage
```

### `line_level`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_line`](#pp_line)
- emits: the default envelope (no `->` annotation)

```ebnf
line_level := line_space /[012]\b/
           | line_macro_usage
```

### `line_terminator`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_line`](#pp_line)
- emits: the default envelope (no `->` annotation)

```ebnf
line_terminator := line_space line_end
```

### `line_end`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_include`](#pp_include), [`pp_pragma`](#pp_pragma), [`line_terminator`](#line_terminator)
- emits: the default envelope (no `->` annotation)

```ebnf
line_end := /\r?\n/
         | end_of_input
```

### `version_specifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`version_param`](#version_param)
- emits: the default envelope (no `->` annotation)

```ebnf
version_specifier := version_specifier_2023
                  | version_specifier_2017
                  | version_specifier_2005
```

### `version_specifier_2023`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`version_specifier`](#version_specifier)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
version_specifier_2023 := p_layout /"(?:1800-2023|1800-2017|1800-2012|1800-2009|1800-2005|1364-2005|1364-2001-noconfig|1364-2001|1364-1995)"/
```

### `version_specifier_2017`

- live under: `sv_2017` only
- referenced by: [`version_specifier`](#version_specifier)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2017"]
version_specifier_2017 := p_layout /"(?:1800-2017|1800-2012|1800-2009|1800-2005|1364-2005|1364-2001-noconfig|1364-2001|1364-1995)"/
```

### `version_specifier_2005`

- live under: `verilog_2005` only
- referenced by: [`version_specifier`](#version_specifier)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005"]
version_specifier_2005 := p_layout /"(?:1364-2005|1364-2001-noconfig|1364-2001|1364-1995)"/
```

### `include_path`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_include`](#pp_include)
- emits: a typed shape (return_object)

```ebnf
include_path := quoted_string -> {kind: "quoted", text: $1}
             | angle_path -> {kind: "angle",  text: $1}
             | include_macro_usage -> {kind: "macro",  body: $1}
```

### `include_macro_usage`

- live under: every profile (no `@profiles` gate)
- referenced by: [`include_path`](#include_path)
- emits: a typed shape (return_object)

```ebnf
include_macro_usage := !directive_keyword macro_reference macro_usage_arguments? -> {name: $2, arguments: $3}
```

### `macro_usage_arguments`

- live under: every profile (no `@profiles` gate)
- referenced by: [`include_macro_usage`](#include_macro_usage), [`p_macro_usage`](#p_macro_usage), [`line_macro_usage`](#line_macro_usage)
- emits: a typed shape (return_scalar)

```ebnf
macro_usage_arguments := lparen macro_argument_atom* rparen -> $text
```

### `macro_argument_atom`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_usage_arguments`](#macro_usage_arguments), [`macro_argument_group`](#macro_argument_group)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_argument_atom := macro_argument_text
                    | macro_argument_group
                    | macro_argument_square
                    | macro_argument_curly
                    | macro_argument_lexeme
                    | macro_argument_stray
```

### `macro_argument_group`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_argument_atom`](#macro_argument_atom)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_argument_group := lparen macro_argument_atom* rparen
```

### `macro_argument_square`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_argument_atom`](#macro_argument_atom), [`macro_argument_in_square`](#macro_argument_in_square), [`macro_argument_in_curly`](#macro_argument_in_curly)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_argument_square := /\[/ macro_argument_in_square* /\]/
```

### `macro_argument_curly`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_argument_atom`](#macro_argument_atom), [`macro_argument_in_square`](#macro_argument_in_square), [`macro_argument_in_curly`](#macro_argument_in_curly)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_argument_curly := /\{/ macro_argument_in_curly* /\}/
```

### `macro_argument_in_square`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_argument_square`](#macro_argument_square)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_argument_in_square := macro_argument_text
                         | macro_argument_square
                         | macro_argument_curly
                         | macro_argument_lexeme
                         | macro_argument_square_char
```

### `macro_argument_in_curly`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_argument_curly`](#macro_argument_curly)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_argument_in_curly := macro_argument_text
                        | macro_argument_square
                        | macro_argument_curly
                        | macro_argument_lexeme
                        | macro_argument_curly_char
```

### `macro_argument_square_char`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_argument_in_square`](#macro_argument_in_square)
- emits: the default envelope (no `->` annotation)

```ebnf
@sample: ")"
macro_argument_square_char := /[(){}]/
```

### `macro_argument_curly_char`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_argument_in_curly`](#macro_argument_in_curly)
- emits: the default envelope (no `->` annotation)

```ebnf
@sample: ")"
macro_argument_curly_char := /[()\[\]]/
```

### `macro_argument_lexeme`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_argument_atom`](#macro_argument_atom), [`macro_argument_in_square`](#macro_argument_in_square), [`macro_argument_in_curly`](#macro_argument_in_curly)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_argument_lexeme := macro_argument_string
                      | directive_block_comment
                      | macro_argument_escaped
                      | macro_argument_slash
```

### `macro_argument_text`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_argument_atom`](#macro_argument_atom), [`macro_argument_in_square`](#macro_argument_in_square), [`macro_argument_in_curly`](#macro_argument_in_curly)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_argument_text := /[^()\[\]{}"\\\/\r\n]+/
```

### `macro_argument_string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_argument_lexeme`](#macro_argument_lexeme)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_argument_string := /"(?:[^"\\\r\n]|\\[^\r\n])*"/
```

### `macro_argument_escaped`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_argument_lexeme`](#macro_argument_lexeme)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\S/]
macro_argument_escaped := /\\[^ \t\r\n]*/
```

### `macro_argument_slash`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_argument_lexeme`](#macro_argument_lexeme)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! "/", "*"]
macro_argument_slash := /\// !comment_opener_tail
```

### `macro_argument_stray`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_argument_atom`](#macro_argument_atom)
- emits: the default envelope (no `->` annotation)

```ebnf
@sample: "}"
macro_argument_stray := /[\[\]{}]/
```

### `nettype_value`

- live under: every profile (no `@profiles` gate)
- referenced by: [`nettype_param`](#nettype_param)
- emits: a typed shape (return_object)

```ebnf
nettype_value := p_nettype_word -> {kind: "identifier", body: $1}
```

### `pp_conditional`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_item`](#pp_item)
- emits: a typed shape (return_object)

```ebnf
pp_conditional := pp_if_branch pp_elsif_branch* pp_else_branch? pp_endif -> {if_branch: $1, elsif_branches: $2, else_branch: $3}
```

### `pp_if_keyword`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_if_branch`](#pp_if_branch)
- emits: a typed shape (return_object)

```ebnf
pp_if_keyword := kw_ifdef -> {kind: "ifdef"}
              | kw_ifndef -> {kind: "ifndef"}
```

### `pp_if_branch`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_conditional`](#pp_conditional)
- emits: a typed shape (return_object)

```ebnf
pp_if_branch := pp_if_keyword if_condition conditional_tail? newline? pp_group_item* -> {keyword: $1, macro: $2, tail: $3, items: $5}
```

### `pp_elsif_branch`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_conditional`](#pp_conditional)
- emits: a typed shape (return_object)

```ebnf
pp_elsif_branch := kw_elsif if_condition conditional_tail? newline? pp_group_item* -> {macro: $2, tail: $3, items: $5}
```

### `pp_else_branch`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_conditional`](#pp_conditional)
- emits: a typed shape (return_object)

```ebnf
pp_else_branch := kw_else conditional_tail? newline? pp_group_item* -> {tail: $2, items: $4}
```

### `pp_endif`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_conditional`](#pp_conditional)
- emits: a typed shape (return_object)

```ebnf
pp_endif := kw_endif conditional_tail? newline? -> {tail: $2}
```

### `macro_formals`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_define`](#pp_define), [`pp_define_escaped_formals`](#pp_define_escaped_formals)
- emits: a typed shape (return_array)

```ebnf
macro_formals := formals_open macro_formal (formal_comma macro_formal)* formal_rparen -> [$2, $3::2*]
```

### `macro_formal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_formals`](#macro_formals)
- emits: a typed shape (return_object)

```ebnf
macro_formal := formal_name formal_default? -> {name: $1, default: $2}
```

### `formal_default`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_formal`](#macro_formal)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
formal_default := formal_assign macro_default_value?
```

### `macro_default_value`

- live under: every profile (no `@profiles` gate)
- referenced by: [`formal_default`](#formal_default)
- emits: a typed shape (return_object)

```ebnf
macro_default_value := macro_default_atom+ -> {atoms: $1}
```

### `macro_default_atom`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_value`](#macro_default_value), [`macro_default_group_atom`](#macro_default_group_atom)
- emits: a typed shape (return_object)

```ebnf
macro_default_atom := macro_default_leaf
                   | macro_default_paren_group
                   | macro_default_square_group
                   | macro_default_curly_group
                   | macro_default_stray -> {kind: "text", body: $1}
```

### `macro_default_leaf`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_atom`](#macro_default_atom), [`macro_default_in_square`](#macro_default_in_square), [`macro_default_in_curly`](#macro_default_in_curly)
- emits: a typed shape (return_object)

```ebnf
macro_default_leaf := macro_token_paste -> {kind: "token_paste", body: $1}
                   | macro_stringize -> {kind: "stringize", body: $1}
                   | macro_reference -> {kind: "macro_reference", body: $1}
                   | macro_default_text -> {kind: "text",  body: $1}
                   | question -> {kind: "question", body: $1}
                   | colon -> {kind: "colon", body: $1}
```

### `macro_default_paren_group`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_atom`](#macro_default_atom)
- emits: a typed shape (return_object)

```ebnf
macro_default_paren_group := lparen macro_default_group_atom* rparen -> {kind: "paren_group", open: $1, atoms: $2, close: $3}
```

### `macro_default_group_atom`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_paren_group`](#macro_default_paren_group)
- emits: a typed shape (return_object, return_scalar)

```ebnf
macro_default_group_atom := macro_default_atom -> $1
                         | comma -> {kind: "comma", body: $1}
```

### `macro_default_square_group`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_atom`](#macro_default_atom), [`macro_default_in_square`](#macro_default_in_square), [`macro_default_in_curly`](#macro_default_in_curly)
- emits: a typed shape (return_object)

```ebnf
macro_default_square_group := macro_default_square_open macro_default_in_square* macro_default_square_close -> {kind: "square_group", open: $1, atoms: $2, close: $3}
```

### `macro_default_curly_group`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_atom`](#macro_default_atom), [`macro_default_in_square`](#macro_default_in_square), [`macro_default_in_curly`](#macro_default_in_curly)
- emits: a typed shape (return_object)

```ebnf
macro_default_curly_group := macro_default_curly_open macro_default_in_curly* macro_default_curly_close -> {kind: "curly_group", open: $1, atoms: $2, close: $3}
```

### `macro_default_square_open`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_square_group`](#macro_default_square_group)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_default_square_open := space_or_tab_opt /\[/
```

### `macro_default_square_close`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_square_group`](#macro_default_square_group)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_default_square_close := space_or_tab_opt /\]/
```

### `macro_default_curly_open`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_curly_group`](#macro_default_curly_group)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_default_curly_open := space_or_tab_opt /\{/
```

### `macro_default_curly_close`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_curly_group`](#macro_default_curly_group)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_default_curly_close := space_or_tab_opt /\}/
```

### `macro_default_in_square`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_square_group`](#macro_default_square_group)
- emits: a typed shape (return_object)

```ebnf
macro_default_in_square := macro_default_leaf
                        | macro_default_square_group
                        | macro_default_curly_group
                        | macro_default_in_square_char -> {kind: "text", body: $1}
```

### `macro_default_in_curly`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_curly_group`](#macro_default_curly_group)
- emits: a typed shape (return_object)

```ebnf
macro_default_in_curly := macro_default_leaf
                       | macro_default_square_group
                       | macro_default_curly_group
                       | macro_default_in_curly_char -> {kind: "text", body: $1}
```

### `macro_default_in_square_char`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_in_square`](#macro_default_in_square)
- emits: the default envelope (no `->` annotation)

```ebnf
@sample: ")"
macro_default_in_square_char := space_or_tab_opt /[(){},]/
```

### `macro_default_in_curly_char`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_in_curly`](#macro_default_in_curly)
- emits: the default envelope (no `->` annotation)

```ebnf
@sample: ")"
macro_default_in_curly_char := space_or_tab_opt /[()\[\],]/
```

### `macro_default_stray`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_atom`](#macro_default_atom)
- emits: the default envelope (no `->` annotation)

```ebnf
@sample: "}"
macro_default_stray := space_or_tab_opt /[\[\]{}]/
```

### `macro_default_text`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_leaf`](#macro_default_leaf)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_default_text := space_or_tab_opt macro_default_chunk
```

### `macro_default_chunk`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_text`](#macro_default_text)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_default_chunk := macro_default_chunk_multiline
                    | macro_default_chunk_line
```

### `macro_default_chunk_multiline`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`macro_default_chunk`](#macro_default_chunk)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
macro_default_chunk_multiline := /(?:\/\*([^*]|\*+[^*\/])*\*+\/|"(?:[^"\\\r\n]|\\.)*"|\\[^ \t\r\n]*|[^`(),?:\[\]{}\\\r\n])+/
```

### `macro_default_chunk_line`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_chunk`](#macro_default_chunk)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_default_chunk_line := /(?:\/\*(?:[^*\r\n]|\*+[^*\/\r\n])*\*+\/|"(?:[^"\\\r\n]|\\.)*"|\\[^ \t\r\n]*|[^`(),?:\[\]{}\\\r\n])+/
```

### `space_or_tab_opt`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_square_open`](#macro_default_square_open), [`macro_default_square_close`](#macro_default_square_close), [`macro_default_curly_open`](#macro_default_curly_open), [`macro_default_curly_close`](#macro_default_curly_close), [`macro_default_in_square_char`](#macro_default_in_square_char), [`macro_default_in_curly_char`](#macro_default_in_curly_char), [`macro_default_stray`](#macro_default_stray), [`macro_default_text`](#macro_default_text)
- emits: the default envelope (no `->` annotation)

```ebnf
space_or_tab_opt := space_or_tab*
```

### `macro_body`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_define`](#pp_define), [`pp_define_escaped_formals`](#pp_define_escaped_formals)
- emits: a typed shape (return_object)

```ebnf
macro_body := macro_body_fragment+ -> {fragments: $1}
```

### `macro_body_fragment`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_body`](#macro_body)
- emits: a typed shape (return_object)

```ebnf
macro_body_fragment := macro_line_continuation -> {kind: "line_continuation", body: $1}
                    | macro_token_paste -> {kind: "token_paste", body: $1}
                    | macro_stringize -> {kind: "stringize", body: $1}
                    | macro_escaped_quote -> {kind: "escaped_quote", body: $1}
                    | macro_directive_word -> {kind: "directive", body: $1}
                    | macro_reference -> {kind: "macro_reference", body: $1}
                    | macro_body_text -> {kind: "text",   body: $1}
                    | macro_lparen -> {kind: "lparen", body: $1}
                    | macro_rparen -> {kind: "rparen", body: $1}
                    | macro_comma -> {kind: "comma", body: $1}
                    | macro_question -> {kind: "question", body: $1}
                    | macro_colon -> {kind: "colon", body: $1}
```

### `macro_body_text`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_body_fragment`](#macro_body_fragment)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_body_text := macro_body_text_line
                | macro_body_text_2023
```

### `macro_body_text_line`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`macro_body_text`](#macro_body_text)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
macro_body_text_line := macro_trivia macro_text_run_line
```

### `macro_text_run_line`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`macro_body_text_line`](#macro_body_text_line)
- emits: a typed shape (return_scalar)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
macro_text_run_line := (macro_text_chunk_line | macro_text_slash)+ -> $text
```

### `macro_text_chunk_line`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`macro_text_run_line`](#macro_text_run_line)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
macro_text_chunk_line := /(?:\/\*(?:[^*\\\r\n]|\\\r?\n|\\[^\r\n]|\*+(?:[^*\/\\\r\n]|\\\r?\n|\\[^\r\n]))*\*+\/|\/\/(?:[^\r\n\\]|\\(?:[^\r\n]|\z))*|"(?:[^"\\\r\n]|\\(?:[^\r\n]|\z))*"|\\(?:[^\r\n]|\z)|[^`(),?:\r\n\\\/])+/
```

### `macro_body_text_2023`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_body_text`](#macro_body_text)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_body_text_2023 := macro_trivia macro_text_run_2023
```

### `macro_text_run_2023`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_body_text_2023`](#macro_body_text_2023)
- emits: a typed shape (return_scalar)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_text_run_2023 := (macro_text_chunk_2023 | macro_text_slash)+ -> $text
```

### `macro_text_chunk_2023`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_text_run_2023`](#macro_text_run_2023)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_text_chunk_2023 := /(?:\/\*([^*]|\*+[^*\/])*\*+\/|\/\/(?:[^\r\n\\]|\\(?:[^\r\n]|\z))*|"(?:[^"\\\r\n]|\\(?:[^\r\n]|\z))*"|\\(?:[^\r\n]|\z)|[^`(),?:\r\n\\\/])+/
```

### `macro_line_continuation`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_body_fragment`](#macro_body_fragment)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_line_continuation := macro_trivia /\\\r?\n/
```

### `macro_reference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`include_macro_usage`](#include_macro_usage), [`macro_default_leaf`](#macro_default_leaf), [`macro_body_fragment`](#macro_body_fragment)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_reference := macro_reference_simple
                | macro_reference_escaped
```

### `macro_reference_simple`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_reference`](#macro_reference)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_reference_simple := macro_trivia /`[a-zA-Z_][a-zA-Z0-9_$]*/
```

### `macro_reference_escaped`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_reference`](#macro_reference)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\S/]
macro_reference_escaped := macro_trivia /`(?:\\[^ \t\r\n`][^ \t\r\n]*|\\`(?:[^ \t\r\n"][^ \t\r\n]*)?)/
```

### `macro_token_paste`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_default_leaf`](#macro_default_leaf), [`macro_body_fragment`](#macro_body_fragment)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
macro_token_paste := macro_trivia /``/
```

### `macro_stringize`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_default_leaf`](#macro_default_leaf), [`macro_body_fragment`](#macro_body_fragment)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
macro_stringize := macro_trivia /`"/
```

### `macro_escaped_quote`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_body_fragment`](#macro_body_fragment)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
macro_escaped_quote := macro_trivia /`\\`"/
```

### `pp_non_directive_line`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_item`](#pp_item)
- emits: a typed shape (return_object)

```ebnf
pp_non_directive_line := !directive_keyword non_directive_text text_run_end -> {text: $2, end: $3}
```

### `pp_blank_line`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_item`](#pp_item)
- emits: a typed shape (return_object)

```ebnf
pp_blank_line := blank_line_text -> {kind: "blank", text: $1}
```

### `blank_line_text`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_blank_line`](#pp_blank_line)
- emits: a typed shape (return_scalar)

```ebnf
blank_line_text := newline -> $text
                | pp_unterminated_layout -> $text
```

### `pp_unterminated_layout`

- live under: every profile (no `@profiles` gate)
- referenced by: [`blank_line_text`](#blank_line_text)
- emits: the default envelope (no `->` annotation)

```ebnf
pp_unterminated_layout := /(?:[ \t\r]+|\/\*([^*]|\*+[^*\/])*\*+\/|\/\/[^\r\n]*)+/ end_of_input
```

### `non_directive_text`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_non_directive_line`](#pp_non_directive_line)
- emits: the default envelope (no `->` annotation)

```ebnf
non_directive_text := inline_trivia text_run
```

### `directive_comment_tail`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_undef`](#pp_undef), [`pp_include`](#pp_include), [`pp_timescale`](#pp_timescale), [`pp_default_nettype`](#pp_default_nettype), [`pp_celldefine`](#pp_celldefine), [`pp_endcelldefine`](#pp_endcelldefine), [`pp_resetall`](#pp_resetall), [`pp_undefineall`](#pp_undefineall), [`pp_unconnected_drive`](#pp_unconnected_drive), [`pp_nounconnected_drive`](#pp_nounconnected_drive), [`pp_pragma`](#pp_pragma), [`pp_begin_keywords`](#pp_begin_keywords), [`pp_end_keywords`](#pp_end_keywords)
- emits: the default envelope (no `->` annotation)

```ebnf
directive_comment_tail := inline_trivia line_comment?
```

### `macro_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_object_name`](#macro_object_name)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_name := macro_simple_name
           | macro_escaped_name
```

### `macro_object_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_define`](#pp_define)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\(/]
macro_object_name := macro_name
```

### `macro_simple_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_define`](#pp_define), [`macro_name`](#macro_name)
- emits: a typed shape (return_array)

```ebnf
macro_simple_name := directive_trivia !directive_name_word /[a-zA-Z_][a-zA-Z0-9_$]*/ -> [$1, $3]
```

### `macro_escaped_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_name`](#macro_name)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_escaped_name := directive_trivia /\\[^ \t\r\n]+/
```

### `macro_escaped_formals_name`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`pp_define_escaped_formals`](#pp_define_escaped_formals)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_escaped_formals_name := directive_trivia /\\[^ \t\r\n]+/
```

### `directive_name_word`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_simple_name`](#macro_simple_name)
- emits: the default envelope (no `->` annotation)

```ebnf
directive_name_word := directive_name_word_sv
                    | directive_name_word_2005
```

### `directive_name_word_sv`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`directive_name_word`](#directive_name_word)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
directive_name_word_sv := /(?:__FILE__|__LINE__|begin_keywords|celldefine|default_nettype|define|else|elsif|end_keywords|endcelldefine|endif|ifdef|ifndef|include|line|nounconnected_drive|pragma|resetall|timescale|unconnected_drive|undef|undefineall)\b/
```

### `directive_name_word_2005`

- live under: `verilog_2005` only
- referenced by: [`directive_name_word`](#directive_name_word)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005"]
directive_name_word_2005 := /(?:begin_keywords|celldefine|default_nettype|define|else|elsif|end_keywords|endcelldefine|endif|ifdef|ifndef|include|line|nounconnected_drive|pragma|resetall|timescale|unconnected_drive|undef)\b/
```

### `identifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pragma_name`](#pragma_name), [`pragma_keyword`](#pragma_keyword), [`pragma_value`](#pragma_value), [`ifdef_primary`](#ifdef_primary)
- emits: the default envelope (no `->` annotation)

```ebnf
identifier := directive_trivia /[a-zA-Z_][a-zA-Z0-9_$]*/
```

### `bt_identifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`text_macro_usage`](#text_macro_usage)
- emits: the default envelope (no `->` annotation)

```ebnf
bt_identifier := bt_simple_identifier
              | bt_escaped_identifier
```

### `bt_simple_identifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`bt_identifier`](#bt_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
bt_simple_identifier := inline_trivia /`[a-zA-Z_][a-zA-Z0-9_$]*/
```

### `bt_escaped_identifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`bt_identifier`](#bt_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\S/]
bt_escaped_identifier := inline_trivia /`\\[^ \t\r\n]+/
```

### `quoted_string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pragma_value`](#pragma_value), [`include_path`](#include_path)
- emits: the default envelope (no `->` annotation)

```ebnf
quoted_string := directive_trivia /"(?:[^"\\\r\n]|\\(?:\r?\n|[^\r\n]))*"/
```

### `angle_path`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`include_path`](#include_path)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
angle_path := directive_trivia /<[^>\r\n]+>/
```

### `inline_trivia`

- live under: every profile (no `@profiles` gate)
- referenced by: [`non_directive_text`](#non_directive_text), [`directive_comment_tail`](#directive_comment_tail), [`bt_simple_identifier`](#bt_simple_identifier), [`bt_escaped_identifier`](#bt_escaped_identifier), [`newline`](#newline), [`kw_define`](#kw_define), [`kw_undef`](#kw_undef), [`kw_include`](#kw_include), [`kw_ifdef`](#kw_ifdef), [`kw_ifndef`](#kw_ifndef), [`kw_elsif`](#kw_elsif), [`kw_else`](#kw_else), [`kw_endif`](#kw_endif), [`kw_timescale`](#kw_timescale), [`kw_default_nettype`](#kw_default_nettype), [`kw_celldefine`](#kw_celldefine), [`kw_endcelldefine`](#kw_endcelldefine), [`kw_resetall`](#kw_resetall), [`kw_undefineall`](#kw_undefineall), [`kw_unconnected_drive`](#kw_unconnected_drive), [`kw_nounconnected_drive`](#kw_nounconnected_drive), [`kw_pragma`](#kw_pragma), [`kw_line_word`](#kw_line_word), [`kw_begin_keywords`](#kw_begin_keywords), [`kw_end_keywords`](#kw_end_keywords), … and 2 more
- emits: the default envelope (no `->` annotation)

```ebnf
inline_trivia := inline_trivia_run*
```

### `inline_trivia_run`

- live under: every profile (no `@profiles` gate)
- referenced by: [`inline_trivia`](#inline_trivia)
- emits: the default envelope (no `->` annotation)

```ebnf
inline_trivia_run := /(?:[ \t]+|\/\*([^*]|\*+[^*\/])*\*+\/)+/
```

### `space_or_tab`

- live under: every profile (no `@profiles` gate)
- referenced by: [`line_space`](#line_space), [`space_or_tab_opt`](#space_or_tab_opt), [`directive_trivia`](#directive_trivia), [`p_layout_multiline`](#p_layout_multiline), [`formal_ws`](#formal_ws), [`macro_trivia`](#macro_trivia)
- emits: the default envelope (no `->` annotation)

```ebnf
space_or_tab := /[ \t]+/
```

### `line_comment`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_comment_tail`](#directive_comment_tail), [`conditional_tail`](#conditional_tail)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\S/, / /, /\t/]
line_comment := /\/\/[^\r\n]*/
```

### `block_comment`

- live under: every profile (no `@profiles` gate)
- referenced by: [`p_layout_multiline`](#p_layout_multiline)
- emits: the default envelope (no `->` annotation)

```ebnf
block_comment := /\/\*([^*]|\*+[^*\/])*\*+\//
```

### `directive_trivia`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pragma_number`](#pragma_number), [`macro_simple_name`](#macro_simple_name), [`macro_escaped_name`](#macro_escaped_name), [`macro_escaped_formals_name`](#macro_escaped_formals_name), [`identifier`](#identifier), [`quoted_string`](#quoted_string), [`angle_path`](#angle_path), [`assign`](#assign), [`comma`](#comma), [`colon`](#colon), [`question`](#question), [`bang`](#bang), [`logical_or`](#logical_or), [`logical_and`](#logical_and), [`lparen`](#lparen), [`rparen`](#rparen), [`p_layout`](#p_layout), [`implication_op`](#implication_op)
- emits: the default envelope (no `->` annotation)

```ebnf
directive_trivia := (space_or_tab | directive_block_comment)*
```

### `directive_block_comment`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_argument_lexeme`](#macro_argument_lexeme), [`directive_trivia`](#directive_trivia)
- emits: the default envelope (no `->` annotation)

```ebnf
directive_block_comment := block_comment_multiline
                        | block_comment_line
```

### `block_comment_multiline`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`directive_block_comment`](#directive_block_comment)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
block_comment_multiline := /\/\*([^*]|\*+[^*\/])*\*+\//
```

### `block_comment_line`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_block_comment`](#directive_block_comment)
- emits: the default envelope (no `->` annotation)

```ebnf
block_comment_line := /\/\*(?:[^*\r\n]|\*+[^*\/\r\n])*\*+\//
```

### `newline`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_undef`](#pp_undef), [`pp_timescale`](#pp_timescale), [`pp_default_nettype`](#pp_default_nettype), [`pp_celldefine`](#pp_celldefine), [`pp_endcelldefine`](#pp_endcelldefine), [`pp_resetall`](#pp_resetall), [`pp_undefineall`](#pp_undefineall), [`pp_unconnected_drive`](#pp_unconnected_drive), [`pp_nounconnected_drive`](#pp_nounconnected_drive), [`pp_begin_keywords`](#pp_begin_keywords), [`pp_end_keywords`](#pp_end_keywords), [`pp_if_branch`](#pp_if_branch), [`pp_elsif_branch`](#pp_elsif_branch), [`pp_else_branch`](#pp_else_branch), [`pp_endif`](#pp_endif), [`blank_line_text`](#blank_line_text), [`text_run_end`](#text_run_end), [`define_end`](#define_end)
- emits: the default envelope (no `->` annotation)

```ebnf
newline := inline_trivia /\r?\n/
```

### `assign`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pragma_expression`](#pragma_expression)
- emits: the default envelope (no `->` annotation)

```ebnf
assign := directive_trivia /=/
```

### `comma`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pragma_expression_list`](#pragma_expression_list), [`macro_default_group_atom`](#macro_default_group_atom)
- emits: the default envelope (no `->` annotation)

```ebnf
comma := directive_trivia /,/
```

### `colon`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_leaf`](#macro_default_leaf)
- emits: the default envelope (no `->` annotation)

```ebnf
colon := directive_trivia /:/
```

### `question`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_leaf`](#macro_default_leaf)
- emits: the default envelope (no `->` annotation)

```ebnf
question := directive_trivia /\?/
```

### `bang`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`ifdef_unary`](#ifdef_unary)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
bang := directive_trivia /!/
```

### `logical_or`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`ifdef_or`](#ifdef_or)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
logical_or := directive_trivia /\|\|/
```

### `logical_and`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`ifdef_and`](#ifdef_and)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
logical_and := directive_trivia /&&/
```

### `lparen`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pragma_value_list`](#pragma_value_list), [`macro_usage_arguments`](#macro_usage_arguments), [`macro_argument_group`](#macro_argument_group), [`macro_default_paren_group`](#macro_default_paren_group), [`ifdef_paren_expression`](#ifdef_paren_expression), [`ifdef_primary`](#ifdef_primary)
- emits: the default envelope (no `->` annotation)

```ebnf
lparen := directive_trivia /\(/
```

### `formals_open`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_define`](#pp_define), [`macro_formals`](#macro_formals)
- emits: the default envelope (no `->` annotation)

```ebnf
formals_open := /\(/
```

### `rparen`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pragma_value_list`](#pragma_value_list), [`macro_usage_arguments`](#macro_usage_arguments), [`macro_argument_group`](#macro_argument_group), [`macro_default_paren_group`](#macro_default_paren_group), [`ifdef_paren_expression`](#ifdef_paren_expression), [`ifdef_primary`](#ifdef_primary)
- emits: the default envelope (no `->` annotation)

```ebnf
rparen := directive_trivia /\)/
```

### `kw_define`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_define`](#pp_define), [`group_directive_word`](#group_directive_word), [`pp_define_escaped_formals`](#pp_define_escaped_formals)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_define := inline_trivia /`define\b/
```

### `kw_undef`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_undef`](#pp_undef), [`group_directive_word`](#group_directive_word)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_undef := inline_trivia /`undef\b/
```

### `kw_include`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_include`](#pp_include), [`group_directive_word`](#group_directive_word), [`mid_line_directive`](#mid_line_directive)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_include := inline_trivia /`include\b/
```

### `kw_ifdef`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_if_keyword`](#pp_if_keyword), [`conditional_keyword`](#conditional_keyword)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_ifdef := inline_trivia /`ifdef\b/
```

### `kw_ifndef`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_if_keyword`](#pp_if_keyword), [`conditional_keyword`](#conditional_keyword)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_ifndef := inline_trivia /`ifndef\b/
```

### `kw_elsif`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_elsif_branch`](#pp_elsif_branch), [`conditional_keyword`](#conditional_keyword)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_elsif := inline_trivia /`elsif\b/
```

### `kw_else`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_else_branch`](#pp_else_branch), [`conditional_keyword`](#conditional_keyword)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_else := inline_trivia /`else\b/
```

### `kw_endif`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_endif`](#pp_endif), [`conditional_keyword`](#conditional_keyword)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_endif := inline_trivia /`endif\b/
```

### `kw_timescale`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_timescale`](#pp_timescale), [`group_directive_word`](#group_directive_word)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_timescale := inline_trivia /`timescale\b/
```

### `kw_default_nettype`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_default_nettype`](#pp_default_nettype), [`group_directive_word`](#group_directive_word)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_default_nettype := inline_trivia /`default_nettype\b/
```

### `kw_celldefine`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_celldefine`](#pp_celldefine), [`group_directive_word`](#group_directive_word)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_celldefine := inline_trivia /`celldefine\b/
```

### `kw_endcelldefine`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_endcelldefine`](#pp_endcelldefine), [`group_directive_word`](#group_directive_word)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_endcelldefine := inline_trivia /`endcelldefine\b/
```

### `kw_resetall`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_resetall`](#pp_resetall), [`group_directive_word`](#group_directive_word)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_resetall := inline_trivia /`resetall\b/
```

### `kw_undefineall`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`pp_undefineall`](#pp_undefineall), [`group_directive_word`](#group_directive_word)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
[>! /\w/]
kw_undefineall := inline_trivia /`undefineall\b/
```

### `kw_unconnected_drive`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_unconnected_drive`](#pp_unconnected_drive), [`group_directive_word`](#group_directive_word)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_unconnected_drive := inline_trivia /`unconnected_drive\b/
```

### `kw_nounconnected_drive`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_nounconnected_drive`](#pp_nounconnected_drive), [`group_directive_word`](#group_directive_word)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_nounconnected_drive := inline_trivia /`nounconnected_drive\b/
```

### `kw_pragma`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_pragma`](#pp_pragma), [`group_directive_word`](#group_directive_word)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_pragma := inline_trivia /`pragma\b/
```

### `kw_line`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_line`](#pp_line)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_line := line_space /`line\b/
```

### `kw_line_word`

- live under: every profile (no `@profiles` gate)
- referenced by: [`group_directive_word`](#group_directive_word), [`mid_line_directive`](#mid_line_directive)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_line_word := inline_trivia /`line\b/
```

### `kw_begin_keywords`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_begin_keywords`](#pp_begin_keywords), [`group_directive_word`](#group_directive_word)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_begin_keywords := inline_trivia /`begin_keywords\b/
```

### `kw_end_keywords`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_end_keywords`](#pp_end_keywords), [`group_directive_word`](#group_directive_word)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_end_keywords := inline_trivia /`end_keywords\b/
```

### `directive_keyword`

- live under: every profile (no `@profiles` gate)
- referenced by: [`include_macro_usage`](#include_macro_usage), [`pp_non_directive_line`](#pp_non_directive_line), [`mid_line_directive`](#mid_line_directive), [`text_macro_usage`](#text_macro_usage)
- emits: the default envelope (no `->` annotation)

```ebnf
directive_keyword := inline_trivia directive_keyword_word
```

### `directive_keyword_word`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_keyword`](#directive_keyword)
- emits: the default envelope (no `->` annotation)

```ebnf
directive_keyword_word := directive_keyword_word_common
                       | directive_keyword_word_sv
```

### `directive_keyword_word_common`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_keyword_word`](#directive_keyword_word)
- emits: the default envelope (no `->` annotation)

```ebnf
directive_keyword_word_common := /`(?:define|undef|include|ifdef|ifndef|elsif|else|endif|timescale|default_nettype|celldefine|endcelldefine|resetall|unconnected_drive|nounconnected_drive|pragma|line|begin_keywords|end_keywords)\b/
```

### `directive_keyword_word_sv`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`directive_keyword_word`](#directive_keyword_word)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
directive_keyword_word_sv := /`undefineall\b/
```

### `pp_group_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_if_branch`](#pp_if_branch), [`pp_elsif_branch`](#pp_elsif_branch), [`pp_else_branch`](#pp_else_branch)
- emits: a typed shape (return_object)

```ebnf
@quantified_separator: { insert: "\n", satisfied_by: ["\n", "\r\n"] }
@branch_policy: ordered
pp_group_item := pp_item
              | pp_malformed_directive -> {kind: "malformed_directive", body: $1}
```

### `pp_malformed_directive`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_group_item`](#pp_group_item)
- emits: a typed shape (return_object)

```ebnf
pp_malformed_directive := !conditional_keyword group_lexical_line text_run_end -> {text: $2, end: $3}
```

### `group_lexical_line`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_malformed_directive`](#pp_malformed_directive)
- emits: a typed shape (return_scalar)

```ebnf
group_lexical_line := group_lexeme+ -> $text
```

### `group_lexeme`

- live under: every profile (no `@profiles` gate)
- referenced by: [`group_lexical_line`](#group_lexical_line)
- emits: the default envelope (no `->` annotation)

```ebnf
group_lexeme := text_lexeme
             | group_directive_word
```

### `group_directive_word`

- live under: every profile (no `@profiles` gate)
- referenced by: [`group_lexeme`](#group_lexeme)
- emits: the default envelope (no `->` annotation)

```ebnf
group_directive_word := kw_define
                     | kw_undef
                     | kw_undefineall
                     | kw_include
                     | kw_timescale
                     | kw_default_nettype
                     | kw_celldefine
                     | kw_endcelldefine
                     | kw_resetall
                     | kw_unconnected_drive
                     | kw_nounconnected_drive
                     | kw_pragma
                     | kw_line_word
                     | kw_begin_keywords
                     | kw_end_keywords
```

### `conditional_keyword`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_malformed_directive`](#pp_malformed_directive)
- emits: the default envelope (no `->` annotation)

```ebnf
conditional_keyword := kw_ifdef
                    | kw_ifndef
                    | kw_elsif
                    | kw_else
                    | kw_endif
```

### `conditional_tail`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_if_branch`](#pp_if_branch), [`pp_elsif_branch`](#pp_elsif_branch), [`pp_else_branch`](#pp_else_branch), [`pp_endif`](#pp_endif)
- emits: the default envelope (no `->` annotation)

```ebnf
conditional_tail := inline_trivia line_comment
```

### `text_run_end`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_non_directive_line`](#pp_non_directive_line), [`pp_malformed_directive`](#pp_malformed_directive)
- emits: a typed shape (return_scalar)

```ebnf
text_run_end := newline -> $text
             | &mid_line_directive -> $text
             | end_of_input -> $text
```

### `mid_line_directive`

- live under: every profile (no `@profiles` gate)
- referenced by: [`text_run_end`](#text_run_end)
- emits: the default envelope (no `->` annotation)

```ebnf
mid_line_directive := !kw_include !kw_line_word directive_keyword
```

### `end_of_input`

- live under: every profile (no `@profiles` gate)
- referenced by: [`line_end`](#line_end), [`pp_unterminated_layout`](#pp_unterminated_layout), [`text_run_end`](#text_run_end), [`define_end`](#define_end)
- emits: the default envelope (no `->` annotation)

```ebnf
end_of_input := /\z/
```

### `text_run`

- live under: every profile (no `@profiles` gate)
- referenced by: [`non_directive_text`](#non_directive_text)
- emits: a typed shape (return_scalar)

```ebnf
text_run := text_run_head text_lexeme* -> $text
```

### `text_run_head`

- live under: every profile (no `@profiles` gate)
- referenced by: [`text_run`](#text_run)
- emits: the default envelope (no `->` annotation)

```ebnf
text_run_head := text_triple_string
              | text_line_comment
              | text_string
              | text_escaped_identifier
              | text_macro_usage
              | text_chars
              | text_slash
```

### `text_lexeme`

- live under: every profile (no `@profiles` gate)
- referenced by: [`group_lexeme`](#group_lexeme), [`text_run`](#text_run)
- emits: the default envelope (no `->` annotation)

```ebnf
text_lexeme := text_block_comment
            | text_triple_string
            | text_line_comment
            | text_string
            | text_escaped_identifier
            | text_macro_usage
            | text_chars
            | text_slash
```

### `text_block_comment`

- live under: every profile (no `@profiles` gate)
- referenced by: [`text_lexeme`](#text_lexeme)
- emits: the default envelope (no `->` annotation)

```ebnf
text_block_comment := /\/\*([^*]|\*+[^*\/])*\*+\//
```

### `text_line_comment`

- live under: every profile (no `@profiles` gate)
- referenced by: [`text_run_head`](#text_run_head), [`text_lexeme`](#text_lexeme)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\S/, / /, /\t/]
text_line_comment := /\/\/[^\r\n]*/
```

### `text_string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`text_run_head`](#text_run_head), [`text_lexeme`](#text_lexeme)
- emits: the default envelope (no `->` annotation)

```ebnf
text_string := /"(?:[^"\\\r\n]|\\(?:\r?\n|[^\r\n]))*"/
```

### `text_escaped_identifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`text_run_head`](#text_run_head), [`text_lexeme`](#text_lexeme)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\S/]
text_escaped_identifier := /\\[^ \t\r\n]*/
```

### `text_macro_usage`

- live under: every profile (no `@profiles` gate)
- referenced by: [`text_run_head`](#text_run_head), [`text_lexeme`](#text_lexeme)
- emits: the default envelope (no `->` annotation)

```ebnf
text_macro_usage := !directive_keyword bt_identifier
```

### `text_chars`

- live under: every profile (no `@profiles` gate)
- referenced by: [`text_run_head`](#text_run_head), [`text_lexeme`](#text_lexeme)
- emits: the default envelope (no `->` annotation)

```ebnf
text_chars := /(?:[^`"\\\/\r\n]|\/[^\/*`"\\\r\n])+/
```

### `text_slash`

- live under: every profile (no `@profiles` gate)
- referenced by: [`text_run_head`](#text_run_head), [`text_lexeme`](#text_lexeme)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! "/", "*"]
text_slash := /\// !comment_opener_tail
```

### `comment_opener_tail`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_argument_slash`](#macro_argument_slash), [`text_slash`](#text_slash), [`macro_text_slash`](#macro_text_slash)
- emits: the default envelope (no `->` annotation)

```ebnf
comment_opener_tail := /[\/*]/
```

### `p_layout`

- live under: every profile (no `@profiles` gate)
- referenced by: [`version_specifier_2023`](#version_specifier_2023), [`version_specifier_2017`](#version_specifier_2017), [`version_specifier_2005`](#version_specifier_2005), [`p_identifier`](#p_identifier), [`p_slash`](#p_slash), [`p_unsigned_number`](#p_unsigned_number), [`p_time_unit`](#p_time_unit), [`p_nettype_word`](#p_nettype_word), [`p_kw_pull0`](#p_kw_pull0), [`p_kw_pull1`](#p_kw_pull1), [`p_directive_word_common`](#p_directive_word_common), [`p_bt_simple_identifier`](#p_bt_simple_identifier), [`p_bt_escaped_identifier`](#p_bt_escaped_identifier), [`p_escaped_identifier`](#p_escaped_identifier), [`p_directive_word_sv`](#p_directive_word_sv)
- emits: the default envelope (no `->` annotation)

```ebnf
p_layout := p_layout_multiline
         | directive_trivia
```

### `p_layout_multiline`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`p_layout`](#p_layout)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
p_layout_multiline := (space_or_tab | block_comment | p_line_comment_newline | p_newline)*
```

### `p_line_comment_newline`

- live under: every profile (no `@profiles` gate)
- referenced by: [`p_layout_multiline`](#p_layout_multiline)
- emits: the default envelope (no `->` annotation)

```ebnf
p_line_comment_newline := /\/\/[^\r\n]*\r?\n/
```

### `p_newline`

- live under: every profile (no `@profiles` gate)
- referenced by: [`p_layout_multiline`](#p_layout_multiline)
- emits: the default envelope (no `->` annotation)

```ebnf
p_newline := /\r?\n/
```

### `p_identifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`undef_name`](#undef_name), [`condition_name`](#condition_name)
- emits: the default envelope (no `->` annotation)

```ebnf
p_identifier := p_layout /[a-zA-Z_][a-zA-Z0-9_$]*/
```

### `p_slash`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_timescale`](#pp_timescale)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! "/", "*"]
p_slash := p_layout /\//
```

### `p_unsigned_number`

- live under: every profile (no `@profiles` gate)
- referenced by: [`p_time_literal`](#p_time_literal)
- emits: the default envelope (no `->` annotation)

```ebnf
p_unsigned_number := p_layout /[0-9][0-9_]*/
```

### `p_time_unit`

- live under: every profile (no `@profiles` gate)
- referenced by: [`p_time_literal`](#p_time_literal)
- emits: the default envelope (no `->` annotation)

```ebnf
p_time_unit := p_layout /(s|ms|us|ns|ps|fs)\b/
```

### `p_time_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`timescale_value`](#timescale_value)
- emits: a typed shape (return_object)

```ebnf
p_time_literal := p_unsigned_number p_time_unit -> {value: $1, unit: $2}
```

### `p_nettype_word`

- live under: every profile (no `@profiles` gate)
- referenced by: [`nettype_value`](#nettype_value)
- emits: the default envelope (no `->` annotation)

```ebnf
p_nettype_word := p_layout /(?:wire|tri0|tri1|triand|trior|trireg|tri|wand|wor|uwire|none)\b/
```

### `p_kw_pull0`

- live under: every profile (no `@profiles` gate)
- referenced by: [`p_pull_drive`](#p_pull_drive)
- emits: the default envelope (no `->` annotation)

```ebnf
p_kw_pull0 := p_layout /pull0\b/
```

### `p_kw_pull1`

- live under: every profile (no `@profiles` gate)
- referenced by: [`p_pull_drive`](#p_pull_drive)
- emits: the default envelope (no `->` annotation)

```ebnf
p_kw_pull1 := p_layout /pull1\b/
```

### `p_macro_usage`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_timescale`](#pp_timescale), [`timescale_value`](#timescale_value), [`nettype_param`](#nettype_param), [`drive_param`](#drive_param), [`version_param`](#version_param), [`undef_name`](#undef_name), [`condition_name`](#condition_name), [`ifdef_primary`](#ifdef_primary)
- emits: a typed shape (return_object)

```ebnf
p_macro_usage := !p_directive_word p_bt_identifier macro_usage_arguments? -> {kind: "macro_usage", name: $2, arguments: $3}
```

### `p_directive_word`

- live under: every profile (no `@profiles` gate)
- referenced by: [`p_macro_usage`](#p_macro_usage), [`line_macro_usage`](#line_macro_usage)
- emits: the default envelope (no `->` annotation)

```ebnf
p_directive_word := p_directive_word_common
                 | p_directive_word_sv
```

### `p_directive_word_common`

- live under: every profile (no `@profiles` gate)
- referenced by: [`p_directive_word`](#p_directive_word)
- emits: the default envelope (no `->` annotation)

```ebnf
p_directive_word_common := p_layout /`(?:define|undef|include|ifdef|ifndef|elsif|else|endif|timescale|default_nettype|celldefine|endcelldefine|resetall|unconnected_drive|nounconnected_drive|pragma|line|begin_keywords|end_keywords)\b/
```

### `p_bt_identifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`p_macro_usage`](#p_macro_usage), [`line_macro_usage`](#line_macro_usage)
- emits: the default envelope (no `->` annotation)

```ebnf
p_bt_identifier := p_bt_simple_identifier
                | p_bt_escaped_identifier
```

### `p_bt_simple_identifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`p_bt_identifier`](#p_bt_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
p_bt_simple_identifier := p_layout /`[a-zA-Z_][a-zA-Z0-9_$]*/
```

### `p_bt_escaped_identifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`p_bt_identifier`](#p_bt_identifier)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\S/]
p_bt_escaped_identifier := p_layout /`\\[^ \t\r\n]+/
```

### `line_macro_usage`

- live under: every profile (no `@profiles` gate)
- referenced by: [`line_number`](#line_number), [`line_filename`](#line_filename), [`line_level`](#line_level)
- emits: a typed shape (return_object)

```ebnf
line_macro_usage := line_space !p_directive_word p_bt_identifier macro_usage_arguments? -> {kind: "macro_usage", name: $3, arguments: $4}
```

### `timescale_value`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_timescale`](#pp_timescale)
- emits: the default envelope (no `->` annotation)

```ebnf
timescale_value := p_time_literal
                | p_macro_usage
```

### `nettype_param`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_default_nettype`](#pp_default_nettype)
- emits: the default envelope (no `->` annotation)

```ebnf
nettype_param := nettype_value
              | p_macro_usage
```

### `drive_param`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_unconnected_drive`](#pp_unconnected_drive)
- emits: the default envelope (no `->` annotation)

```ebnf
drive_param := p_pull_drive
            | p_macro_usage
```

### `p_pull_drive`

- live under: every profile (no `@profiles` gate)
- referenced by: [`drive_param`](#drive_param)
- emits: a typed shape (return_object)

```ebnf
p_pull_drive := p_kw_pull0 -> {kind: "pull0"}
             | p_kw_pull1 -> {kind: "pull1"}
```

### `version_param`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_begin_keywords`](#pp_begin_keywords)
- emits: the default envelope (no `->` annotation)

```ebnf
version_param := version_specifier
              | p_macro_usage
```

### `undef_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_undef`](#pp_undef)
- emits: the default envelope (no `->` annotation)

```ebnf
undef_name := p_identifier
           | p_escaped_identifier
           | p_macro_usage
```

### `condition_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`if_condition`](#if_condition)
- emits: the default envelope (no `->` annotation)

```ebnf
condition_name := p_identifier
               | p_escaped_identifier
               | p_macro_usage
```

### `p_escaped_identifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`undef_name`](#undef_name), [`condition_name`](#condition_name), [`ifdef_primary`](#ifdef_primary)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\S/]
p_escaped_identifier := p_layout /\\[^ \t\r\n]+/
```

### `formal_ws`

- live under: every profile (no `@profiles` gate)
- referenced by: [`formal_name`](#formal_name), [`formal_comma`](#formal_comma), [`formal_rparen`](#formal_rparen), [`formal_assign`](#formal_assign)
- emits: the default envelope (no `->` annotation)

```ebnf
formal_ws := (space_or_tab | formal_newline | tolerated_formal_newline)*
```

### `formal_newline`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`formal_ws`](#formal_ws)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
formal_newline := /\r?\n/
```

### `tolerated_formal_newline`

- live under: `sv_2023_tolerant` only
- referenced by: [`formal_ws`](#formal_ws)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023_tolerant"]
tolerated_formal_newline := /\r?\n/
```

### `formal_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_formal`](#macro_formal)
- emits: the default envelope (no `->` annotation)

```ebnf
formal_name := formal_ws /[a-zA-Z_][a-zA-Z0-9_$]*/
```

### `formal_comma`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_formals`](#macro_formals)
- emits: the default envelope (no `->` annotation)

```ebnf
formal_comma := formal_ws /,/
```

### `formal_rparen`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_formals`](#macro_formals)
- emits: the default envelope (no `->` annotation)

```ebnf
formal_rparen := formal_ws /\)/
```

### `formal_assign`

- live under: every profile (no `@profiles` gate)
- referenced by: [`formal_default`](#formal_default)
- emits: the default envelope (no `->` annotation)

```ebnf
formal_assign := formal_ws /=/
```

### `p_directive_word_sv`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`p_directive_word`](#p_directive_word)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
p_directive_word_sv := p_layout /`undefineall\b/
```

### `text_triple_string`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`text_run_head`](#text_run_head), [`text_lexeme`](#text_lexeme)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
text_triple_string := /"""(?:[^"\\]|\\[\s\S]|"(?:[^"\\]|\\[\s\S])|""(?:[^"\\]|\\[\s\S]))*"""/
```

### `if_condition`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_if_branch`](#pp_if_branch), [`pp_elsif_branch`](#pp_elsif_branch)
- emits: the default envelope (no `->` annotation)

```ebnf
if_condition := condition_name
             | ifdef_paren_expression
```

### `ifdef_paren_expression`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`if_condition`](#if_condition)
- emits: a typed shape (return_object)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
ifdef_paren_expression := lparen ifdef_implication rparen -> {kind: "expression", expression: $2}
```

### `ifdef_implication`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`ifdef_paren_expression`](#ifdef_paren_expression), [`ifdef_implication`](#ifdef_implication), [`ifdef_primary`](#ifdef_primary)
- emits: a typed shape (return_object, return_scalar)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
ifdef_implication := ifdef_or implication_op ifdef_implication -> {kind: "binary", operator: $2, left: $1, right: $3}
                  | ifdef_or -> $1
```

### `ifdef_or`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`ifdef_implication`](#ifdef_implication), [`ifdef_or`](#ifdef_or)
- emits: a typed shape (return_object, return_scalar)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
ifdef_or := ifdef_and logical_or ifdef_or -> {kind: "binary", operator: "||", left: $1, right: $3}
         | ifdef_and -> $1
```

### `ifdef_and`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`ifdef_or`](#ifdef_or), [`ifdef_and`](#ifdef_and)
- emits: a typed shape (return_object, return_scalar)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
ifdef_and := ifdef_unary logical_and ifdef_and -> {kind: "binary", operator: "&&", left: $1, right: $3}
          | ifdef_unary -> $1
```

### `ifdef_unary`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`ifdef_and`](#ifdef_and), [`ifdef_unary`](#ifdef_unary)
- emits: a typed shape (return_object, return_scalar)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
ifdef_unary := bang ifdef_unary -> {kind: "not", operand: $2}
            | ifdef_primary -> $1
```

### `ifdef_primary`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`ifdef_unary`](#ifdef_unary)
- emits: a typed shape (return_object, return_scalar)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
ifdef_primary := lparen ifdef_implication rparen -> {kind: "group", expression: $2}
              | identifier -> {kind: "identifier", name: $1}
              | p_escaped_identifier -> {kind: "identifier", name: $1}
              | p_macro_usage -> $1
```

### `implication_op`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`ifdef_implication`](#ifdef_implication)
- emits: a typed shape (return_scalar)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
implication_op := directive_trivia /<->/ -> "<->"
               | directive_trivia /->/ -> "->"
```

### `pp_define_escaped_formals`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`pp_define`](#pp_define)
- emits: a typed shape (return_object)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
pp_define_escaped_formals := kw_define macro_escaped_formals_name escaped_name_end macro_formals macro_body? define_end -> {name: $2, formals: $4, body: $5, end: $6}
```

### `escaped_name_end`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`pp_define_escaped_formals`](#pp_define_escaped_formals)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
escaped_name_end := /[ \t]/
```

### `macro_directive_word`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_body_fragment`](#macro_body_fragment)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_directive_word := macro_trivia macro_directive_word_text
```

### `macro_directive_word_text`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_directive_word`](#macro_directive_word)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_directive_word_text := macro_directive_word_sv
                          | macro_directive_word_2005
```

### `macro_directive_word_sv`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_directive_word_text`](#macro_directive_word_text)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
macro_directive_word_sv := /`(?:begin_keywords|celldefine|default_nettype|define|else|elsif|end_keywords|endcelldefine|endif|ifdef|ifndef|include|line|nounconnected_drive|pragma|resetall|timescale|unconnected_drive|undef|undefineall)\b/
```

### `macro_directive_word_2005`

- live under: `verilog_2005` only
- referenced by: [`macro_directive_word_text`](#macro_directive_word_text)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005"]
macro_directive_word_2005 := /`(?:begin_keywords|celldefine|default_nettype|define|else|elsif|end_keywords|endcelldefine|endif|ifdef|ifndef|include|line|nounconnected_drive|pragma|resetall|timescale|unconnected_drive|undef)\b/
```

### `macro_text_slash`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_text_run_line`](#macro_text_run_line), [`macro_text_run_2023`](#macro_text_run_2023)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! "/", "*"]
macro_text_slash := /\// !comment_opener_tail
```

### `define_end`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_define`](#pp_define), [`pp_define_escaped_formals`](#pp_define_escaped_formals)
- emits: a typed shape (return_scalar)

```ebnf
define_end := newline -> $text
           | macro_trivia end_of_input -> $text
```

### `macro_trivia`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_body_text_line`](#macro_body_text_line), [`macro_body_text_2023`](#macro_body_text_2023), [`macro_line_continuation`](#macro_line_continuation), [`macro_reference_simple`](#macro_reference_simple), [`macro_reference_escaped`](#macro_reference_escaped), [`macro_token_paste`](#macro_token_paste), [`macro_stringize`](#macro_stringize), [`macro_escaped_quote`](#macro_escaped_quote), [`macro_directive_word`](#macro_directive_word), [`define_end`](#define_end), [`macro_lparen`](#macro_lparen), [`macro_rparen`](#macro_rparen), [`macro_comma`](#macro_comma), [`macro_question`](#macro_question), [`macro_colon`](#macro_colon)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_trivia := (space_or_tab | macro_block_comment)*
```

### `macro_block_comment`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_trivia`](#macro_trivia)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_block_comment := macro_block_comment_line
                    | macro_block_comment_2023
```

### `macro_block_comment_line`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`macro_block_comment`](#macro_block_comment)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
macro_block_comment_line := /\/\*(?:[^*\\\r\n]|\\\r?\n|\\[^\r\n]|\*+(?:[^*\/\\\r\n]|\\\r?\n|\\[^\r\n]))*\*+\//
```

### `macro_block_comment_2023`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_block_comment`](#macro_block_comment)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_block_comment_2023 := /\/\*([^*]|\*+[^*\/])*\*+\//
```

### `macro_lparen`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_body_fragment`](#macro_body_fragment)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_lparen := macro_trivia /\(/
```

### `macro_rparen`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_body_fragment`](#macro_body_fragment)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_rparen := macro_trivia /\)/
```

### `macro_comma`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_body_fragment`](#macro_body_fragment)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_comma := macro_trivia /,/
```

### `macro_question`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_body_fragment`](#macro_body_fragment)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_question := macro_trivia /\?/
```

### `macro_colon`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_body_fragment`](#macro_body_fragment)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_colon := macro_trivia /:/
```

<!-- END DERIVED -->
