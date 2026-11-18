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
| grammar bytes (sha256) — tier 1 compares this with the file | `4801275133a7f1c41cc72e04480d89634e68ff059f4c3cac65d65cef765eae07` |
| raw AST (sha256 of what the code generator reads; comments never reach it) | `f802fc93b71b48c11dab04245bf152bf7381461b7b35ca551493459b97948ac7` |
| rules | 342 |
| first rule | [`systemverilog_preprocessor_file`](#systemverilog_preprocessor_file) |
| rules marked `@entry: true` | [`systemverilog_preprocessor_file`](#systemverilog_preprocessor_file) |
| `@default_profile` | `sv_2017` |
| profiles a rule is gated to (`@profiles`) | `sv_2017`, `sv_2023`, `sv_2023_tolerant`, `verilog_2005` |
| profile-gated rules | 100 |
| rules with a return annotation (`->`) | 93 |
| `->` annotations written in the grammar | 184: 140 `return_object`, 5 `return_array`, 39 `return_scalar` (one per `->`; the generator's per-branch inventory lists one entry per alternative an annotation types, so it can count more) |
| AST `type` / `kind` values the annotations emit | 56 |

## Profiles

A rule with no `@profiles` line is live under every profile. A gated rule is live only under the profiles it lists; under any other profile the parser behaves as if the rule did not exist.

| profile | gated rules that list it |
|---|---:|
| `sv_2017` (the default) | 48 |
| `sv_2023` | 67 |
| `sv_2023_tolerant` | 68 |
| `verilog_2005` | 27 |

| gated rule | live only under |
|---|---|
| [`pp_undefineall`](#pp_undefineall) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`version_specifier_2023`](#version_specifier_2023) | `sv_2023`, `sv_2023_tolerant` |
| [`version_specifier_2017`](#version_specifier_2017) | `sv_2017` |
| [`version_specifier_2005`](#version_specifier_2005) | `verilog_2005` |
| [`macro_argument_string_older`](#macro_argument_string_older) | `verilog_2005`, `sv_2017` |
| [`macro_argument_quoted_2023`](#macro_argument_quoted_2023) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_argument_triple_string`](#macro_argument_triple_string) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_argument_string_2023`](#macro_argument_string_2023) | `sv_2023`, `sv_2023_tolerant` |
| [`triple_quote_ahead`](#triple_quote_ahead) | `sv_2023`, `sv_2023_tolerant` |
| [`formal_default`](#formal_default) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`macro_default_chunk_multiline`](#macro_default_chunk_multiline) | `verilog_2005`, `sv_2017` |
| [`macro_default_chunk_line`](#macro_default_chunk_line) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_default_piece_multiline`](#macro_default_piece_multiline) | `verilog_2005`, `sv_2017` |
| [`macro_default_piece_line`](#macro_default_piece_line) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_default_run_multiline`](#macro_default_run_multiline) | `verilog_2005`, `sv_2017` |
| [`macro_default_run_line`](#macro_default_run_line) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_string_ahead`](#macro_string_ahead) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`macro_string_region`](#macro_string_region) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`macro_string_quote`](#macro_string_quote) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`macro_string_quote_2023`](#macro_string_quote_2023) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_string_quote_2017`](#macro_string_quote_2017) | `sv_2017` |
| [`macro_string_trivia`](#macro_string_trivia) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`macro_string_fragment`](#macro_string_fragment) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`macro_string_fragment_text`](#macro_string_fragment_text) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`macro_string_text_run_2017`](#macro_string_text_run_2017) | `sv_2017` |
| [`macro_string_piece_2017`](#macro_string_piece_2017) | `sv_2017` |
| [`macro_string_chunk_2017`](#macro_string_chunk_2017) | `sv_2017` |
| [`macro_string_text_run_2023`](#macro_string_text_run_2023) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_string_piece_2023`](#macro_string_piece_2023) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_string_triple_string`](#macro_string_triple_string) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_string_chunk`](#macro_string_chunk) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_triple_string_region`](#macro_triple_string_region) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_triple_string_fragment`](#macro_triple_string_fragment) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_triple_string_fragment_text`](#macro_triple_string_fragment_text) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_triple_string_chunk`](#macro_triple_string_chunk) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_text_run_line`](#macro_text_run_line) | `verilog_2005`, `sv_2017` |
| [`macro_text_chunk_line`](#macro_text_chunk_line) | `verilog_2005`, `sv_2017` |
| [`macro_text_quote_line`](#macro_text_quote_line) | `verilog_2005`, `sv_2017` |
| [`macro_text_string_continued_2023`](#macro_text_string_continued_2023) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_text_run_2023`](#macro_text_run_2023) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_text_piece_2023`](#macro_text_piece_2023) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_text_string_2023`](#macro_text_string_2023) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_text_string`](#macro_text_string) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_text_chunk_2023`](#macro_text_chunk_2023) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_text_quote_2023`](#macro_text_quote_2023) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_text_comment_continued`](#macro_text_comment_continued) | `verilog_2005`, `sv_2017` |
| [`macro_text_comment_multiline`](#macro_text_comment_multiline) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_token_paste`](#macro_token_paste) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`macro_stringize`](#macro_stringize) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`macro_token_paste_text`](#macro_token_paste_text) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`macro_stringize_text`](#macro_stringize_text) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`macro_escaped_quote_text`](#macro_escaped_quote_text) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`macro_triple_stringize_text`](#macro_triple_stringize_text) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_escaped_formals_name`](#macro_escaped_formals_name) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_escaped_formals_name_text`](#macro_escaped_formals_name_text) | `sv_2023`, `sv_2023_tolerant` |
| [`directive_name_word_sv`](#directive_name_word_sv) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`directive_name_word_2005`](#directive_name_word_2005) | `verilog_2005` |
| [`angle_path`](#angle_path) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`block_comment_multiline`](#block_comment_multiline) | `verilog_2005`, `sv_2017` |
| [`bang`](#bang) | `sv_2023`, `sv_2023_tolerant` |
| [`logical_or`](#logical_or) | `sv_2023`, `sv_2023_tolerant` |
| [`logical_and`](#logical_and) | `sv_2023`, `sv_2023_tolerant` |
| [`kw_undefineall`](#kw_undefineall) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`directive_keyword_word_sv`](#directive_keyword_word_sv) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`text_string_2023`](#text_string_2023) | `sv_2023`, `sv_2023_tolerant` |
| [`text_string_older`](#text_string_older) | `verilog_2005`, `sv_2017` |
| [`p_layout_multiline`](#p_layout_multiline) | `verilog_2005`, `sv_2017` |
| [`macro_usage_arguments_line`](#macro_usage_arguments_line) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_usage_arguments_lines`](#macro_usage_arguments_lines) | `verilog_2005`, `sv_2017` |
| [`macro_argument_line_atom`](#macro_argument_line_atom) | `verilog_2005`, `sv_2017` |
| [`macro_argument_group_lines`](#macro_argument_group_lines) | `verilog_2005`, `sv_2017` |
| [`macro_argument_square_lines`](#macro_argument_square_lines) | `verilog_2005`, `sv_2017` |
| [`macro_argument_curly_lines`](#macro_argument_curly_lines) | `verilog_2005`, `sv_2017` |
| [`macro_argument_in_square_lines`](#macro_argument_in_square_lines) | `verilog_2005`, `sv_2017` |
| [`macro_argument_in_curly_lines`](#macro_argument_in_curly_lines) | `verilog_2005`, `sv_2017` |
| [`macro_argument_string_lines`](#macro_argument_string_lines) | `verilog_2005`, `sv_2017` |
| [`macro_argument_line_break`](#macro_argument_line_break) | `verilog_2005`, `sv_2017` |
| [`macro_argument_line_comment`](#macro_argument_line_comment) | `verilog_2005`, `sv_2017` |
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
| [`implication_iff`](#implication_iff) | `sv_2023`, `sv_2023_tolerant` |
| [`implication_if`](#implication_if) | `sv_2023`, `sv_2023_tolerant` |
| [`pp_define_escaped_formals`](#pp_define_escaped_formals) | `sv_2023`, `sv_2023_tolerant` |
| [`escaped_name_end`](#escaped_name_end) | `sv_2023`, `sv_2023_tolerant` |
| [`macro_directive_word_sv`](#macro_directive_word_sv) | `sv_2017`, `sv_2023`, `sv_2023_tolerant` |
| [`macro_directive_word_2005`](#macro_directive_word_2005) | `verilog_2005` |
| [`macro_block_comment_line`](#macro_block_comment_line) | `verilog_2005`, `sv_2017` |
| [`macro_block_comment_2023`](#macro_block_comment_2023) | `sv_2023`, `sv_2023_tolerant` |
| [`refused_directive_empty`](#refused_directive_empty) | `sv_2023`, `sv_2023_tolerant` |
| [`refused_parenthesized_condition`](#refused_parenthesized_condition) | `sv_2017`, `verilog_2005` |
| [`refused_define_list_unclosed`](#refused_define_list_unclosed) | `sv_2023`, `sv_2023_tolerant` |
| [`refused_triple_string_open`](#refused_triple_string_open) | `sv_2023`, `sv_2023_tolerant` |

## AST shapes: every `type` / `kind` value and the rules that emit it

| value | field | emitted by |
|---|---|---|
| `angle` | `kind` | [`include_path`](#include_path) |
| `begin_keywords` | `kind` | [`pp_directive`](#pp_directive) |
| `binary` | `kind` | [`ifdef_implication`](#ifdef_implication), [`ifdef_or`](#ifdef_or), [`ifdef_and`](#ifdef_and) |
| `blank` | `kind` | [`pp_blank_line`](#pp_blank_line) |
| `blank_line` | `kind` | [`pp_item`](#pp_item) |
| `celldefine` | `kind` | [`pp_directive`](#pp_directive) |
| `colon` | `kind` | [`macro_default_leaf`](#macro_default_leaf), [`macro_string_fragment_text`](#macro_string_fragment_text), [`macro_triple_string_fragment_text`](#macro_triple_string_fragment_text), [`macro_fragment_text`](#macro_fragment_text) |
| `comma` | `kind` | [`macro_default_group_atom`](#macro_default_group_atom), [`macro_string_fragment_text`](#macro_string_fragment_text), [`macro_triple_string_fragment_text`](#macro_triple_string_fragment_text), [`macro_fragment_text`](#macro_fragment_text) |
| `conditional` | `kind` | [`pp_directive`](#pp_directive) |
| `curly_group` | `kind` | [`macro_default_curly_group`](#macro_default_curly_group) |
| `default_nettype` | `kind` | [`pp_directive`](#pp_directive) |
| `define` | `kind` | [`pp_directive`](#pp_directive) |
| `directive` | `kind` | [`macro_string_fragment_text`](#macro_string_fragment_text), [`macro_triple_string_fragment_text`](#macro_triple_string_fragment_text), [`macro_fragment_text`](#macro_fragment_text) |
| `end_keywords` | `kind` | [`pp_directive`](#pp_directive) |
| `endcelldefine` | `kind` | [`pp_directive`](#pp_directive) |
| `escaped_quote` | `kind` | [`macro_string_fragment_text`](#macro_string_fragment_text), [`macro_triple_string_fragment_text`](#macro_triple_string_fragment_text), [`macro_fragment_text`](#macro_fragment_text) |
| `expression` | `kind` | [`ifdef_paren_expression`](#ifdef_paren_expression) |
| `group` | `kind` | [`ifdef_primary`](#ifdef_primary) |
| `identifier` | `kind` | [`pragma_value`](#pragma_value), [`nettype_value`](#nettype_value), [`ifdef_primary`](#ifdef_primary) |
| `ifdef` | `kind` | [`pp_if_keyword`](#pp_if_keyword) |
| `ifndef` | `kind` | [`pp_if_keyword`](#pp_if_keyword) |
| `include` | `kind` | [`pp_directive`](#pp_directive) |
| `keyword` | `kind` | [`pragma_expression_next`](#pragma_expression_next), [`pragma_expression`](#pragma_expression) |
| `keyword_value` | `kind` | [`pragma_expression_next`](#pragma_expression_next), [`pragma_expression`](#pragma_expression) |
| `line` | `kind` | [`pp_directive`](#pp_directive) |
| `line_continuation` | `kind` | [`macro_string_fragment_text`](#macro_string_fragment_text), [`macro_triple_string_fragment_text`](#macro_triple_string_fragment_text), [`macro_fragment_text`](#macro_fragment_text) |
| `list` | `kind` | [`pragma_value`](#pragma_value) |
| `lparen` | `kind` | [`macro_string_fragment_text`](#macro_string_fragment_text), [`macro_triple_string_fragment_text`](#macro_triple_string_fragment_text), [`macro_fragment_text`](#macro_fragment_text) |
| `macro` | `kind` | [`include_path`](#include_path) |
| `macro_reference` | `kind` | [`macro_default_leaf`](#macro_default_leaf), [`macro_string_fragment_text`](#macro_string_fragment_text), [`macro_triple_string_fragment_text`](#macro_triple_string_fragment_text), [`macro_fragment_text`](#macro_fragment_text) |
| `macro_usage` | `kind` | [`p_macro_usage`](#p_macro_usage), [`line_macro_usage`](#line_macro_usage) |
| `malformed_directive` | `kind` | [`pp_group_item`](#pp_group_item) |
| `non_directive_line` | `kind` | [`pp_item`](#pp_item) |
| `not` | `kind` | [`ifdef_unary`](#ifdef_unary) |
| `nounconnected_drive` | `kind` | [`pp_directive`](#pp_directive) |
| `number` | `kind` | [`pragma_value`](#pragma_value) |
| `paren_group` | `kind` | [`macro_default_paren_group`](#macro_default_paren_group) |
| `pragma` | `kind` | [`pp_directive`](#pp_directive) |
| `pull0` | `kind` | [`p_pull_drive`](#p_pull_drive) |
| `pull1` | `kind` | [`p_pull_drive`](#p_pull_drive) |
| `question` | `kind` | [`macro_default_leaf`](#macro_default_leaf), [`macro_string_fragment_text`](#macro_string_fragment_text), [`macro_triple_string_fragment_text`](#macro_triple_string_fragment_text), [`macro_fragment_text`](#macro_fragment_text) |
| `quoted` | `kind` | [`include_path`](#include_path) |
| `resetall` | `kind` | [`pp_directive`](#pp_directive) |
| `rparen` | `kind` | [`macro_string_fragment_text`](#macro_string_fragment_text), [`macro_triple_string_fragment_text`](#macro_triple_string_fragment_text), [`macro_fragment_text`](#macro_fragment_text) |
| `square_group` | `kind` | [`macro_default_square_group`](#macro_default_square_group) |
| `string` | `kind` | [`pragma_value`](#pragma_value) |
| `stringize` | `kind` | [`macro_default_leaf`](#macro_default_leaf), [`macro_string_region`](#macro_string_region), [`macro_triple_string_fragment_text`](#macro_triple_string_fragment_text), [`macro_fragment_text`](#macro_fragment_text) |
| `systemverilog_preprocessor_file` | `type` | [`systemverilog_preprocessor_file`](#systemverilog_preprocessor_file) |
| `text` | `kind` | [`macro_default_atom`](#macro_default_atom), [`macro_default_leaf`](#macro_default_leaf), [`macro_default_in_square`](#macro_default_in_square), [`macro_default_in_curly`](#macro_default_in_curly), [`macro_string_fragment_text`](#macro_string_fragment_text), [`macro_triple_string_fragment_text`](#macro_triple_string_fragment_text), [`macro_fragment_text`](#macro_fragment_text) |
| `timescale` | `kind` | [`pp_directive`](#pp_directive) |
| `token_paste` | `kind` | [`macro_default_leaf`](#macro_default_leaf), [`macro_string_fragment_text`](#macro_string_fragment_text), [`macro_triple_string_fragment_text`](#macro_triple_string_fragment_text), [`macro_fragment_text`](#macro_fragment_text) |
| `triple_stringize` | `kind` | [`macro_string_fragment_text`](#macro_string_fragment_text), [`macro_triple_string_region`](#macro_triple_string_region), [`macro_fragment_text`](#macro_fragment_text) |
| `unconnected_drive` | `kind` | [`pp_directive`](#pp_directive) |
| `undef` | `kind` | [`pp_directive`](#pp_directive) |
| `undefineall` | `kind` | [`pp_directive`](#pp_directive) |
| `value` | `kind` | [`pragma_expression_next`](#pragma_expression_next), [`pragma_expression`](#pragma_expression) |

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
systemverilog_preprocessor_file := pp_item* refused_top_level? -> {type: "systemverilog_preprocessor_file", items: $1}
```

### `pp_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`systemverilog_preprocessor_file`](#systemverilog_preprocessor_file), [`pp_group_item`](#pp_group_item)
- emits: a typed shape (return_object)

```ebnf
@quantified_separator: { insert: "\n", satisfied_by: ["\n", "\r\n"] }
pp_item := &directive_ahead pp_directive -> {kind: $2.kind, body: $2.body}
        | pp_non_directive_line -> {kind: "non_directive_line",  body: $1}
        | pp_blank_line -> {kind: "blank_line",          body: $1}
```

### `pp_directive`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_item`](#pp_item)
- emits: a typed shape (return_object)

```ebnf
pp_directive := pp_define -> {kind: "define",              body: $1}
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
```

### `directive_ahead`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_item`](#pp_item)
- emits: the default envelope (no `->` annotation)

```ebnf
directive_ahead := /(?:[ \t]+|\/\*([^*]|\*+[^*\/])*\*+\/)*`/
```

### `pp_define`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_directive`](#pp_directive)
- emits: a typed shape (return_object)

```ebnf
pp_define := pp_define_escaped_formals
          | kw_define macro_simple_name formals_open macro_formal_list formal_rparen macro_body? define_end -> {name: $2, formals: $4, body: $6, end: $7, keyword: $1, formals_open: $3, formals_close: $5}
          | kw_define macro_object_name !formals_open macro_body? define_end -> {name: $2, formals: [], body: $4, end: $5, keyword: $1}
```

### `pp_undef`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_directive`](#pp_directive)
- emits: a typed shape (return_object)

```ebnf
pp_undef := kw_undef undef_name directive_comment_tail newline? -> {name: $2, comment: $3, keyword: $1, end: $4}
```

### `pp_include`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_directive`](#pp_directive)
- emits: a typed shape (return_object)

```ebnf
pp_include := kw_include include_path directive_comment_tail line_end -> {path: $2, comment: $3, keyword: $1, end: $4}
```

### `pp_timescale`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_directive`](#pp_directive)
- emits: a typed shape (return_object)

```ebnf
pp_timescale := kw_timescale timescale_value p_slash timescale_value directive_comment_tail newline? -> {unit: $2, precision: $4, comment: $5, keyword: $1, slash: $3, end: $6}
             | kw_timescale p_macro_usage directive_comment_tail newline? -> {macro: $2, comment: $3, keyword: $1, end: $4}
```

### `pp_default_nettype`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_directive`](#pp_directive)
- emits: a typed shape (return_object)

```ebnf
pp_default_nettype := kw_default_nettype nettype_param directive_comment_tail newline? -> {nettype: $2, comment: $3, keyword: $1, end: $4}
```

### `pp_celldefine`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_directive`](#pp_directive)
- emits: a typed shape (return_object)

```ebnf
pp_celldefine := kw_celldefine directive_comment_tail newline? -> {comment: $2, keyword: $1, end: $3}
```

### `pp_endcelldefine`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_directive`](#pp_directive)
- emits: a typed shape (return_object)

```ebnf
pp_endcelldefine := kw_endcelldefine directive_comment_tail newline? -> {comment: $2, keyword: $1, end: $3}
```

### `pp_resetall`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_directive`](#pp_directive)
- emits: a typed shape (return_object)

```ebnf
pp_resetall := kw_resetall directive_comment_tail newline? -> {comment: $2, keyword: $1, end: $3}
```

### `pp_undefineall`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`pp_directive`](#pp_directive)
- emits: a typed shape (return_object)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
pp_undefineall := kw_undefineall directive_comment_tail newline? -> {comment: $2, keyword: $1, end: $3}
```

### `pp_unconnected_drive`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_directive`](#pp_directive)
- emits: a typed shape (return_object)

```ebnf
pp_unconnected_drive := kw_unconnected_drive drive_param directive_comment_tail newline? -> {drive: $2, comment: $3, keyword: $1, end: $4}
```

### `pp_nounconnected_drive`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_directive`](#pp_directive)
- emits: a typed shape (return_object)

```ebnf
pp_nounconnected_drive := kw_nounconnected_drive directive_comment_tail newline? -> {comment: $2, keyword: $1, end: $3}
```

### `pp_pragma`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_directive`](#pp_directive)
- emits: a typed shape (return_object)

```ebnf
pp_pragma := kw_pragma pragma_name pragma_expression_list? directive_comment_tail line_end -> {name: $2, expressions: $3, comment: $4, keyword: $1, end: $5}
```

### `pp_line`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_directive`](#pp_directive)
- emits: a typed shape (return_object)

```ebnf
pp_line := kw_line line_number line_filename line_level line_terminator -> {number: $2, filename: $3, level: $4, keyword: $1, end: $5}
```

### `pp_begin_keywords`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_directive`](#pp_directive)
- emits: a typed shape (return_object)

```ebnf
pp_begin_keywords := kw_begin_keywords version_param directive_comment_tail newline? -> {version: $2, comment: $3, keyword: $1, end: $4}
```

### `pp_end_keywords`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_directive`](#pp_directive)
- emits: a typed shape (return_object)

```ebnf
pp_end_keywords := kw_end_keywords directive_comment_tail newline? -> {comment: $2, keyword: $1, end: $3}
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
- referenced by: [`pragma_expression_next`](#pragma_expression_next), [`pragma_expression`](#pragma_expression)
- emits: the default envelope (no `->` annotation)

```ebnf
pragma_keyword := identifier
```

### `pragma_expression_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_pragma`](#pp_pragma), [`pragma_value`](#pragma_value)
- emits: a typed shape (return_array)

```ebnf
pragma_expression_list := pragma_expression pragma_expression_next* -> [$1, $2*]
```

### `pragma_expression_next`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pragma_expression_list`](#pragma_expression_list)
- emits: a typed shape (return_object)

```ebnf
pragma_expression_next := comma pragma_keyword assign pragma_value -> {kind: "keyword_value", keyword: $2, value: $4, assign: $3, comma: $1}
                       | comma pragma_keyword -> {kind: "keyword", keyword: $2, comma: $1}
                       | comma pragma_value -> {kind: "value", value: $2, comma: $1}
```

### `pragma_expression`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pragma_expression_list`](#pragma_expression_list)
- emits: a typed shape (return_object)

```ebnf
pragma_expression := pragma_keyword assign pragma_value -> {kind: "keyword_value", keyword: $1, value: $3, assign: $2}
                  | pragma_keyword -> {kind: "keyword", keyword: $1}
                  | pragma_value -> {kind: "value", value: $1}
```

### `pragma_value`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pragma_expression_next`](#pragma_expression_next), [`pragma_expression`](#pragma_expression)
- emits: a typed shape (return_object)

```ebnf
pragma_value := lparen pragma_expression_list rparen -> {kind: "list", expressions: $2, open: $1, close: $3}
             | pragma_number -> {kind: "number", text: $1}
             | quoted_string -> {kind: "string", text: $1}
             | identifier -> {kind: "identifier", name: $1}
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
- referenced by: [`pp_include`](#pp_include), [`pp_pragma`](#pp_pragma), [`line_terminator`](#line_terminator), [`refused_directive_empty`](#refused_directive_empty), [`refused_begin_keywords_edition`](#refused_begin_keywords_edition), [`refused_string_open`](#refused_string_open)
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
- referenced by: [`pp_include`](#pp_include), [`refused_include_trailing`](#refused_include_trailing)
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
- referenced by: [`include_macro_usage`](#include_macro_usage), [`macro_usage_arguments_line`](#macro_usage_arguments_line), [`line_macro_usage`](#line_macro_usage)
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
- referenced by: [`macro_argument_atom`](#macro_argument_atom), [`macro_argument_in_square`](#macro_argument_in_square), [`macro_argument_in_curly`](#macro_argument_in_curly)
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
                         | macro_argument_group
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
                        | macro_argument_group
                        | macro_argument_square
                        | macro_argument_curly
                        | macro_argument_lexeme
                        | macro_argument_curly_char
```

### `macro_argument_square_char`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_argument_in_square`](#macro_argument_in_square), [`macro_argument_in_square_lines`](#macro_argument_in_square_lines)
- emits: the default envelope (no `->` annotation)

```ebnf
@sample: ")"
macro_argument_square_char := /[)}]/
```

### `macro_argument_curly_char`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_argument_in_curly`](#macro_argument_in_curly), [`macro_argument_in_curly_lines`](#macro_argument_in_curly_lines)
- emits: the default envelope (no `->` annotation)

```ebnf
@sample: ")"
macro_argument_curly_char := /[)\]]/
```

### `macro_argument_lexeme`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_argument_atom`](#macro_argument_atom), [`macro_argument_in_square`](#macro_argument_in_square), [`macro_argument_in_curly`](#macro_argument_in_curly), [`macro_argument_line_atom`](#macro_argument_line_atom), [`macro_argument_in_square_lines`](#macro_argument_in_square_lines), [`macro_argument_in_curly_lines`](#macro_argument_in_curly_lines)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_argument_lexeme := macro_argument_quoted
                      | directive_block_comment
                      | macro_argument_escaped
                      | macro_argument_slash
```

### `macro_argument_text`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_argument_atom`](#macro_argument_atom), [`macro_argument_in_square`](#macro_argument_in_square), [`macro_argument_in_curly`](#macro_argument_in_curly), [`macro_argument_line_atom`](#macro_argument_line_atom), [`macro_argument_in_square_lines`](#macro_argument_in_square_lines), [`macro_argument_in_curly_lines`](#macro_argument_in_curly_lines)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_argument_text := /[^()\[\]{}"\\\/\r\n]+/
```

### `macro_argument_string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_argument_string_older`](#macro_argument_string_older), [`macro_argument_string_2023`](#macro_argument_string_2023)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_argument_string := /"(?:[^"\\\r\n]|\\[^\r\n])*"/
```

### `macro_argument_quoted`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_argument_lexeme`](#macro_argument_lexeme)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_argument_quoted := macro_argument_quoted_2023
                      | macro_argument_string_older
```

### `macro_argument_string_older`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`macro_argument_quoted`](#macro_argument_quoted)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
macro_argument_string_older := macro_argument_string
```

### `macro_argument_quoted_2023`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_argument_quoted`](#macro_argument_quoted)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_argument_quoted_2023 := macro_argument_triple_string
                           | macro_argument_string_2023
```

### `macro_argument_triple_string`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_argument_quoted_2023`](#macro_argument_quoted_2023)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_argument_triple_string := /"""(?:[^"\\\r\n]|\\[^\r\n]|"(?:[^"\\\r\n]|\\[^\r\n])|""(?:[^"\\\r\n]|\\[^\r\n]))*"""/
```

### `macro_argument_string_2023`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_argument_quoted_2023`](#macro_argument_quoted_2023), [`macro_default_piece_line`](#macro_default_piece_line)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
[>! /"/]
macro_argument_string_2023 := !triple_quote_ahead macro_argument_string
```

### `triple_quote_ahead`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_argument_string_2023`](#macro_argument_string_2023), [`macro_text_string_continued_2023`](#macro_text_string_continued_2023), [`macro_text_string_2023`](#macro_text_string_2023), [`macro_text_quote_2023`](#macro_text_quote_2023), [`text_string_2023`](#text_string_2023)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
triple_quote_ahead := /"""/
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
- referenced by: [`macro_argument_atom`](#macro_argument_atom), [`macro_argument_line_atom`](#macro_argument_line_atom)
- emits: the default envelope (no `->` annotation)

```ebnf
@sample: "}"
macro_argument_stray := /[\]}]/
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
- referenced by: [`pp_directive`](#pp_directive)
- emits: a typed shape (return_object)

```ebnf
pp_conditional := pp_if_branch pp_elsif_branch* pp_else_branch? refused_conditional_end? pp_endif -> {if_branch: $1, elsif_branches: $2, else_branch: $3, endif: $5}
```

### `pp_if_keyword`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_if_branch`](#pp_if_branch)
- emits: a typed shape (return_object)

```ebnf
pp_if_keyword := kw_ifdef -> {kind: "ifdef", token: $1}
              | kw_ifndef -> {kind: "ifndef", token: $1}
```

### `pp_if_branch`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_conditional`](#pp_conditional)
- emits: a typed shape (return_object)

```ebnf
pp_if_branch := pp_if_keyword if_condition conditional_tail? newline? pp_group_item* -> {keyword: $1, macro: $2, tail: $3, items: $5, end: $4}
```

### `pp_elsif_branch`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_conditional`](#pp_conditional)
- emits: a typed shape (return_object)

```ebnf
pp_elsif_branch := kw_elsif if_condition conditional_tail? newline? pp_group_item* -> {macro: $2, tail: $3, items: $5, keyword: $1, end: $4}
```

### `pp_else_branch`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_conditional`](#pp_conditional)
- emits: a typed shape (return_object)

```ebnf
pp_else_branch := kw_else conditional_tail? newline? pp_group_item* -> {tail: $2, items: $4, keyword: $1, end: $3}
```

### `pp_endif`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_conditional`](#pp_conditional)
- emits: a typed shape (return_object)

```ebnf
pp_endif := kw_endif conditional_tail? newline? -> {tail: $2, keyword: $1, end: $3}
```

### `macro_formal_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_define`](#pp_define), [`pp_define_escaped_formals`](#pp_define_escaped_formals)
- emits: a typed shape (return_array)

```ebnf
macro_formal_list := macro_formal macro_formal_next* -> [$1, $2*]
```

### `macro_formal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_formal_list`](#macro_formal_list)
- emits: a typed shape (return_object)

```ebnf
macro_formal := formal_name formal_default? -> {name: $1, default: $2}
```

### `macro_formal_next`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_formal_list`](#macro_formal_list)
- emits: a typed shape (return_object)

```ebnf
macro_formal_next := formal_comma formal_name formal_default? -> {name: $2, default: $3, comma: $1}
```

### `formal_default`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_formal`](#macro_formal), [`macro_formal_next`](#macro_formal_next)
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
- referenced by: [`macro_default_atom`](#macro_default_atom), [`macro_default_in_square`](#macro_default_in_square), [`macro_default_in_curly`](#macro_default_in_curly)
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
                        | macro_default_paren_group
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
                       | macro_default_paren_group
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
macro_default_in_square_char := space_or_tab_opt /[)},]/
```

### `macro_default_in_curly_char`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_in_curly`](#macro_default_in_curly)
- emits: the default envelope (no `->` annotation)

```ebnf
@sample: ")"
macro_default_in_curly_char := space_or_tab_opt /[)\],]/
```

### `macro_default_stray`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_atom`](#macro_default_atom)
- emits: the default envelope (no `->` annotation)

```ebnf
@sample: "}"
macro_default_stray := space_or_tab_opt /[\]}]/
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
- emits: a typed shape (return_scalar)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
macro_default_chunk_multiline := macro_default_piece_multiline+ -> $text
```

### `macro_default_chunk_line`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_default_chunk`](#macro_default_chunk)
- emits: a typed shape (return_scalar)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_default_chunk_line := macro_default_piece_line+ -> $text
```

### `macro_default_piece_multiline`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`macro_default_chunk_multiline`](#macro_default_chunk_multiline)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
macro_default_piece_multiline := macro_default_run_multiline
                              | macro_default_escaped
                              | macro_default_opener_char
```

### `macro_default_piece_line`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_default_chunk_line`](#macro_default_chunk_line)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_default_piece_line := text_triple_string
                         | macro_default_run_line
                         | macro_argument_string_2023
                         | macro_default_escaped
                         | macro_default_opener_char
```

### `macro_default_run_multiline`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`macro_default_piece_multiline`](#macro_default_piece_multiline)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
macro_default_run_multiline := /(?:\/\*([^*]|\*+[^*\/])*\*+\/|"(?:[^"\\\r\n]|\\.)*"|[^`(),?:\[\]{}\\\r\n"\/])+/
```

### `macro_default_run_line`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_default_piece_line`](#macro_default_piece_line)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_default_run_line := /(?:\/\*(?:[^*\r\n]|\*+[^*\/\r\n])*\*+\/|[^`(),?:\[\]{}\\\r\n"\/])+/
```

### `macro_default_escaped`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_piece_multiline`](#macro_default_piece_multiline), [`macro_default_piece_line`](#macro_default_piece_line)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\S/]
macro_default_escaped := /\\[^ \t\r\n]*/
```

### `macro_default_opener_char`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_default_piece_multiline`](#macro_default_piece_multiline), [`macro_default_piece_line`](#macro_default_piece_line)
- emits: the default envelope (no `->` annotation)

```ebnf
@sample: "."
macro_default_opener_char := /[\/.]/ !comment_opener_tail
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
macro_body := macro_body_element+ -> {fragments: [$1**]}
```

### `macro_body_element`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_body`](#macro_body)
- emits: a typed shape (return_scalar)

```ebnf
macro_body_element := &macro_string_ahead macro_triple_string_region -> $2
                   | &macro_string_ahead macro_string_region -> $2
                   | macro_body_fragment -> $1
```

### `macro_string_ahead`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_body_element`](#macro_body_element)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
macro_string_ahead := /(?:[ \t]+|\/\*([^*]|\*+[^*\/])*\*+\/)*`"/
```

### `macro_string_region`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_body_element`](#macro_body_element)
- emits: a typed shape (return_array)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
macro_string_region := macro_trivia macro_string_quote macro_string_fragment* macro_string_trivia macro_string_quote -> [{kind: "stringize", body: [$1, $2]}, $3*, {kind: "stringize", body: [$4, $5]}]
```

### `macro_string_quote`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_string_region`](#macro_string_region), [`macro_fragment_text`](#macro_fragment_text)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
macro_string_quote := macro_string_quote_2023
                   | macro_string_quote_2017
```

### `macro_string_quote_2023`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_string_quote`](#macro_string_quote), [`macro_triple_string_fragment_text`](#macro_triple_string_fragment_text)
- emits: a typed shape (return_scalar)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
[>! /"/]
macro_string_quote_2023 := !macro_triple_stringize_text macro_stringize_text -> $text
```

### `macro_string_quote_2017`

- live under: `sv_2017` only
- referenced by: [`macro_string_quote`](#macro_string_quote)
- emits: a typed shape (return_scalar)

```ebnf
@profiles: ["sv_2017"]
macro_string_quote_2017 := macro_stringize_text -> $text
```

### `macro_string_trivia`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_string_region`](#macro_string_region), [`macro_string_fragment`](#macro_string_fragment), [`macro_triple_string_region`](#macro_triple_string_region), [`macro_triple_string_fragment`](#macro_triple_string_fragment)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
macro_string_trivia := space_or_tab*
```

### `macro_string_fragment`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_string_region`](#macro_string_region)
- emits: a typed shape (return_object)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
macro_string_fragment := macro_string_trivia macro_string_fragment_text -> {kind: $2.kind, body: [$1, $2.text]}
```

### `macro_string_fragment_text`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_string_fragment`](#macro_string_fragment)
- emits: a typed shape (return_object)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
macro_string_fragment_text := /\\\r?\n/ -> {kind: "line_continuation", text: $1}
                           | macro_token_paste_text -> {kind: "token_paste", text: $1}
                           | macro_triple_stringize_text -> {kind: "triple_stringize", text: $1}
                           | macro_escaped_quote_text -> {kind: "escaped_quote", text: $1}
                           | macro_directive_word_text -> {kind: "directive", text: $1}
                           | /`[a-zA-Z_][a-zA-Z0-9_$]*/ -> {kind: "macro_reference", text: $1}
                           | macro_reference_escaped_text -> {kind: "macro_reference", text: $1}
                           | macro_string_text_run_2017 -> {kind: "text", text: $1}
                           | macro_string_text_run_2023 -> {kind: "text", text: $1}
                           | /\(/ -> {kind: "lparen", text: $1}
                           | /\)/ -> {kind: "rparen", text: $1}
                           | /,/ -> {kind: "comma", text: $1}
                           | /\?/ -> {kind: "question", text: $1}
                           | /:/ -> {kind: "colon", text: $1}
```

### `macro_string_text_run_2017`

- live under: `sv_2017` only
- referenced by: [`macro_string_fragment_text`](#macro_string_fragment_text)
- emits: a typed shape (return_scalar)

```ebnf
@profiles: ["sv_2017"]
macro_string_text_run_2017 := macro_string_piece_2017+ -> $text
```

### `macro_string_piece_2017`

- live under: `sv_2017` only
- referenced by: [`macro_string_text_run_2017`](#macro_string_text_run_2017)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2017"]
macro_string_piece_2017 := macro_text_string_continued
                        | macro_string_chunk_2017
                        | macro_text_quote_line
```

### `macro_string_chunk_2017`

- live under: `sv_2017` only
- referenced by: [`macro_string_piece_2017`](#macro_string_piece_2017)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2017"]
macro_string_chunk_2017 := /(?:"(?:[^"\\\r\n]|\\(?:[^\r\n]|\z))*"|\\(?:[^\r\n]|\z)|[^`(),?:\r\n\\"])+/
```

### `macro_string_text_run_2023`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_string_fragment_text`](#macro_string_fragment_text)
- emits: a typed shape (return_scalar)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_string_text_run_2023 := macro_string_piece_2023+ -> $text
```

### `macro_string_piece_2023`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_string_text_run_2023`](#macro_string_text_run_2023)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_string_piece_2023 := macro_string_triple_string
                        | macro_text_string_continued_2023
                        | macro_text_string_2023
                        | macro_string_chunk
                        | macro_text_quote_2023
```

### `macro_string_triple_string`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_string_piece_2023`](#macro_string_piece_2023)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_string_triple_string := /"""(?:[^"\\\r\n]|\\(?:\r?\n|[\s\S])|"(?:[^"\\\r\n]|\\(?:\r?\n|[\s\S]))|""(?:[^"\\\r\n]|\\(?:\r?\n|[\s\S])))*"""/
```

### `macro_string_chunk`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_string_piece_2023`](#macro_string_piece_2023)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_string_chunk := /(?:\\(?:[^\r\n]|\z)|[^`(),?:\r\n\\"])+/
```

### `macro_triple_string_region`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_body_element`](#macro_body_element)
- emits: a typed shape (return_array)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_triple_string_region := macro_trivia macro_triple_stringize_text macro_triple_string_fragment* macro_string_trivia macro_triple_stringize_text -> [{kind: "triple_stringize", body: [$1, $2]}, $3*, {kind: "triple_stringize", body: [$4, $5]}]
```

### `macro_triple_string_fragment`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_triple_string_region`](#macro_triple_string_region)
- emits: a typed shape (return_object)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_triple_string_fragment := macro_string_trivia macro_triple_string_fragment_text -> {kind: $2.kind, body: [$1, $2.text]}
```

### `macro_triple_string_fragment_text`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_triple_string_fragment`](#macro_triple_string_fragment)
- emits: a typed shape (return_object)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_triple_string_fragment_text := /\\\r?\n/ -> {kind: "line_continuation", text: $1}
                                  | macro_token_paste_text -> {kind: "token_paste", text: $1}
                                  | macro_string_quote_2023 -> {kind: "stringize", text: $1}
                                  | macro_escaped_quote_text -> {kind: "escaped_quote", text: $1}
                                  | macro_directive_word_text -> {kind: "directive", text: $1}
                                  | /`[a-zA-Z_][a-zA-Z0-9_$]*/ -> {kind: "macro_reference", text: $1}
                                  | macro_reference_escaped_text -> {kind: "macro_reference", text: $1}
                                  | macro_triple_string_chunk -> {kind: "text", text: $1}
                                  | /\(/ -> {kind: "lparen", text: $1}
                                  | /\)/ -> {kind: "rparen", text: $1}
                                  | /,/ -> {kind: "comma", text: $1}
                                  | /\?/ -> {kind: "question", text: $1}
                                  | /:/ -> {kind: "colon", text: $1}
```

### `macro_triple_string_chunk`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_triple_string_fragment_text`](#macro_triple_string_fragment_text)
- emits: a typed shape (return_scalar)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_triple_string_chunk := /(?:\\(?:[^\r\n]|\z)|[^`(),?:\r\n\\])+/ -> $text
```

### `macro_body_fragment`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_body_element`](#macro_body_element)
- emits: a typed shape (return_object)

```ebnf
macro_body_fragment := macro_trivia macro_fragment_text -> {kind: $2.kind, body: [$1, $2.text]}
```

### `macro_fragment_text`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_body_fragment`](#macro_body_fragment)
- emits: a typed shape (return_object)

```ebnf
macro_fragment_text := /\\\r?\n/ -> {kind: "line_continuation", text: $1}
                    | macro_token_paste_text -> {kind: "token_paste", text: $1}
                    | macro_triple_stringize_text -> {kind: "triple_stringize", text: $1}
                    | macro_string_quote -> {kind: "stringize", text: $1}
                    | macro_escaped_quote_text -> {kind: "escaped_quote", text: $1}
                    | macro_directive_word_text -> {kind: "directive", text: $1}
                    | /`[a-zA-Z_][a-zA-Z0-9_$]*/ -> {kind: "macro_reference", text: $1}
                    | macro_reference_escaped_text -> {kind: "macro_reference", text: $1}
                    | macro_text_run_line -> {kind: "text", text: $1}
                    | macro_text_run_2023 -> {kind: "text", text: $1}
                    | /\(/ -> {kind: "lparen", text: $1}
                    | /\)/ -> {kind: "rparen", text: $1}
                    | /,/ -> {kind: "comma", text: $1}
                    | /\?/ -> {kind: "question", text: $1}
                    | /:/ -> {kind: "colon", text: $1}
```

### `macro_text_run_line`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`macro_fragment_text`](#macro_fragment_text)
- emits: a typed shape (return_scalar)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
macro_text_run_line := (macro_text_slash | macro_text_string_continued | macro_text_chunk_line | macro_text_backslash | macro_text_quote_line) (macro_text_string_continued | macro_text_chunk_line | macro_text_comment_continued | macro_text_slash | macro_text_backslash | macro_text_quote_line)* -> $text
```

### `macro_text_chunk_line`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`macro_text_run_line`](#macro_text_run_line)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
macro_text_chunk_line := /(?:\/\*(?:[^*\r\n]|\*+[^*\/\r\n])*\*+\/|\/\/(?:[^\r\n\\]|\\+[^\r\n\\])*|"(?:[^"\\\r\n]|\\(?:[^\r\n]|\z))*"|[^`(),?:\r\n\\\/"])+/
```

### `macro_text_quote_line`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`macro_string_piece_2017`](#macro_string_piece_2017), [`macro_text_run_line`](#macro_text_run_line)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
@sample: "."
macro_text_quote_line := /[".]/
```

### `macro_text_string_continued`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_string_piece_2017`](#macro_string_piece_2017), [`macro_text_run_line`](#macro_text_run_line), [`macro_text_string_continued_2023`](#macro_text_string_continued_2023)
- emits: the default envelope (no `->` annotation)

```ebnf
@sample: "\"a \\\nb\""
[>! /"/]
macro_text_string_continued := /"(?:[^"\\\r\n]|\\+\r?\n|\\(?:[^\r\n]|\z))*"/
```

### `macro_text_string_continued_2023`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_string_piece_2023`](#macro_string_piece_2023), [`macro_text_piece_2023`](#macro_text_piece_2023)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_text_string_continued_2023 := !triple_quote_ahead macro_text_string_continued
```

### `macro_text_backslash`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_text_run_line`](#macro_text_run_line), [`macro_text_piece_2023`](#macro_text_piece_2023)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_text_backslash := macro_text_name_ending_in_a_backtick
                     | macro_text_escaped_name
                     | macro_text_lone_backslash
```

### `macro_text_escaped_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_text_backslash`](#macro_text_backslash)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\S/]
macro_text_escaped_name := !line_continuation_ahead /\\(?:[^ \t\r\n`\\]|`[^ \t\r\n`"\\a-zA-Z_])+/
```

### `macro_text_name_ending_in_a_backtick`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_text_backslash`](#macro_text_backslash)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\S/]
macro_text_name_ending_in_a_backtick := !line_continuation_ahead /\\(?:[^ \t\r\n`\\]|`[^ \t\r\n`"\\a-zA-Z_])*`/ &macro_text_name_end
```

### `macro_text_name_end`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_text_name_ending_in_a_backtick`](#macro_text_name_ending_in_a_backtick)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_text_name_end := /[ \t\r\n]/
                    | end_of_input
```

### `macro_text_lone_backslash`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_text_backslash`](#macro_text_backslash)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\r/, /\n/]
macro_text_lone_backslash := !line_continuation_ahead /\\/
```

### `line_continuation_ahead`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_text_escaped_name`](#macro_text_escaped_name), [`macro_text_name_ending_in_a_backtick`](#macro_text_name_ending_in_a_backtick), [`macro_text_lone_backslash`](#macro_text_lone_backslash), [`escaped_name_piece`](#escaped_name_piece)
- emits: the default envelope (no `->` annotation)

```ebnf
line_continuation_ahead := /\\\r?\n/
```

### `macro_text_run_2023`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_fragment_text`](#macro_fragment_text)
- emits: a typed shape (return_scalar)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_text_run_2023 := (macro_text_slash | macro_text_piece_2023) (macro_text_piece_2023 | macro_text_comment_multiline | macro_text_slash)* -> $text
```

### `macro_text_piece_2023`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_text_run_2023`](#macro_text_run_2023)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_text_piece_2023 := text_triple_string
                      | macro_text_string_continued_2023
                      | macro_text_string_2023
                      | macro_text_chunk_2023
                      | macro_text_backslash
                      | macro_text_quote_2023
```

### `macro_text_string_2023`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_string_piece_2023`](#macro_string_piece_2023), [`macro_text_piece_2023`](#macro_text_piece_2023)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_text_string_2023 := !triple_quote_ahead macro_text_string
```

### `macro_text_string`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_text_string_2023`](#macro_text_string_2023)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
[>! /"/]
macro_text_string := /"(?:[^"\\\r\n]|\\(?:[^\r\n]|\z))*"/
```

### `macro_text_chunk_2023`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_text_piece_2023`](#macro_text_piece_2023)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_text_chunk_2023 := /(?:\/\*(?:[^*\r\n]|\*+[^*\/\r\n])*\*+\/|\/\/(?:[^\r\n\\]|\\+[^\r\n\\])*|[^`(),?:\r\n\\\/"])+/
```

### `macro_text_quote_2023`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_string_piece_2023`](#macro_string_piece_2023), [`macro_text_piece_2023`](#macro_text_piece_2023)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
@sample: "."
macro_text_quote_2023 := !triple_quote_ahead /[".]/
```

### `macro_text_comment_continued`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`macro_text_run_line`](#macro_text_run_line)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
@sample: "/* c \\\n// d */"
macro_text_comment_continued := /\/\*(?:[^*\\\r\n]|\\\r?\n|\\|\*+(?:[^*\/\\\r\n]|\\\r?\n|\\))*\*+\//
```

### `macro_text_comment_multiline`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_text_run_2023`](#macro_text_run_2023)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
@sample: "/* c \\\n// d */"
macro_text_comment_multiline := /\/\*([^*]|\*+[^*\/])*\*+\//
```

### `macro_reference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`include_macro_usage`](#include_macro_usage), [`macro_default_leaf`](#macro_default_leaf)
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

### `macro_reference_escaped_text`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_string_fragment_text`](#macro_string_fragment_text), [`macro_triple_string_fragment_text`](#macro_triple_string_fragment_text), [`macro_fragment_text`](#macro_fragment_text)
- emits: a typed shape (return_scalar)

```ebnf
[>! /\S/]
macro_reference_escaped_text := /`\\(?:[^ \t\r\n`\\][^ \t\r\n\\]*|`(?:[^ \t\r\n"\\][^ \t\r\n\\]*)?)/ escaped_name_piece* -> $text
                             | /`\\/ escaped_name_piece+ -> $text
```

### `escaped_name_piece`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_reference_escaped_text`](#macro_reference_escaped_text), [`macro_escaped_name_text`](#macro_escaped_name_text)
- emits: the default envelope (no `->` annotation)

```ebnf
escaped_name_piece := !line_continuation_ahead /\\[^ \t\r\n\\]*/
```

### `macro_token_paste`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_default_leaf`](#macro_default_leaf)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
macro_token_paste := macro_trivia /``/
```

### `macro_stringize`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_default_leaf`](#macro_default_leaf)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
macro_stringize := macro_trivia /`"/
```

### `macro_token_paste_text`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_string_fragment_text`](#macro_string_fragment_text), [`macro_triple_string_fragment_text`](#macro_triple_string_fragment_text), [`macro_fragment_text`](#macro_fragment_text)
- emits: a typed shape (return_scalar)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
macro_token_paste_text := /``/ -> $text
```

### `macro_stringize_text`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_string_quote_2023`](#macro_string_quote_2023), [`macro_string_quote_2017`](#macro_string_quote_2017)
- emits: a typed shape (return_scalar)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
macro_stringize_text := /`"/ -> $text
```

### `macro_escaped_quote_text`

- live under: `sv_2017`, `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_string_fragment_text`](#macro_string_fragment_text), [`macro_triple_string_fragment_text`](#macro_triple_string_fragment_text), [`macro_fragment_text`](#macro_fragment_text)
- emits: a typed shape (return_scalar)

```ebnf
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
macro_escaped_quote_text := /`\\`"/ -> $text
```

### `macro_triple_stringize_text`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_string_quote_2023`](#macro_string_quote_2023), [`macro_string_fragment_text`](#macro_string_fragment_text), [`macro_triple_string_region`](#macro_triple_string_region), [`macro_fragment_text`](#macro_fragment_text)
- emits: a typed shape (return_scalar)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_triple_stringize_text := /`"""/ -> $text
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
- referenced by: [`pp_define`](#pp_define), [`macro_name`](#macro_name), [`refused_define_list_unclosed`](#refused_define_list_unclosed)
- emits: a typed shape (return_array)

```ebnf
macro_simple_name := directive_trivia !directive_name_word /[a-zA-Z_][a-zA-Z0-9_$]*/ -> [$1, $3]
```

### `macro_escaped_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_name`](#macro_name)
- emits: the default envelope (no `->` annotation)

```ebnf
macro_escaped_name := directive_trivia macro_escaped_name_text
```

### `macro_escaped_name_text`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_escaped_name`](#macro_escaped_name)
- emits: a typed shape (return_scalar)

```ebnf
macro_escaped_name_text := /\\[^ \t\r\n\\]+/ escaped_name_piece* -> $text
                        | /\\/ escaped_name_piece+ -> $text
```

### `macro_escaped_formals_name`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`pp_define_escaped_formals`](#pp_define_escaped_formals)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_escaped_formals_name := directive_trivia macro_escaped_formals_name_text
```

### `macro_escaped_formals_name_text`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_escaped_formals_name`](#macro_escaped_formals_name)
- emits: a typed shape (return_scalar)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_escaped_formals_name_text := /\\[^ \t\r\n]+/ -> $text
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
- referenced by: [`non_directive_text`](#non_directive_text), [`directive_comment_tail`](#directive_comment_tail), [`bt_simple_identifier`](#bt_simple_identifier), [`bt_escaped_identifier`](#bt_escaped_identifier), [`newline`](#newline), [`kw_define`](#kw_define), [`kw_undef`](#kw_undef), [`kw_include`](#kw_include), [`kw_ifdef`](#kw_ifdef), [`kw_ifndef`](#kw_ifndef), [`kw_elsif`](#kw_elsif), [`kw_else`](#kw_else), [`kw_endif`](#kw_endif), [`kw_timescale`](#kw_timescale), [`kw_default_nettype`](#kw_default_nettype), [`kw_celldefine`](#kw_celldefine), [`kw_endcelldefine`](#kw_endcelldefine), [`kw_resetall`](#kw_resetall), [`kw_undefineall`](#kw_undefineall), [`kw_unconnected_drive`](#kw_unconnected_drive), [`kw_nounconnected_drive`](#kw_nounconnected_drive), [`kw_pragma`](#kw_pragma), [`kw_line_word`](#kw_line_word), [`kw_begin_keywords`](#kw_begin_keywords), [`kw_end_keywords`](#kw_end_keywords), … and 8 more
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
- referenced by: [`line_space`](#line_space), [`space_or_tab_opt`](#space_or_tab_opt), [`macro_string_trivia`](#macro_string_trivia), [`directive_trivia`](#directive_trivia), [`p_layout_multiline`](#p_layout_multiline), [`formal_ws`](#formal_ws), [`macro_trivia`](#macro_trivia)
- emits: the default envelope (no `->` annotation)

```ebnf
space_or_tab := /[ \t]+/
```

### `line_comment`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_comment_tail`](#directive_comment_tail), [`conditional_tail`](#conditional_tail), [`refused_directive_empty`](#refused_directive_empty), [`refused_begin_keywords_edition`](#refused_begin_keywords_edition)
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
- referenced by: [`pragma_number`](#pragma_number), [`macro_simple_name`](#macro_simple_name), [`macro_escaped_name`](#macro_escaped_name), [`macro_escaped_formals_name`](#macro_escaped_formals_name), [`identifier`](#identifier), [`quoted_string`](#quoted_string), [`angle_path`](#angle_path), [`assign`](#assign), [`comma`](#comma), [`colon`](#colon), [`question`](#question), [`bang`](#bang), [`logical_or`](#logical_or), [`logical_and`](#logical_and), [`lparen`](#lparen), [`rparen`](#rparen), [`p_layout`](#p_layout), [`implication_iff`](#implication_iff), [`implication_if`](#implication_if)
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
- referenced by: [`pp_undef`](#pp_undef), [`pp_timescale`](#pp_timescale), [`pp_default_nettype`](#pp_default_nettype), [`pp_celldefine`](#pp_celldefine), [`pp_endcelldefine`](#pp_endcelldefine), [`pp_resetall`](#pp_resetall), [`pp_undefineall`](#pp_undefineall), [`pp_unconnected_drive`](#pp_unconnected_drive), [`pp_nounconnected_drive`](#pp_nounconnected_drive), [`pp_begin_keywords`](#pp_begin_keywords), [`pp_end_keywords`](#pp_end_keywords), [`pp_if_branch`](#pp_if_branch), [`pp_elsif_branch`](#pp_elsif_branch), [`pp_else_branch`](#pp_else_branch), [`pp_endif`](#pp_endif), [`blank_line_text`](#blank_line_text), [`text_run_end`](#text_run_end), [`refused_define_list_unclosed`](#refused_define_list_unclosed)
- emits: the default envelope (no `->` annotation)

```ebnf
newline := inline_trivia /\r?\n/
```

### `assign`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pragma_expression_next`](#pragma_expression_next), [`pragma_expression`](#pragma_expression)
- emits: the default envelope (no `->` annotation)

```ebnf
assign := directive_trivia /=/
```

### `comma`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pragma_expression_next`](#pragma_expression_next), [`macro_default_group_atom`](#macro_default_group_atom)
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
- referenced by: [`pragma_value`](#pragma_value), [`macro_usage_arguments`](#macro_usage_arguments), [`macro_argument_group`](#macro_argument_group), [`macro_default_paren_group`](#macro_default_paren_group), [`macro_usage_arguments_lines`](#macro_usage_arguments_lines), [`macro_argument_group_lines`](#macro_argument_group_lines), [`ifdef_paren_expression`](#ifdef_paren_expression), [`ifdef_primary`](#ifdef_primary)
- emits: the default envelope (no `->` annotation)

```ebnf
lparen := directive_trivia /\(/
```

### `formals_open`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_define`](#pp_define), [`pp_define_escaped_formals`](#pp_define_escaped_formals), [`refused_define_list_unclosed`](#refused_define_list_unclosed)
- emits: the default envelope (no `->` annotation)

```ebnf
formals_open := /\(/
```

### `rparen`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pragma_value`](#pragma_value), [`macro_usage_arguments`](#macro_usage_arguments), [`macro_argument_group`](#macro_argument_group), [`macro_default_paren_group`](#macro_default_paren_group), [`macro_usage_arguments_lines`](#macro_usage_arguments_lines), [`macro_argument_group_lines`](#macro_argument_group_lines), [`ifdef_paren_expression`](#ifdef_paren_expression), [`ifdef_primary`](#ifdef_primary)
- emits: the default envelope (no `->` annotation)

```ebnf
rparen := directive_trivia /\)/
```

### `kw_define`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_define`](#pp_define), [`group_directive_word`](#group_directive_word), [`pp_define_escaped_formals`](#pp_define_escaped_formals), [`refused_argument_taking_keyword`](#refused_argument_taking_keyword), [`refused_define_list_unclosed`](#refused_define_list_unclosed), [`refused_define`](#refused_define)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_define := inline_trivia /`define\b/
```

### `kw_undef`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_undef`](#pp_undef), [`group_directive_word`](#group_directive_word), [`refused_argument_taking_keyword`](#refused_argument_taking_keyword), [`refused_undef`](#refused_undef)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_undef := inline_trivia /`undef\b/
```

### `kw_include`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_include`](#pp_include), [`group_directive_word`](#group_directive_word), [`mid_line_directive`](#mid_line_directive), [`refused_argument_taking_keyword`](#refused_argument_taking_keyword), [`refused_include_trailing`](#refused_include_trailing), [`refused_include`](#refused_include), [`refused_mid_line_include`](#refused_mid_line_include)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_include := inline_trivia /`include\b/
```

### `kw_ifdef`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_if_keyword`](#pp_if_keyword), [`conditional_keyword`](#conditional_keyword), [`refused_argument_taking_keyword`](#refused_argument_taking_keyword), [`refused_parenthesized_condition`](#refused_parenthesized_condition), [`refused_condition`](#refused_condition)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_ifdef := inline_trivia /`ifdef\b/
```

### `kw_ifndef`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_if_keyword`](#pp_if_keyword), [`conditional_keyword`](#conditional_keyword), [`refused_argument_taking_keyword`](#refused_argument_taking_keyword), [`refused_parenthesized_condition`](#refused_parenthesized_condition), [`refused_condition`](#refused_condition)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_ifndef := inline_trivia /`ifndef\b/
```

### `kw_elsif`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_elsif_branch`](#pp_elsif_branch), [`conditional_keyword`](#conditional_keyword), [`refused_argument_taking_keyword`](#refused_argument_taking_keyword), [`refused_parenthesized_condition`](#refused_parenthesized_condition), [`refused_orphan_conditional`](#refused_orphan_conditional), [`refused_elsif_condition`](#refused_elsif_condition)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_elsif := inline_trivia /`elsif\b/
```

### `kw_else`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_else_branch`](#pp_else_branch), [`conditional_keyword`](#conditional_keyword), [`refused_orphan_conditional`](#refused_orphan_conditional), [`refused_second_else`](#refused_second_else)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_else := inline_trivia /`else\b/
```

### `kw_endif`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_endif`](#pp_endif), [`conditional_keyword`](#conditional_keyword), [`refused_orphan_conditional`](#refused_orphan_conditional), [`refused_conditional_end`](#refused_conditional_end)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_endif := inline_trivia /`endif\b/
```

### `kw_timescale`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_timescale`](#pp_timescale), [`group_directive_word`](#group_directive_word), [`refused_argument_taking_keyword`](#refused_argument_taking_keyword), [`refused_timescale`](#refused_timescale)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_timescale := inline_trivia /`timescale\b/
```

### `kw_default_nettype`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_default_nettype`](#pp_default_nettype), [`group_directive_word`](#group_directive_word), [`refused_argument_taking_keyword`](#refused_argument_taking_keyword), [`refused_default_nettype`](#refused_default_nettype)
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
- referenced by: [`pp_unconnected_drive`](#pp_unconnected_drive), [`group_directive_word`](#group_directive_word), [`refused_argument_taking_keyword`](#refused_argument_taking_keyword), [`refused_unconnected_drive`](#refused_unconnected_drive)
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
- referenced by: [`pp_pragma`](#pp_pragma), [`group_directive_word`](#group_directive_word), [`refused_argument_taking_keyword`](#refused_argument_taking_keyword), [`refused_pragma`](#refused_pragma)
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
- referenced by: [`group_directive_word`](#group_directive_word), [`mid_line_directive`](#mid_line_directive), [`refused_argument_taking_keyword`](#refused_argument_taking_keyword), [`refused_line`](#refused_line), [`refused_mid_line_line`](#refused_mid_line_line)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /\w/]
kw_line_word := inline_trivia /`line\b/
```

### `kw_begin_keywords`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_begin_keywords`](#pp_begin_keywords), [`group_directive_word`](#group_directive_word), [`refused_argument_taking_keyword`](#refused_argument_taking_keyword), [`refused_begin_keywords_unknown`](#refused_begin_keywords_unknown), [`refused_begin_keywords_edition`](#refused_begin_keywords_edition), [`refused_begin_keywords`](#refused_begin_keywords)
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
- referenced by: [`line_end`](#line_end), [`macro_text_name_end`](#macro_text_name_end), [`pp_unterminated_layout`](#pp_unterminated_layout), [`text_run_end`](#text_run_end), [`define_end`](#define_end), [`refused_conditional_eof`](#refused_conditional_eof)
- emits: the default envelope (no `->` annotation)

```ebnf
end_of_input := /\z/
```

### `text_run`

- live under: every profile (no `@profiles` gate)
- referenced by: [`non_directive_text`](#non_directive_text), [`refused_mid_line_include`](#refused_mid_line_include), [`refused_mid_line_line`](#refused_mid_line_line)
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
              | text_quoted
              | text_escaped_identifier
              | text_macro_usage
              | text_chars
              | text_slash
```

### `text_lexeme`

- live under: every profile (no `@profiles` gate)
- referenced by: [`group_lexeme`](#group_lexeme), [`text_run`](#text_run), [`refused_string_open`](#refused_string_open), [`refused_backtick_text`](#refused_backtick_text), [`refused_lone_carriage_return`](#refused_lone_carriage_return)
- emits: the default envelope (no `->` annotation)

```ebnf
text_lexeme := text_block_comment
            | text_triple_string
            | text_line_comment
            | text_quoted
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
- referenced by: [`text_string_2023`](#text_string_2023), [`text_string_older`](#text_string_older)
- emits: the default envelope (no `->` annotation)

```ebnf
[>! /"/]
text_string := /"(?:[^"\\\r\n]|\\(?:\r?\n|[^\r\n]))*"/
```

### `text_quoted`

- live under: every profile (no `@profiles` gate)
- referenced by: [`text_run_head`](#text_run_head), [`text_lexeme`](#text_lexeme)
- emits: the default envelope (no `->` annotation)

```ebnf
text_quoted := text_string_2023
            | text_string_older
```

### `text_string_2023`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`text_quoted`](#text_quoted)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
text_string_2023 := !triple_quote_ahead text_string
```

### `text_string_older`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`text_quoted`](#text_quoted)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
text_string_older := text_string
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
- referenced by: [`macro_argument_slash`](#macro_argument_slash), [`macro_default_opener_char`](#macro_default_opener_char), [`text_slash`](#text_slash), [`macro_text_slash`](#macro_text_slash)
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
p_macro_usage := !p_directive_word p_bt_identifier p_macro_usage_arguments? -> {kind: "macro_usage", name: $2, arguments: $3}
```

### `p_macro_usage_arguments`

- live under: every profile (no `@profiles` gate)
- referenced by: [`p_macro_usage`](#p_macro_usage)
- emits: the default envelope (no `->` annotation)

```ebnf
p_macro_usage_arguments := macro_usage_arguments_lines
                        | macro_usage_arguments_line
```

### `macro_usage_arguments_line`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`p_macro_usage_arguments`](#p_macro_usage_arguments)
- emits: a typed shape (return_scalar)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_usage_arguments_line := macro_usage_arguments -> $text
```

### `macro_usage_arguments_lines`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`p_macro_usage_arguments`](#p_macro_usage_arguments)
- emits: a typed shape (return_scalar)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
macro_usage_arguments_lines := lparen macro_argument_line_atom* rparen -> $text
```

### `macro_argument_line_atom`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`macro_usage_arguments_lines`](#macro_usage_arguments_lines), [`macro_argument_group_lines`](#macro_argument_group_lines)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
macro_argument_line_atom := macro_argument_text
                         | macro_argument_group_lines
                         | macro_argument_square_lines
                         | macro_argument_curly_lines
                         | macro_argument_string_lines
                         | macro_argument_lexeme
                         | macro_argument_line_comment
                         | macro_argument_line_break
                         | macro_argument_stray
```

### `macro_argument_group_lines`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`macro_argument_line_atom`](#macro_argument_line_atom), [`macro_argument_in_square_lines`](#macro_argument_in_square_lines), [`macro_argument_in_curly_lines`](#macro_argument_in_curly_lines)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
macro_argument_group_lines := lparen macro_argument_line_atom* rparen
```

### `macro_argument_square_lines`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`macro_argument_line_atom`](#macro_argument_line_atom), [`macro_argument_in_square_lines`](#macro_argument_in_square_lines), [`macro_argument_in_curly_lines`](#macro_argument_in_curly_lines)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
macro_argument_square_lines := /\[/ macro_argument_in_square_lines* /\]/
```

### `macro_argument_curly_lines`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`macro_argument_line_atom`](#macro_argument_line_atom), [`macro_argument_in_square_lines`](#macro_argument_in_square_lines), [`macro_argument_in_curly_lines`](#macro_argument_in_curly_lines)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
macro_argument_curly_lines := /\{/ macro_argument_in_curly_lines* /\}/
```

### `macro_argument_in_square_lines`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`macro_argument_square_lines`](#macro_argument_square_lines)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
macro_argument_in_square_lines := macro_argument_text
                               | macro_argument_group_lines
                               | macro_argument_square_lines
                               | macro_argument_curly_lines
                               | macro_argument_string_lines
                               | macro_argument_lexeme
                               | macro_argument_line_comment
                               | macro_argument_line_break
                               | macro_argument_square_char
```

### `macro_argument_in_curly_lines`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`macro_argument_curly_lines`](#macro_argument_curly_lines)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
macro_argument_in_curly_lines := macro_argument_text
                              | macro_argument_group_lines
                              | macro_argument_square_lines
                              | macro_argument_curly_lines
                              | macro_argument_string_lines
                              | macro_argument_lexeme
                              | macro_argument_line_comment
                              | macro_argument_line_break
                              | macro_argument_curly_char
```

### `macro_argument_string_lines`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`macro_argument_line_atom`](#macro_argument_line_atom), [`macro_argument_in_square_lines`](#macro_argument_in_square_lines), [`macro_argument_in_curly_lines`](#macro_argument_in_curly_lines)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
macro_argument_string_lines := /"(?:[^"\\\r\n]|\\(?:\r?\n|[^\r\n]))*"/
```

### `macro_argument_line_break`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`macro_argument_line_atom`](#macro_argument_line_atom), [`macro_argument_in_square_lines`](#macro_argument_in_square_lines), [`macro_argument_in_curly_lines`](#macro_argument_in_curly_lines)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
macro_argument_line_break := /\r?\n/
```

### `macro_argument_line_comment`

- live under: `verilog_2005`, `sv_2017` only
- referenced by: [`macro_argument_line_atom`](#macro_argument_line_atom), [`macro_argument_in_square_lines`](#macro_argument_in_square_lines), [`macro_argument_in_curly_lines`](#macro_argument_in_curly_lines)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["verilog_2005", "sv_2017"]
[>! /\S/, / /, /\t/]
macro_argument_line_comment := /\/\/[^\r\n]*/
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
line_macro_usage := line_space !p_directive_word p_bt_identifier macro_usage_arguments? -> {kind: "macro_usage", name: $3, arguments: $4, lead: $1}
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
p_pull_drive := p_kw_pull0 -> {kind: "pull0", token: $1}
             | p_kw_pull1 -> {kind: "pull1", token: $1}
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
- referenced by: [`macro_formal`](#macro_formal), [`macro_formal_next`](#macro_formal_next)
- emits: the default envelope (no `->` annotation)

```ebnf
formal_name := formal_ws /[a-zA-Z_][a-zA-Z0-9_$]*/
```

### `formal_comma`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_formal_next`](#macro_formal_next)
- emits: the default envelope (no `->` annotation)

```ebnf
formal_comma := formal_ws /,/
```

### `formal_rparen`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_define`](#pp_define), [`pp_define_escaped_formals`](#pp_define_escaped_formals)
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
- referenced by: [`macro_default_piece_line`](#macro_default_piece_line), [`macro_text_piece_2023`](#macro_text_piece_2023), [`text_run_head`](#text_run_head), [`text_lexeme`](#text_lexeme)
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
ifdef_paren_expression := lparen ifdef_implication rparen -> {kind: "expression", expression: $2, open: $1, close: $3}
```

### `ifdef_implication`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`ifdef_paren_expression`](#ifdef_paren_expression), [`ifdef_implication`](#ifdef_implication), [`ifdef_primary`](#ifdef_primary)
- emits: a typed shape (return_object, return_scalar)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
ifdef_implication := ifdef_or implication_iff ifdef_implication -> {kind: "binary", operator: "<->", left: $1, right: $3, operator_token: $2}
                  | ifdef_or implication_if ifdef_implication -> {kind: "binary", operator: "->", left: $1, right: $3, operator_token: $2}
                  | ifdef_or -> $1
```

### `ifdef_or`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`ifdef_implication`](#ifdef_implication), [`ifdef_or`](#ifdef_or)
- emits: a typed shape (return_object, return_scalar)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
ifdef_or := ifdef_and logical_or ifdef_or -> {kind: "binary", operator: "||", left: $1, right: $3, operator_token: $2}
         | ifdef_and -> $1
```

### `ifdef_and`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`ifdef_or`](#ifdef_or), [`ifdef_and`](#ifdef_and)
- emits: a typed shape (return_object, return_scalar)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
ifdef_and := ifdef_unary logical_and ifdef_and -> {kind: "binary", operator: "&&", left: $1, right: $3, operator_token: $2}
          | ifdef_unary -> $1
```

### `ifdef_unary`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`ifdef_and`](#ifdef_and), [`ifdef_unary`](#ifdef_unary)
- emits: a typed shape (return_object, return_scalar)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
ifdef_unary := bang ifdef_unary -> {kind: "not", operand: $2, operator_token: $1}
            | ifdef_primary -> $1
```

### `ifdef_primary`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`ifdef_unary`](#ifdef_unary)
- emits: a typed shape (return_object, return_scalar)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
ifdef_primary := lparen ifdef_implication rparen -> {kind: "group", expression: $2, open: $1, close: $3}
              | identifier -> {kind: "identifier", name: $1}
              | p_escaped_identifier -> {kind: "identifier", name: $1}
              | p_macro_usage -> $1
```

### `implication_iff`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`ifdef_implication`](#ifdef_implication)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
implication_iff := directive_trivia /<->/
```

### `implication_if`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`ifdef_implication`](#ifdef_implication)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
implication_if := directive_trivia /->/
```

### `pp_define_escaped_formals`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`pp_define`](#pp_define)
- emits: a typed shape (return_object)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
pp_define_escaped_formals := kw_define macro_escaped_formals_name escaped_name_end formals_open macro_formal_list formal_rparen macro_body? define_end -> {name: $2, formals: $5, body: $7, end: $8, keyword: $1, name_end: $3, formals_open: $4, formals_close: $6}
```

### `escaped_name_end`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`pp_define_escaped_formals`](#pp_define_escaped_formals)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
escaped_name_end := /[ \t]/
```

### `macro_directive_word_text`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_string_fragment_text`](#macro_string_fragment_text), [`macro_triple_string_fragment_text`](#macro_triple_string_fragment_text), [`macro_fragment_text`](#macro_fragment_text)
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
define_end := macro_trivia /\r?\n/ -> $text
           | macro_trivia end_of_input -> $text
```

### `macro_trivia`

- live under: every profile (no `@profiles` gate)
- referenced by: [`macro_string_region`](#macro_string_region), [`macro_triple_string_region`](#macro_triple_string_region), [`macro_body_fragment`](#macro_body_fragment), [`macro_reference_simple`](#macro_reference_simple), [`macro_reference_escaped`](#macro_reference_escaped), [`macro_token_paste`](#macro_token_paste), [`macro_stringize`](#macro_stringize), [`define_end`](#define_end)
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
macro_block_comment_line := /\/\*(?:[^*\r\n]|\*+[^*\/\r\n])*\*+\//
                         | @sample: "/* c \\\n// d */" /\/\*(?:[^*\\\r\n]|\\\r?\n|\\|\*+(?:[^*\/\\\r\n]|\\\r?\n|\\))*\*+\//
```

### `macro_block_comment_2023`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`macro_block_comment`](#macro_block_comment)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
macro_block_comment_2023 := /\/\*([^*]|\*+[^*\/])*\*+\//
```

### `refused_top_level`

- live under: every profile (no `@profiles` gate)
- referenced by: [`systemverilog_preprocessor_file`](#systemverilog_preprocessor_file)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "line_not_derived", clause: "this line derives no preprocessor item (IEEE 1800-2017 / 1800-2023 clause 22; IEEE 1364-2005 clause 19)" }
refused_top_level := refused_directive_empty
                  | refused_parenthesized_condition
                  | refused_orphan_conditional
                  | refused_condition
                  | refused_define_list_unclosed
                  | refused_define
                  | refused_undef
                  | refused_include_trailing
                  | refused_include
                  | refused_timescale
                  | refused_default_nettype
                  | refused_unconnected_drive
                  | refused_pragma
                  | refused_line
                  | refused_begin_keywords_unknown
                  | refused_begin_keywords_edition
                  | refused_begin_keywords
                  | refused_mid_line_include
                  | refused_mid_line_line
                  | refused_lexical
                  | refused_backtick_text
                  | refused_lone_carriage_return
                  | /[^\r\n]+/
```

### `refused_directive_empty`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`refused_top_level`](#refused_top_level)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
@refusal: { code: "directive_no_arguments", clause: "the directive's line carries none of its arguments — IEEE 1800-2023 §22.2: \"Unless specified below as supporting multiple lines, compiler directives shall be all on one line\" (a `define's macro text and a conditional's block of text are the directives so specified); IEEE 1800-2017 and 1364-2005 have no such sentence, and --profile sv_2017 / verilog_2005 read the following line as the directive's" }
refused_directive_empty := refused_argument_taking_keyword inline_trivia line_comment? line_end
```

### `refused_argument_taking_keyword`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_directive_empty`](#refused_directive_empty)
- emits: the default envelope (no `->` annotation)

```ebnf
refused_argument_taking_keyword := kw_ifdef
                                | kw_ifndef
                                | kw_elsif
                                | kw_define
                                | kw_undef
                                | kw_include
                                | kw_line_word
                                | kw_begin_keywords
                                | kw_default_nettype
                                | kw_unconnected_drive
                                | kw_timescale
                                | kw_pragma
```

### `refused_parenthesized_condition`

- live under: `sv_2017`, `verilog_2005` only
- referenced by: [`refused_top_level`](#refused_top_level), [`refused_conditional_reason`](#refused_conditional_reason)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2017", "verilog_2005"]
@refusal: { code: "parenthesized_condition", clause: "a parenthesized condition is IEEE 1800-2023 §22.6 syntax (Syntax 22-5: `ifdef_condition ::= text_macro_identifier | ( ifdef_expression )`); under this profile the condition is a text_macro_identifier (IEEE 1800-2017 §22.6 Syntax 22-5; IEEE 1364-2005 §19.4 Syntax 19-5)" }
refused_parenthesized_condition := (kw_ifdef | kw_ifndef | kw_elsif) inline_trivia /\(/
```

### `refused_orphan_conditional`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_top_level`](#refused_top_level)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "conditional_orphan", clause: "without matching `ifdef/`ifndef — IEEE 1800-2017 / 1800-2023 §22.6 Syntax 22-5; IEEE 1364-2005 §19.4 Syntax 19-5" }
refused_orphan_conditional := kw_elsif
                           | kw_else
                           | kw_endif
```

### `refused_condition`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_top_level`](#refused_top_level)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "condition_malformed", clause: "IEEE 1800-2017 / 1800-2023 §22.6 Syntax 22-5, IEEE 1364-2005 §19.4 Syntax 19-5: the condition does not derive this line" }
refused_condition := (kw_ifdef | kw_ifndef) /[^\r\n]*/
```

### `refused_define_list_unclosed`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`refused_top_level`](#refused_top_level)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
@refusal: { code: "define_list_unclosed", clause: "the formal argument list continues on the next line — IEEE 1800-2023 §22.2: \"Unless specified below as supporting multiple lines, compiler directives shall be all on one line\"; §22.5.1 lets the macro text alone continue, each newline immediately preceded by a backslash; IEEE 1800-2017 has no such sentence, and --profile sv_2017 reads the list to its closing parenthesis, as does --profile sv_2023_tolerant when the list derives (the SystemVerilog family's sixth tolerated spelling, svpp release 1.0.10)" }
refused_define_list_unclosed := kw_define macro_simple_name formals_open /[^)\r\n]*/ newline
```

### `refused_define`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_top_level`](#refused_top_level)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "define_malformed", clause: "the directive's production (IEEE 1800-2017 / 1800-2023 §22.5.1 (`define), IEEE 1364-2005 §19.3.1 (`define)) does not derive this line" }
refused_define := kw_define /[^\r\n]*/
```

### `refused_undef`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_top_level`](#refused_top_level)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "undef_malformed", clause: "IEEE 1800-2017 / 1800-2023 §22.5.2 Syntax 22-4, IEEE 1364-2005 §19.3.2 Syntax 19-4: `undef text_macro_identifier" }
refused_undef := kw_undef /[^\r\n]*/
```

### `refused_include_trailing`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_top_level`](#refused_top_level)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "include_trailing_text", clause: "text after the filename — IEEE 1800-2017 / 1800-2023 §22.4, IEEE 1364-2005 §19.5: \"Only white space or a comment may appear on the same line as the `include compiler directive\"" }
refused_include_trailing := kw_include include_path inline_trivia /[^ \t\r\n\/][^\r\n]*/
```

### `refused_include`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_top_level`](#refused_top_level)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "include_malformed", clause: "IEEE 1800-2017 / 1800-2023 §22.4 Syntax 22-1: `include \"filename\" or `include <filename>; IEEE 1364-2005 §19.5 Syntax 19-6: `include \"filename\" alone; and IEEE 1800-2017 / 1800-2023 §22.4, IEEE 1364-2005 §19.5: \"Only white space or a comment may appear on the same line as the `include compiler directive\"" }
refused_include := kw_include /[^\r\n]*/
```

### `refused_timescale`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_top_level`](#refused_top_level)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "timescale_malformed", clause: "IEEE 1800-2017 / 1800-2023 §22.7 Syntax 22-6, IEEE 1364-2005 §19.8 Syntax 19-8: `timescale time_unit / time_precision — each an integer 1, 10 or 100 followed by s, ms, us, ns, ps or fs" }
refused_timescale := kw_timescale /[^\r\n]*/
```

### `refused_default_nettype`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_top_level`](#refused_top_level)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "default_nettype_malformed", clause: "IEEE 1800-2017 / 1800-2023 §22.8 Syntax 22-7, IEEE 1364-2005 §19.2 Syntax 19-1: default_nettype_value ::= wire | tri | tri0 | tri1 | wand | triand | wor | trior | trireg | uwire | none" }
refused_default_nettype := kw_default_nettype /[^\r\n]*/
```

### `refused_unconnected_drive`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_top_level`](#refused_top_level)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "unconnected_drive_malformed", clause: "IEEE 1800-2017 / 1800-2023 §22.9, IEEE 1364-2005 §19.9: \"The directive `unconnected_drive takes one of two arguments—pull1 or pull0\"" }
refused_unconnected_drive := kw_unconnected_drive /[^\r\n]*/
```

### `refused_pragma`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_top_level`](#refused_top_level)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "pragma_malformed", clause: "IEEE 1800-2017 / 1800-2023 §22.11 Syntax 22-8, IEEE 1364-2005 §19.10 Syntax 19-9: `pragma pragma_name [ pragma_expression { , pragma_expression } ] — pragma_name ::= simple_identifier" }
refused_pragma := kw_pragma /[^\r\n]*/
```

### `refused_line`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_top_level`](#refused_top_level)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "line_malformed", clause: "IEEE 1800-2017 / 1800-2023 §22.12 Syntax 22-9, IEEE 1364-2005 §19.7 Syntax 19-7: `line number \"filename\" level — the number a positive integer, the filename in double quotes, the level 0, 1 or 2, and nothing else on the line" }
refused_line := kw_line_word /[^\r\n]*/
```

### `refused_begin_keywords_unknown`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_top_level`](#refused_top_level)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "begin_keywords_unknown_specifier", clause: "unrecognized version_specifier — IEEE 1800-2017 / 1800-2023 §22.14, IEEE 1364-2005 §19.11: \"It shall be an error if an implementation does not recognize the version_specifier used with the `begin_keywords directive\"" }
refused_begin_keywords_unknown := kw_begin_keywords inline_trivia !refused_known_specifier /"[^"\r\n]*"/ /[^\r\n]*/
```

### `refused_known_specifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_begin_keywords_unknown`](#refused_begin_keywords_unknown)
- emits: the default envelope (no `->` annotation)

```ebnf
refused_known_specifier := /"(?:1364-1995|1364-2001|1364-2001-noconfig|1364-2005|1800-2005|1800-2009|1800-2012|1800-2017|1800-2023)"/
```

### `refused_begin_keywords_edition`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_top_level`](#refused_top_level)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "begin_keywords_edition", clause: "this version_specifier is not one this edition's syntax lists (IEEE 1364-2005 §19.11 Syntax 19-10 ends at 1364-2005; IEEE 1800-2017 §22.14 Syntax 22-10 at 1800-2017; IEEE 1800-2023 §22.14 Syntax 22-10 adds 1800-2023)" }
refused_begin_keywords_edition := kw_begin_keywords inline_trivia /"[^"\r\n]*"/ inline_trivia line_comment? line_end
```

### `refused_begin_keywords`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_top_level`](#refused_top_level)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "begin_keywords_malformed", clause: "IEEE 1800-2017 / 1800-2023 §22.14 Syntax 22-10, IEEE 1364-2005 §19.11 Syntax 19-10: `begin_keywords \"version_specifier\" and nothing else on the line" }
refused_begin_keywords := kw_begin_keywords /[^\r\n]*/
```

### `refused_lexical`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_top_level`](#refused_top_level), [`refused_conditional_reason`](#refused_conditional_reason)
- emits: the default envelope (no `->` annotation)

```ebnf
refused_lexical := refused_block_comment_open
                | refused_triple_string_open
                | refused_string_open
```

### `refused_block_comment_open`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_lexical`](#refused_lexical)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "block_comment_unterminated", clause: "an unterminated block comment reaches the end of the file — IEEE 1800-2017 / 1800-2023 §5.4, IEEE 1364-2005 §3.3: \"A block comment shall start with /* and end with */\"" }
refused_block_comment_open := /[^\r\n\/"]*/ /\/\*(?:[^*]|\*+[^*\/])*\**\z/
```

### `refused_triple_string_open`

- live under: `sv_2023`, `sv_2023_tolerant` only
- referenced by: [`refused_lexical`](#refused_lexical)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
@refusal: { code: "triple_string_unterminated", clause: "an unterminated triple-quoted string literal reaches the end of the file — IEEE 1800-2023 §5.9 Syntax 5-3: triple_quoted_string ::= \"\"\" { triple_quoted_string_item | string_escape_seq } \"\"\"" }
refused_triple_string_open := /[^\r\n\/"]*/ /"""(?:[^"]|"[^"]|""[^"])*"?"?\z/
```

### `refused_string_open`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_lexical`](#refused_lexical)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "string_unterminated", clause: "an unterminated string literal — IEEE 1800-2017 / 1800-2023 §5.9: a string \"shall be contained in a single line unless the newline character is immediately preceded by a \\ (backslash)\"; §22.6: what the compiler ignores \"shall still follow the SystemVerilog lexical conventions\"; IEEE 1364-2005 §3.6: a string is \"contained on a single line\"; §19.4: what the compiler ignores \"shall still follow the Verilog HDL lexical conventions\"" }
refused_string_open := text_lexeme* /"(?:[^"\\\r\n]|\\(?:\r?\n|[^\r\n]))*\\?/ line_end
```

### `refused_mid_line_include`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_top_level`](#refused_top_level)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "include_mid_line", clause: "IEEE 1800-2017 / 1800-2023 §22.4, IEEE 1364-2005 §19.5: \"Only white space or a comment may appear on the same line as the `include compiler directive\"" }
refused_mid_line_include := text_run kw_include
```

### `refused_mid_line_line`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_top_level`](#refused_top_level)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "line_mid_line", clause: "IEEE 1800-2017 / 1800-2023 §22.12, IEEE 1364-2005 §19.7: only white space may appear on the same line as the `line compiler directive" }
refused_mid_line_line := text_run kw_line_word
```

### `refused_backtick_text`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_top_level`](#refused_top_level)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "backtick_outside_macro", clause: "a grave accent introduces a compiler directive or a text macro usage (IEEE 1800-2017 / 1800-2023 §22.2, IEEE 1364-2005 clause 19), and in IEEE 1800 `\" and `` belong to macro text (§22.5.1)" }
refused_backtick_text := text_lexeme* /`/
```

### `refused_lone_carriage_return`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_top_level`](#refused_top_level)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "lone_carriage_return", clause: "a lone carriage return ends no line: this grammar's line end is a newline, optionally after a carriage return" }
refused_lone_carriage_return := text_lexeme* /\r/ !/\n/
```

### `refused_conditional_end`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pp_conditional`](#pp_conditional)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "conditional_end_expected", clause: "a conditional's block of text ends at `elsif, `else or `endif (IEEE 1800-2017 / 1800-2023 §22.6 Syntax 22-5, IEEE 1364-2005 §19.4 Syntax 19-5)" }
refused_conditional_end := !kw_endif refused_conditional_reason
```

### `refused_conditional_reason`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_conditional_end`](#refused_conditional_end)
- emits: the default envelope (no `->` annotation)

```ebnf
refused_conditional_reason := refused_conditional_eof
                           | refused_parenthesized_condition
                           | refused_second_else
                           | refused_elsif_condition
                           | refused_lexical
                           | /[^\r\n]+/
```

### `refused_conditional_eof`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_conditional_reason`](#refused_conditional_reason)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "conditional_unterminated", clause: "unterminated conditional block — IEEE 1800-2017 / 1800-2023 §22.6 Syntax 22-5; IEEE 1364-2005 §19.4 Syntax 19-5" }
refused_conditional_eof := inline_trivia end_of_input
```

### `refused_second_else`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_conditional_reason`](#refused_conditional_reason)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "conditional_second_else", clause: "a conditional has one `else, and it comes last (IEEE 1800-2017 / 1800-2023 §22.6 Syntax 22-5, IEEE 1364-2005 §19.4 Syntax 19-5)" }
refused_second_else := kw_else
```

### `refused_elsif_condition`

- live under: every profile (no `@profiles` gate)
- referenced by: [`refused_conditional_reason`](#refused_conditional_reason)
- emits: the default envelope (no `->` annotation)

```ebnf
@refusal: { code: "elsif_malformed", clause: "this `elsif follows the `else, or its condition does not derive (IEEE 1800-2017 / 1800-2023 §22.6 Syntax 22-5, IEEE 1364-2005 §19.4 Syntax 19-5)" }
refused_elsif_condition := kw_elsif /[^\r\n]*/
```

<!-- END DERIVED -->
