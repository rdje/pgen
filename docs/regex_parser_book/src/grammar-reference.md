# Grammar Reference — Every Rule, Derived from the EBNF

This chapter lists **every rule** of `grammars/regex.ebnf`, the grammar this parser is generated from, so a downstream consumer
can see everything the parser offers: each rule, each profile-gated form and each typed AST shape. [Top-Level Rules](rules-top-level.md) is the curated companion: it groups the shapes a walker dispatches on and explains them. This page is exhaustive and explains nothing it cannot derive.

## How this page is kept true

Everything between the `BEGIN DERIVED` and `END DERIVED` markers below is **generated** by
`scripts/report_grammar_reference.sh regex --write` from the grammar's raw AST, which is what the code generator reads.
It is never edited by hand. The parser book gate checks it in two tiers:

1. **Tier 1** compares the sha256 of the grammar file's bytes with the one the page names. Any edit to the grammar, even a
   comment, makes the page stale, so a grammar change cannot be committed without this page.
2. **Tier 2** runs when the debug `ast_pipeline` binary is present. It re-derives the page and diffs it against what is
   published.

The doctrine and its history are in the leaf `PARSER-BOOK-LOCKSTEP` (`docs/tasks/PARSER-BOOK-LOCKSTEP.md`).

## How to read an entry

- **live under** — the profiles the rule exists in. A rule with no `@profiles` line exists under every profile; a gated
  rule exists only under the profiles it lists.
- **referenced by** — the rules whose definitions name this one. A rule no other rule names is a root.
- **emits** — `a typed shape` when an alternative carries a `->` return annotation (an object, an array or a scalar, see [The Json Carrier](json-carrier.md)); `the default envelope`
  when none does, the recursive shape described in [AST Envelope Structure](ast-envelope.md).
- **the definition** — rendered back from the raw AST: rule-level annotations (`@…`, and `[>! …]`, the characters that
  may not follow the token) above the rule, each top-level alternative on its own line, an alternative's `->`
  annotation at its end. Comments never reach the raw AST, so the rationale the grammar file gives in comments is in
  the grammar file itself, linked in the first table.

<!-- BEGIN DERIVED: scripts/report_grammar_reference.sh regex --markdown -->

## At a glance

| fact | value |
|---|---|
| grammar file | [`grammars/regex.ebnf`](https://github.com/rdje/pgen/blob/main/grammars/regex.ebnf) |
| grammar bytes (sha256) — tier 1 compares this with the file | `fd1fde31f624f18a903c8bd439e25e4659bf6bc609bba49a91e0bb139fc20a27` |
| raw AST (sha256 of what the code generator reads; comments never reach it) | `b3c3a33642eeaba1d1eb521e99202c8a49d3f617bc845afce2448d33b96dfec9` |
| rules | 276 |
| first rule | [`regex`](#regex) |
| rules marked `@entry: true` | [`regex`](#regex) |
| `@default_profile` | `pcre2` |
| profiles a rule is gated to (`@profiles`) | `relaxed` |
| profile-gated rules | 7 |
| rules with a return annotation (`->`) | 163 |
| `->` annotations written in the grammar | 223: 151 `return_object`, 8 `return_array`, 64 `return_scalar` (one per `->`; the generator's per-branch inventory lists one entry per alternative an annotation types, so it can count more) |
| AST `type` / `kind` values the annotations emit | 68 |

## Profiles

A rule with no `@profiles` line is live under every profile. A gated rule is live only under the profiles it lists; under any other profile the parser behaves as if the rule did not exist.

| profile | gated rules that list it |
|---|---:|
| `relaxed` | 7 |

| gated rule | live only under |
|---|---|
| [`class_simple_escape_relaxed`](#class_simple_escape_relaxed) | `relaxed` |
| [`class_range_literal_escape_letter_relaxed`](#class_range_literal_escape_letter_relaxed) | `relaxed` |
| [`simple_escape_letter_relaxed`](#simple_escape_letter_relaxed) | `relaxed` |
| [`unicode_escape`](#unicode_escape) | `relaxed` |
| [`directive_relaxed_named`](#directive_relaxed_named) | `relaxed` |
| [`directive_payload_suffix`](#directive_payload_suffix) | `relaxed` |
| [`directive_name_relaxed`](#directive_name_relaxed) | `relaxed` |

## AST shapes: every `type` / `kind` value and the rules that emit it

| value | field | emitted by |
|---|---|---|
| `alpha_lookaround` | `kind` | [`alpha_lookaround`](#alpha_lookaround), [`alpha_condition_assertion`](#alpha_condition_assertion) |
| `anchor` | `type` | [`anchor`](#anchor), [`keep_out`](#keep_out), [`posix_word_boundary_alias`](#posix_word_boundary_alias) |
| `atom` | `type` | [`start_option_verb`](#start_option_verb), [`empty_quoted_literal`](#empty_quoted_literal), [`quoted_literal`](#quoted_literal), [`unterminated_quoted_literal`](#unterminated_quoted_literal), [`char_class`](#char_class), [`capture_open`](#capture_open), [`capturing_group`](#capturing_group), [`noncapturing_group`](#noncapturing_group), [`named_group`](#named_group), [`python_named_group`](#python_named_group), [`atomic_group`](#atomic_group), [`comment_group`](#comment_group), [`lookahead_pos_open`](#lookahead_pos_open), [`lookahead_pos`](#lookahead_pos), [`lookahead_neg_open`](#lookahead_neg_open), [`lookahead_neg`](#lookahead_neg), [`lookbehind_pos_open`](#lookbehind_pos_open), [`lookbehind_pos`](#lookbehind_pos), [`lookbehind_neg_open`](#lookbehind_neg_open), [`lookbehind_neg`](#lookbehind_neg), [`non_atomic_lookahead_pos_open`](#non_atomic_lookahead_pos_open), [`non_atomic_lookahead_pos`](#non_atomic_lookahead_pos), [`non_atomic_lookbehind_pos_open`](#non_atomic_lookbehind_pos_open), [`non_atomic_lookbehind_pos`](#non_atomic_lookbehind_pos), [`alpha_lookaround`](#alpha_lookaround), [`scan_substring_group`](#scan_substring_group), [`script_run_group`](#script_run_group), [`subroutine_call`](#subroutine_call), [`inline_modifiers`](#inline_modifiers), [`scoped_inline_modifiers`](#scoped_inline_modifiers), [`branch_reset_group`](#branch_reset_group), [`callout`](#callout), [`conditional`](#conditional), [`directive_verb`](#directive_verb), [`directive_verb_nonquant`](#directive_verb_nonquant), [`extended_class`](#extended_class), [`code_block_plain`](#code_block_plain), [`code_block_lang`](#code_block_lang) |
| `atomic_group` | `kind` | [`atomic_group`](#atomic_group) |
| `backreference` | `type` | [`backreference`](#backreference), [`named_backreference`](#named_backreference), [`numeric_backreference`](#numeric_backreference), [`numeric_backreference_single`](#numeric_backreference_single), [`python_named_backreference`](#python_named_backreference) |
| `branch_reset_group` | `kind` | [`branch_reset_group`](#branch_reset_group) |
| `callout` | `kind` | [`callout`](#callout), [`condition_callout`](#condition_callout) |
| `callout_assertion` | `kind` | [`condition_callout_assertion`](#condition_callout_assertion) |
| `capture_open` | `kind` | [`capture_open`](#capture_open) |
| `capturing_group` | `kind` | [`capturing_group`](#capturing_group) |
| `char_class` | `kind` | [`char_class`](#char_class) |
| `class_quoted_literal` | `type` | [`quoted_class_literal_nonempty`](#quoted_class_literal_nonempty), [`quoted_class_literal`](#quoted_class_literal), [`empty_quoted_class_literal`](#empty_quoted_class_literal) |
| `class_quoted_range_atom` | `type` | [`quoted_class_range_atom`](#quoted_class_range_atom) |
| `class_range` | `type` | [`class_range`](#class_range) |
| `code_block` | `kind` | [`code_block_plain`](#code_block_plain), [`code_block_lang`](#code_block_lang) |
| `comment` | `kind` | [`comment_group`](#comment_group) |
| `conditional` | `kind` | [`conditional`](#conditional) |
| `control` | `kind` | [`control_escape`](#control_escape) |
| `define` | `kind` | [`define_condition`](#define_condition) |
| `directive_verb` | `kind` | [`start_option_verb`](#start_option_verb), [`directive_verb`](#directive_verb), [`directive_verb_nonquant`](#directive_verb_nonquant) |
| `end_of_input` | `kind` | [`anchor`](#anchor) |
| `end_of_input_or_before_last_newline` | `kind` | [`anchor`](#anchor) |
| `end_of_line` | `kind` | [`anchor`](#anchor) |
| `escape` | `type` | [`stray_end_quote_escape`](#stray_end_quote_escape), [`class_simple_escape_strict`](#class_simple_escape_strict), [`class_simple_escape_relaxed`](#class_simple_escape_relaxed), [`single_byte_escape`](#single_byte_escape), [`simple_escape`](#simple_escape), [`hex_escape`](#hex_escape), [`unicode_escape`](#unicode_escape), [`octal_escape`](#octal_escape), [`control_escape`](#control_escape), [`property_escape`](#property_escape), [`extended_class_backspace_escape`](#extended_class_backspace_escape) |
| `extended_class` | `kind` | [`extended_class`](#extended_class) |
| `hex` | `kind` | [`hex_escape`](#hex_escape) |
| `inline_modifiers` | `kind` | [`inline_modifiers`](#inline_modifiers) |
| `keep_out` | `kind` | [`keep_out`](#keep_out) |
| `lookahead` | `kind` | [`lookahead_pos`](#lookahead_pos), [`lookahead_neg`](#lookahead_neg), [`condition_assertion`](#condition_assertion) |
| `lookaround_open` | `kind` | [`lookahead_pos_open`](#lookahead_pos_open), [`lookahead_neg_open`](#lookahead_neg_open), [`lookbehind_pos_open`](#lookbehind_pos_open), [`lookbehind_neg_open`](#lookbehind_neg_open), [`non_atomic_lookahead_pos_open`](#non_atomic_lookahead_pos_open), [`non_atomic_lookbehind_pos_open`](#non_atomic_lookbehind_pos_open) |
| `lookbehind` | `kind` | [`lookbehind_pos`](#lookbehind_pos), [`lookbehind_neg`](#lookbehind_neg), [`condition_assertion`](#condition_assertion) |
| `mark_shorthand` | `kind` | [`directive_mark_shorthand`](#directive_mark_shorthand) |
| `match_start` | `kind` | [`anchor`](#anchor) |
| `named` | `kind` | [`named_backreference`](#named_backreference), [`named_subroutine_target`](#named_subroutine_target), [`directive_accept_named`](#directive_accept_named), [`directive_mark_named`](#directive_mark_named), [`directive_verb_named`](#directive_verb_named), [`directive_limit_named`](#directive_limit_named), [`directive_option_named`](#directive_option_named), [`directive_relaxed_named`](#directive_relaxed_named) |
| `named_braced` | `kind` | [`named_backreference`](#named_backreference) |
| `named_group` | `kind` | [`named_group`](#named_group) |
| `non_atomic_lookahead` | `kind` | [`non_atomic_lookahead_pos`](#non_atomic_lookahead_pos) |
| `non_atomic_lookbehind` | `kind` | [`non_atomic_lookbehind_pos`](#non_atomic_lookbehind_pos) |
| `non_word_boundary` | `kind` | [`anchor`](#anchor) |
| `noncapturing_group` | `kind` | [`noncapturing_group`](#noncapturing_group) |
| `numeric` | `kind` | [`numeric_backreference`](#numeric_backreference), [`numeric_backreference_single`](#numeric_backreference_single), [`subroutine_target`](#subroutine_target) |
| `numeric_backreference` | `kind` | [`backreference`](#backreference) |
| `octal` | `kind` | [`octal_escape`](#octal_escape) |
| `piece` | `type` | [`piece`](#piece), [`start_option_piece`](#start_option_piece), [`piece_quoted_run_quantified`](#piece_quoted_run_quantified), [`quoted_run_inner_piece`](#quoted_run_inner_piece) |
| `posix_class` | `type` | [`posix_class`](#posix_class) |
| `posix_word_end` | `kind` | [`posix_word_boundary_alias`](#posix_word_boundary_alias) |
| `posix_word_start` | `kind` | [`posix_word_boundary_alias`](#posix_word_boundary_alias) |
| `property` | `kind` | [`property_escape`](#property_escape) |
| `python_named` | `kind` | [`named_subroutine_target`](#named_subroutine_target), [`python_named_backreference`](#python_named_backreference) |
| `python_named_group` | `kind` | [`python_named_group`](#python_named_group) |
| `quantifier` | `type` | [`quantifier`](#quantifier) |
| `quoted_literal` | `kind` | [`empty_quoted_literal`](#empty_quoted_literal), [`quoted_literal`](#quoted_literal), [`unterminated_quoted_literal`](#unterminated_quoted_literal) |
| `recursion` | `kind` | [`subroutine_target`](#subroutine_target), [`recursion_condition`](#recursion_condition) |
| `recursion_named` | `kind` | [`recursion_condition`](#recursion_condition) |
| `regex` | `type` | [`regex`](#regex) |
| `scan_substring_group` | `kind` | [`scan_substring_group`](#scan_substring_group) |
| `scoped_inline_modifiers` | `kind` | [`scoped_inline_modifiers`](#scoped_inline_modifiers) |
| `script_run_group` | `kind` | [`script_run_group`](#script_run_group) |
| `shorthand` | `kind` | [`stray_end_quote_escape`](#stray_end_quote_escape), [`class_simple_escape_strict`](#class_simple_escape_strict), [`class_simple_escape_relaxed`](#class_simple_escape_relaxed), [`simple_escape`](#simple_escape), [`extended_class_backspace_escape`](#extended_class_backspace_escape) |
| `single_byte` | `kind` | [`single_byte_escape`](#single_byte_escape) |
| `start_of_input` | `kind` | [`anchor`](#anchor) |
| `start_of_line` | `kind` | [`anchor`](#anchor) |
| `subroutine_call` | `kind` | [`subroutine_call`](#subroutine_call) |
| `subroutine_named` | `kind` | [`named_backreference`](#named_backreference) |
| `subroutine_numeric` | `kind` | [`backreference`](#backreference) |
| `unicode` | `kind` | [`unicode_escape`](#unicode_escape) |
| `version` | `kind` | [`version_condition`](#version_condition) |
| `word_boundary` | `kind` | [`anchor`](#anchor) |

## Every rule, in grammar order

Each definition below is rendered from the raw AST, so it shows what the code generator reads: rule-level annotations above the rule (`@…`, `[>! …]`), each top-level alternative on its own line, and the `->` return annotation that types an alternative's output. A rule without `->` emits the default envelope. A rule the grammar writes as several statements shows each statement, in order.

### `regex`

- live under: every profile (no `@profiles` gate)
- referenced by: no rule (a root of the grammar)
- emits: a typed shape (return_object)

```ebnf
@whitespace_sensitive: true
@default_profile: pcre2
@profile_alias: { "regex_default": pcre2, "regex": pcre2 }
@entry: true
regex := entry_alternation -> {type: "regex", pattern: $1}
```

### `entry_alternation`

- live under: every profile (no `@profiles` gate)
- referenced by: [`regex`](#regex)
- emits: the default envelope (no `->` annotation)

```ebnf
entry_alternation := entry_alternative ("|" alternative)*
```

### `entry_alternative`

- live under: every profile (no `@profiles` gate)
- referenced by: [`entry_alternation`](#entry_alternation)
- emits: the default envelope (no `->` annotation)

```ebnf
entry_alternative := entry_concatenation?
```

### `entry_concatenation`

- live under: every profile (no `@profiles` gate)
- referenced by: [`entry_alternative`](#entry_alternative)
- emits: a typed shape (return_array)

```ebnf
entry_concatenation := start_option_piece+ piece* -> [$1*, $2**]
                    | piece+ -> [$1**]
```

### `pattern`

- live under: every profile (no `@profiles` gate)
- referenced by: [`capturing_group`](#capturing_group), [`noncapturing_group`](#noncapturing_group), [`named_group`](#named_group), [`python_named_group`](#python_named_group), [`atomic_group`](#atomic_group), [`lookahead_pos`](#lookahead_pos), [`lookahead_neg`](#lookahead_neg), [`lookbehind_pos`](#lookbehind_pos), [`lookbehind_neg`](#lookbehind_neg), [`non_atomic_lookahead_pos`](#non_atomic_lookahead_pos), [`non_atomic_lookbehind_pos`](#non_atomic_lookbehind_pos), [`alpha_lookaround`](#alpha_lookaround), [`scan_substring_group`](#scan_substring_group), [`script_run_group`](#script_run_group), [`scoped_inline_modifiers`](#scoped_inline_modifiers), [`branch_reset_group`](#branch_reset_group), [`condition_assertion`](#condition_assertion), [`alpha_condition_assertion`](#alpha_condition_assertion)
- emits: a typed shape (return_scalar)

```ebnf
pattern := alternation -> $1
```

### `alternation`

- live under: every profile (no `@profiles` gate)
- referenced by: [`pattern`](#pattern)
- emits: the default envelope (no `->` annotation)

```ebnf
alternation := alternative ("|" alternative)*
```

### `alternative`

- live under: every profile (no `@profiles` gate)
- referenced by: [`entry_alternation`](#entry_alternation), [`alternation`](#alternation)
- emits: the default envelope (no `->` annotation)

```ebnf
alternative := concatenation?
```

### `concatenation`

- live under: every profile (no `@profiles` gate)
- referenced by: [`alternative`](#alternative)
- emits: a typed shape (return_array)

```ebnf
concatenation := piece+ -> [$1**]
```

### `piece`

- live under: every profile (no `@profiles` gate)
- referenced by: [`entry_concatenation`](#entry_concatenation), [`concatenation`](#concatenation), [`conditional_branch`](#conditional_branch)
- emits: a typed shape (return_object, return_scalar)

```ebnf
piece := piece_quoted_run_quantified -> $1
      | anchor !quantifier -> {type: "piece", atom: $1, quantifier: []}
      | zero_width !quantifier -> {type: "piece", atom: $1, quantifier: []}
      | unterminated_quoted_literal -> {type: "piece", atom: $1, quantifier: []}
      | directive_verb_nonquant !quantifier -> {type: "piece", atom: $1, quantifier: []}
      | atom piece_tail? -> {type: "piece", atom: $1, quantifier: $2}
```

### `piece_tail`

- live under: every profile (no `@profiles` gate)
- referenced by: [`piece`](#piece)
- emits: a typed shape (return_scalar)

```ebnf
piece_tail := quantifier -> $1
           | zero_width+ quantifier -> $2
```

### `start_option_piece`

- live under: every profile (no `@profiles` gate)
- referenced by: [`entry_concatenation`](#entry_concatenation)
- emits: a typed shape (return_object)

```ebnf
start_option_piece := start_option_verb !quantifier -> {type: "piece", atom: $1, quantifier: []}
```

### `start_option_verb`

- live under: every profile (no `@profiles` gate)
- referenced by: [`start_option_piece`](#start_option_piece)
- emits: a typed shape (return_object)

```ebnf
start_option_verb := "(*" start_option_body ")" -> {type: "atom", kind: "directive_verb", body: $2}
```

### `start_option_body`

- live under: every profile (no `@profiles` gate)
- referenced by: [`start_option_verb`](#start_option_verb)
- emits: the default envelope (no `->` annotation)

```ebnf
start_option_body := directive_limit_named
                  | directive_option_named
```

### `piece_quoted_run_quantified`

- live under: every profile (no `@profiles` gate)
- referenced by: [`piece`](#piece)
- emits: a typed shape (return_array)

```ebnf
piece_quoted_run_quantified := "\\Q" quoted_run_inner_piece* quoted_literal_char "\\E" quantifier -> [$2**, {type: "piece", atom: $3, quantifier: $5}]
```

### `quoted_run_inner_piece`

- live under: every profile (no `@profiles` gate)
- referenced by: [`piece_quoted_run_quantified`](#piece_quoted_run_quantified)
- emits: a typed shape (return_object)

```ebnf
quoted_run_inner_piece := quoted_literal_char !"\\E" -> {type: "piece", atom: $1, quantifier: []}
```

### `zero_width`

- live under: every profile (no `@profiles` gate)
- referenced by: [`piece`](#piece), [`piece_tail`](#piece_tail)
- emits: the default envelope (no `->` annotation)

```ebnf
zero_width := stray_end_quote_escape
           | empty_quoted_literal
```

### `stray_end_quote_escape`

- live under: every profile (no `@profiles` gate)
- referenced by: [`zero_width`](#zero_width)
- emits: a typed shape (return_object)

```ebnf
stray_end_quote_escape := "\\E" -> {type: "escape", kind: "shorthand", char: "E"}
```

### `empty_quoted_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`zero_width`](#zero_width)
- emits: a typed shape (return_object)

```ebnf
empty_quoted_literal := "\\Q" "\\E" -> {type: "atom", kind: "quoted_literal", body: []}
```

### `quantifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`piece`](#piece), [`piece_tail`](#piece_tail), [`start_option_piece`](#start_option_piece), [`piece_quoted_run_quantified`](#piece_quoted_run_quantified)
- emits: a typed shape (return_object)

```ebnf
quantifier := quant_base quant_suffix? -> {type: "quantifier", min: $1.min, max: $1.max, greediness: $2}
```

### `quant_base`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quantifier`](#quantifier)
- emits: a typed shape (return_object, return_scalar)

```ebnf
quant_base := "*" -> {min: 0, max: null}
           | "+" -> {min: 1, max: null}
           | "?" -> {min: 0, max: 1}
           | counted_quantifier -> $1
```

### `counted_quantifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quant_base`](#quant_base)
- emits: a typed shape (return_scalar)

```ebnf
counted_quantifier := "{" brace_ws? counted_quantifier_body brace_ws? "}" -> $3
```

### `counted_quantifier_body`

- live under: every profile (no `@profiles` gate)
- referenced by: [`counted_quantifier`](#counted_quantifier)
- emits: a typed shape (return_object, return_scalar)

```ebnf
counted_quantifier_body := counted_quantifier_range -> $1
                        | quant_bound_number brace_ws? "," brace_ws? -> {min: $1, max: null}
                        | quant_bound_number brace_ws? -> {min: $1, max: $1}
                        | "," brace_ws? quant_bound_number -> {min: 0,  max: $3}
```

### `counted_quantifier_range`

- live under: every profile (no `@profiles` gate)
- referenced by: [`counted_quantifier_body`](#counted_quantifier_body)
- emits: a typed shape (return_object)

```ebnf
@predicate: { name: value_compare, args: [$min, le, $max], phase: post, view: shaped }
counted_quantifier_range := quant_bound_number brace_ws? "," brace_ws? quant_bound_number brace_ws? -> {min: $1, max: $5}
```

### `quant_bound_number`

- live under: every profile (no `@profiles` gate)
- referenced by: [`counted_quantifier_body`](#counted_quantifier_body), [`counted_quantifier_range`](#counted_quantifier_range)
- emits: the default envelope (no `->` annotation)

```ebnf
@transform: str::parse::<usize>().unwrap_or(0)
quant_bound_number := quant_bound_number_body
```

### `quant_bound_number_body`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quant_bound_number`](#quant_bound_number)
- emits: the default envelope (no `->` annotation)

```ebnf
quant_bound_number_body := "0"+ quant_bound_core?
                        | quant_bound_core
```

### `quant_bound_core`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quant_bound_number_body`](#quant_bound_number_body)
- emits: the default envelope (no `->` annotation)

```ebnf
quant_bound_core := "6553" ("0" | "1" | "2" | "3" | "4" | "5")
                 | "655" ("0" | "1" | "2") digit
                 | "65" ("0" | "1" | "2" | "3" | "4") digit digit
                 | "6" ("0" | "1" | "2" | "3" | "4") digit digit digit
                 | ("1" | "2" | "3" | "4" | "5") digit digit digit digit
                 | nonzero_digit digit digit digit
                 | nonzero_digit digit digit
                 | nonzero_digit digit
                 | nonzero_digit
```

### `quant_suffix`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quantifier`](#quantifier)
- emits: a typed shape (return_scalar)

```ebnf
quant_suffix := "?" -> "lazy"
             | "+" -> "possessive"
```

### `atom`

- live under: every profile (no `@profiles` gate)
- referenced by: [`piece`](#piece)
- emits: the default envelope (no `->` annotation)

```ebnf
atom := literal
     | whitespace_literal
     | dot
     | backreference
     | quoted_literal
     | escape
     | posix_word_boundary_alias
     | char_class
     | subroutine_call
     | inline_modifiers
     | scoped_inline_modifiers
     | branch_reset_group
     | callout
     | conditional
     | lookaround
     | atomic_group
     | scan_substring_group
     | script_run_group
     | directive_verb
     | extended_class
     | code_block
     | comment_group
     | python_named_backreference
     | group
```

### `literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: the default envelope (no `->` annotation)

```ebnf
literal := literal_char
        | literal_open_brace
```

### `literal_open_brace`

- live under: every profile (no `@profiles` gate)
- referenced by: [`literal`](#literal)
- emits: a typed shape (return_scalar)

```ebnf
literal_open_brace := !("{" brace_ws? (digit+ brace_ws? ("," brace_ws? (digit+ brace_ws?)?)? | "," brace_ws? digit+ brace_ws?) "}") "{" -> $2
```

### `whitespace_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: the default envelope (no `->` annotation)

```ebnf
whitespace_literal := whitespace
```

### `quoted_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: a typed shape (return_object)

```ebnf
quoted_literal := "\\Q" quoted_literal_char+ "\\E" -> {type: "atom", kind: "quoted_literal", body: $2}
```

### `unterminated_quoted_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`piece`](#piece)
- emits: a typed shape (return_object)

```ebnf
unterminated_quoted_literal := "\\Q" quoted_literal_char* -> {type: "atom", kind: "quoted_literal", body: $2}
```

### `quoted_literal_char`

- live under: every profile (no `@profiles` gate)
- referenced by: [`piece_quoted_run_quantified`](#piece_quoted_run_quantified), [`quoted_run_inner_piece`](#quoted_run_inner_piece), [`quoted_literal`](#quoted_literal), [`unterminated_quoted_literal`](#unterminated_quoted_literal)
- emits: the default envelope (no `->` annotation)

```ebnf
quoted_literal_char := quoted_literal_escaped_char
                    | letter
                    | digit
                    | whitespace
                    | class_safe_special
                    | "]"
                    | unicode_char
```

### `quoted_literal_escaped_char`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quoted_literal_char`](#quoted_literal_char)
- emits: the default envelope (no `->` annotation)

```ebnf
quoted_literal_escaped_char := "\\" quoted_literal_escape_tail
```

### `quoted_literal_escape_tail`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quoted_literal_escaped_char`](#quoted_literal_escaped_char), [`quoted_class_literal_escaped_char`](#quoted_class_literal_escaped_char)
- emits: the default envelope (no `->` annotation)

```ebnf
quoted_literal_escape_tail := letter_no_upper_e
                           | digit
                           | whitespace
                           | class_safe_special
                           | "]"
                           | unicode_char
```

### `literal_char`

- live under: every profile (no `@profiles` gate)
- referenced by: [`literal`](#literal)
- emits: the default envelope (no `->` annotation)

```ebnf
literal_char := letter
             | digit
             | "!"
             | "\""
             | "#"
             | "%"
             | "&"
             | "'"
             | ","
             | "-"
             | "/"
             | ":"
             | ";"
             | "<"
             | "="
             | ">"
             | "@"
             | "]"
             | "}"
             | "_"
             | "`"
             | "~"
             | unicode_char
```

### `dot`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: the default envelope (no `->` annotation)

```ebnf
dot := "."
```

### `anchor`

- live under: every profile (no `@profiles` gate)
- referenced by: [`piece`](#piece)
- emits: a typed shape (return_object)

```ebnf
anchor := "^" -> {type: "anchor", kind: "start_of_line"}
       | "$" -> {type: "anchor", kind: "end_of_line"}
       | "\\A" -> {type: "anchor", kind: "start_of_input"}
       | "\\Z" -> {type: "anchor", kind: "end_of_input_or_before_last_newline"}
       | "\\z" -> {type: "anchor", kind: "end_of_input"}
       | "\\b" -> {type: "anchor", kind: "word_boundary"}
       | "\\B" -> {type: "anchor", kind: "non_word_boundary"}
       | "\\G" -> {type: "anchor", kind: "match_start"}
       | keep_out
```

### `keep_out`

- live under: every profile (no `@profiles` gate)
- referenced by: [`anchor`](#anchor)
- emits: a typed shape (return_object)

```ebnf
@predicate: { name: not_in_scope_kind, args: [lookaround], phase: pre }
keep_out := "\\K" -> {type: "anchor", kind: "keep_out"}
```

### `backreference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: a typed shape (return_object, return_scalar)

```ebnf
backreference := numeric_backreference -> $1
              | numeric_backreference_single -> $1
              | named_backreference -> $1
              | "\\g" "<" signed_digits ">" -> {type: "backreference", kind: "subroutine_numeric",     ref:   $3}
              | "\\g" "'" signed_digits "'" -> {type: "backreference", kind: "subroutine_numeric",     ref:   $3}
              | "\\g" "{" brace_ws? signed_digits brace_ws? "}" -> {type: "backreference", kind: "numeric_backreference",  ref:   $4}
              | "\\g" signed_digits -> {type: "backreference", kind: "numeric_backreference",  ref:   $2}
```

### `named_backreference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`backreference`](#backreference)
- emits: a typed shape (return_object)

```ebnf
@predicate: { name: has_fact, args: [regex_defined_capture_name, $ref], phase: final, view: shaped }
named_backreference := "\\k" "<" reference_name ">" -> {type: "backreference", kind: "named",              ref: $3}
                    | "\\k" "'" reference_name "'" -> {type: "backreference", kind: "named",              ref: $3}
                    | "\\k" "{" brace_ws? reference_name brace_ws? "}" -> {type: "backreference", kind: "named_braced",       ref: $4}
                    | "\\g" "<" reference_name ">" -> {type: "backreference", kind: "subroutine_named",   ref: $3}
                    | "\\g" "'" reference_name "'" -> {type: "backreference", kind: "subroutine_named",   ref: $3}
                    | "\\g" "{" brace_ws? reference_name brace_ws? "}" -> {type: "backreference", kind: "named_braced",       ref: $4}
```

### `reference_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`named_backreference`](#named_backreference), [`named_subroutine_target`](#named_subroutine_target), [`python_named_backreference`](#python_named_backreference)
- emits: a typed shape (return_scalar)

```ebnf
@gen_predicate: { name: has_fact, args: [regex_capture_name, $text], phase: post }
reference_name := name -> $1
```

### `numeric_backreference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`backreference`](#backreference)
- emits: a typed shape (return_object)

```ebnf
@predicate: { name: fact_count_at_least, args: [regex_capture_group, $index], phase: post }
numeric_backreference := "\\" backreference_digits -> {type: "backreference", kind: "numeric", index: $2}
```

### `numeric_backreference_single`

- live under: every profile (no `@profiles` gate)
- referenced by: [`backreference`](#backreference)
- emits: a typed shape (return_object)

```ebnf
numeric_backreference_single := "\\" backreference_digits_single !"0" !"1" !"2" !"3" !"4" !"5" !"6" !"7" !"8" !"9" -> {type: "backreference", kind: "numeric", index: $2}
```

### `backreference_digits`

- live under: every profile (no `@profiles` gate)
- referenced by: [`numeric_backreference`](#numeric_backreference)
- emits: the default envelope (no `->` annotation)

```ebnf
@transform: str::parse::<usize>().unwrap_or(0)
backreference_digits := nonzero_digit digit+
```

### `backreference_digits_single`

- live under: every profile (no `@profiles` gate)
- referenced by: [`numeric_backreference_single`](#numeric_backreference_single)
- emits: the default envelope (no `->` annotation)

```ebnf
@transform: str::parse::<usize>().unwrap_or(0)
backreference_digits_single := nonzero_digit
```

### `name_ref`

- live under: every profile (no `@profiles` gate)
- referenced by: [`condition`](#condition)
- emits: a typed shape (return_scalar)

```ebnf
name_ref := "<" name ">" -> $2
         | "'" name "'" -> $2
```

### `signed_digits`

- live under: every profile (no `@profiles` gate)
- referenced by: [`backreference`](#backreference), [`scs_capture_number`](#scs_capture_number), [`subroutine_target`](#subroutine_target), [`condition`](#condition)
- emits: a typed shape (return_object)

```ebnf
signed_digits := sign? digits -> {sign: $1, value: $2}
```

### `sign`

- live under: every profile (no `@profiles` gate)
- referenced by: [`signed_digits`](#signed_digits)
- emits: the default envelope (no `->` annotation)

```ebnf
sign := "+"
     | "-"
```

### `name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`reference_name`](#reference_name), [`name_ref`](#name_ref), [`capture_name`](#capture_name), [`scs_capture_name`](#scs_capture_name), [`condition`](#condition), [`recursion_condition`](#recursion_condition)
- emits: a typed shape (return_scalar)

```ebnf
name := (letter | "_" | unicode_char) (letter | digit | "_" | unicode_char){0,127} -> $text
```

### `brace_ws`

- live under: every profile (no `@profiles` gate)
- referenced by: [`counted_quantifier`](#counted_quantifier), [`counted_quantifier_body`](#counted_quantifier_body), [`counted_quantifier_range`](#counted_quantifier_range), [`literal_open_brace`](#literal_open_brace), [`backreference`](#backreference), [`named_backreference`](#named_backreference), [`hex_escape`](#hex_escape), [`octal_escape`](#octal_escape)
- emits: the default envelope (no `->` annotation)

```ebnf
brace_ws := (" " | "\t")+
```

### `posix_word_boundary_alias`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: a typed shape (return_object)

```ebnf
posix_word_boundary_alias := "[[:<:]]" -> {type: "anchor", kind: "posix_word_start"}
                          | "[[:>:]]" -> {type: "anchor", kind: "posix_word_end"}
```

### `char_class`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: a typed shape (return_object)

```ebnf
@generate: generate_char_class_matcher(has_negation($2), collect_class_items($2))
@optimize: count(flatten($2)) > 8 ? "lookup_table" : "linear_checks"
@validate: all(extract_ranges($2), r => valid_range(r.start, r.end))
char_class := "[" class_negated_open? class_zero_width* class_initial_close class_body "]" -> {type: "atom", kind: "char_class", negated: $2, initial_close: $4, body: $5}
           | "[" class_negated_open class_body_nonempty "]" -> {type: "atom", kind: "char_class", negated: $2, initial_close: [], body: $3}
           | "[" !class_bracket_token_tail class_body_nonempty_nocaret "]" -> {type: "atom", kind: "char_class", negated: [], initial_close: [], body: $3}
```

### `class_initial_close`

- live under: every profile (no `@profiles` gate)
- referenced by: [`char_class`](#char_class)
- emits: a typed shape (return_scalar)

```ebnf
class_initial_close := "]" -> true
```

### `class_negated_open`

- live under: every profile (no `@profiles` gate)
- referenced by: [`char_class`](#char_class)
- emits: a typed shape (return_scalar)

```ebnf
class_negated_open := class_zero_width* negation class_zero_width* -> $2
```

### `negation`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_negated_open`](#class_negated_open)
- emits: a typed shape (return_scalar)

```ebnf
@generate: "^" if $1 else ""
@semantic_value: $1 != null
negation := "^" -> true
```

### `class_body`

- live under: every profile (no `@profiles` gate)
- referenced by: [`char_class`](#char_class)
- emits: the default envelope (no `->` annotation)

```ebnf
@generate: build_class_items_list($1)
@semantic_value: flatten($1)
@validate: all($1, item => is_valid_class_item(item))
class_body := class_item*
```

### `class_body_nonempty`

- live under: every profile (no `@profiles` gate)
- referenced by: [`char_class`](#char_class)
- emits: a typed shape (return_array)

```ebnf
@generate: build_class_items_list($1)
@semantic_value: flatten($1)
@validate: all($1, item => is_valid_class_item(item))
class_body_nonempty := class_zero_width* class_item_visible class_item* -> [$1*, $2, $3*]
```

### `class_body_nonempty_nocaret`

- live under: every profile (no `@profiles` gate)
- referenced by: [`char_class`](#char_class)
- emits: a typed shape (return_array)

```ebnf
@generate: build_class_items_list($1)
@semantic_value: flatten($1)
@validate: all($1, item => is_valid_class_item(item))
class_body_nonempty_nocaret := class_zero_width* class_item_visible_nocaret class_item* -> [$1*, $2, $3*]
```

### `class_item_visible`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_body_nonempty`](#class_body_nonempty)
- emits: a typed shape (return_scalar)

```ebnf
class_item_visible := !invalid_class_range class_item_visible_core -> $2
```

### `class_item_visible_core`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_item_visible`](#class_item_visible)
- emits: the default envelope (no `->` annotation)

```ebnf
class_item_visible_core := posix_class
                        | class_range
                        | quoted_class_literal_nonempty
                        | class_member_literal
                        | class_escape
```

### `class_item_visible_nocaret`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_body_nonempty_nocaret`](#class_body_nonempty_nocaret)
- emits: a typed shape (return_scalar)

```ebnf
class_item_visible_nocaret := !invalid_class_range class_item_visible_nocaret_core -> $2
```

### `class_item_visible_nocaret_core`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_item_visible_nocaret`](#class_item_visible_nocaret)
- emits: the default envelope (no `->` annotation)

```ebnf
class_item_visible_nocaret_core := posix_class
                                | class_range
                                | quoted_class_literal_nonempty
                                | class_member_literal_nocaret
                                | class_escape
```

### `class_literal_nocaret`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_member_literal_nocaret`](#class_member_literal_nocaret)
- emits: the default envelope (no `->` annotation)

```ebnf
class_literal_nocaret := letter
                      | digit
                      | whitespace
                      | class_safe_special_nocaret
                      | unicode_char
```

### `class_safe_special_nocaret`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_literal_nocaret`](#class_literal_nocaret)
- emits: the default envelope (no `->` annotation)

```ebnf
class_safe_special_nocaret := "["
                           | "!"
                           | "@"
                           | "#"
                           | "$"
                           | "%"
                           | "&"
                           | "*"
                           | "("
                           | ")"
                           | "-"
                           | "+"
                           | "="
                           | "{"
                           | "}"
                           | "|"
                           | ":"
                           | ";"
                           | "\""
                           | "'"
                           | "<"
                           | ">"
                           | ","
                           | "."
                           | "?"
                           | "/"
                           | "`"
                           | "~"
                           | "_"
```

### `quoted_class_literal_nonempty`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_item_visible_core`](#class_item_visible_core), [`class_item_visible_nocaret_core`](#class_item_visible_nocaret_core)
- emits: a typed shape (return_object)

```ebnf
quoted_class_literal_nonempty := "\\Q" quoted_class_literal_char+ "\\E" -> {type: "class_quoted_literal", body: $2}
```

### `class_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_body`](#class_body), [`class_body_nonempty`](#class_body_nonempty), [`class_body_nonempty_nocaret`](#class_body_nonempty_nocaret)
- emits: a typed shape (return_scalar)

```ebnf
class_item := !invalid_class_range class_item_core -> $2
```

### `class_item_core`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_item`](#class_item)
- emits: the default envelope (no `->` annotation)

```ebnf
@dispatch: {
    "range": generate_range_check($1.start, $1.end),
    "literal": generate_literal_check($1.char),
    "escape": generate_escape_check($1.pattern),
    "posix": generate_posix_check($1.name)
}
class_item_core := posix_class
                | stray_class_end_quote
                | class_range
                | quoted_class_literal
                | class_member_literal
                | class_escape
```

### `quoted_class_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_item_core`](#class_item_core)
- emits: a typed shape (return_object)

```ebnf
quoted_class_literal := "\\Q" quoted_class_literal_char* "\\E" -> {type: "class_quoted_literal", body: $2}
```

### `quoted_class_literal_char`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quoted_class_literal_nonempty`](#quoted_class_literal_nonempty), [`quoted_class_literal`](#quoted_class_literal), [`quoted_class_range_atom`](#quoted_class_range_atom)
- emits: the default envelope (no `->` annotation)

```ebnf
quoted_class_literal_char := quoted_class_literal_escaped_char
                          | letter
                          | digit
                          | whitespace
                          | class_safe_special
                          | "]"
                          | unicode_char
```

### `quoted_class_literal_escaped_char`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quoted_class_literal_char`](#quoted_class_literal_char)
- emits: the default envelope (no `->` annotation)

```ebnf
quoted_class_literal_escaped_char := "\\" quoted_literal_escape_tail
```

### `stray_class_end_quote`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_item_core`](#class_item_core), [`class_zero_width`](#class_zero_width)
- emits: the default envelope (no `->` annotation)

```ebnf
stray_class_end_quote := "\\E"
```

### `class_range`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_item_visible_core`](#class_item_visible_core), [`class_item_visible_nocaret_core`](#class_item_visible_nocaret_core), [`class_item_core`](#class_item_core)
- emits: a typed shape (return_object)

```ebnf
@generate: "ch >= '" + escape_char($1) + "' && ch <= '" + escape_char($5) + "'"
@semantic_value: {type: "range", start: $1, end: $5}
@validate: ord($1) <= ord($5)
class_range := class_atom class_zero_width* "-" class_zero_width* class_atom -> {type: "class_range", start: $1, end: $5}
```

### `class_zero_width`

- live under: every profile (no `@profiles` gate)
- referenced by: [`char_class`](#char_class), [`class_negated_open`](#class_negated_open), [`class_body_nonempty`](#class_body_nonempty), [`class_body_nonempty_nocaret`](#class_body_nonempty_nocaret), [`class_range`](#class_range), [`invalid_class_range`](#invalid_class_range), [`descending_class_range`](#descending_class_range)
- emits: the default envelope (no `->` annotation)

```ebnf
class_zero_width := stray_class_end_quote
                 | empty_quoted_class_literal
```

### `empty_quoted_class_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_zero_width`](#class_zero_width)
- emits: a typed shape (return_object)

```ebnf
empty_quoted_class_literal := "\\Q" "\\E" -> {type: "class_quoted_literal", body: []}
```

### `invalid_class_range`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_item_visible`](#class_item_visible), [`class_item_visible_nocaret`](#class_item_visible_nocaret), [`class_item`](#class_item)
- emits: the default envelope (no `->` annotation)

```ebnf
invalid_class_range := class_range_nonliteral_atom class_zero_width* "-" class_zero_width* (class_range_nonliteral_atom | class_atom)
                    | class_atom class_zero_width* "-" class_zero_width* class_range_nonliteral_atom
                    | descending_class_range
                    | posix_class class_zero_width* "-" class_zero_width* class_atom
                    | class_atom class_zero_width* "-" class_zero_width* posix_class
                    | class_atom class_zero_width* "-" class_zero_width* class_bracket_token
```

### `class_range_nonliteral_atom`

- live under: every profile (no `@profiles` gate)
- referenced by: [`invalid_class_range`](#invalid_class_range)
- emits: the default envelope (no `->` annotation)

```ebnf
class_range_nonliteral_atom := "\\" class_range_nonliteral_shorthand
                            | "\\" property_escape
```

### `class_range_nonliteral_shorthand`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_range_nonliteral_atom`](#class_range_nonliteral_atom)
- emits: the default envelope (no `->` annotation)

```ebnf
class_range_nonliteral_shorthand := "d"
                                 | "D"
                                 | "h"
                                 | "H"
                                 | "s"
                                 | "S"
                                 | "v"
                                 | "V"
                                 | "w"
                                 | "W"
```

### `class_bracket_token`

- live under: every profile (no `@profiles` gate)
- referenced by: [`invalid_class_range`](#invalid_class_range), [`class_member_literal`](#class_member_literal), [`class_member_literal_nocaret`](#class_member_literal_nocaret)
- emits: the default envelope (no `->` annotation)

```ebnf
class_bracket_token := "[" class_bracket_token_tail
```

### `class_bracket_token_tail`

- live under: every profile (no `@profiles` gate)
- referenced by: [`char_class`](#char_class), [`class_bracket_token`](#class_bracket_token)
- emits: the default envelope (no `->` annotation)

```ebnf
class_bracket_token_tail := "." ("\\" "]" | !".]" !"]" builtin_any_char)* ".]"
                         | "=" ("\\" "]" | !"=]" !"]" builtin_any_char)* "=]"
```

### `descending_class_range`

- live under: every profile (no `@profiles` gate)
- referenced by: [`invalid_class_range`](#invalid_class_range)
- emits: the default envelope (no `->` annotation)

```ebnf
@predicate: { name: value_compare_codepoint, args: [$1, gt, $5], phase: post }
descending_class_range := class_range_endpoint class_zero_width* "-" class_zero_width* class_range_endpoint
```

### `class_range_endpoint`

- live under: every profile (no `@profiles` gate)
- referenced by: [`descending_class_range`](#descending_class_range)
- emits: a typed shape (return_scalar)

```ebnf
class_range_endpoint := class_range_decodable_atom -> $text
```

### `class_range_decodable_atom`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_range_endpoint`](#class_range_endpoint)
- emits: the default envelope (no `->` annotation)

```ebnf
class_range_decodable_atom := class_range_decodable_escape
                           | letter
                           | digit
                           | class_safe_special
                           | unicode_char
```

### `class_range_decodable_escape`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_range_decodable_atom`](#class_range_decodable_atom)
- emits: the default envelope (no `->` annotation)

```ebnf
class_range_decodable_escape := "\\" hex_escape
                             | "\\" octal_escape
                             | "\\" control_escape
                             | "\\" class_range_simple_escape
```

### `class_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_member_literal`](#class_member_literal), [`class_atom`](#class_atom)
- emits: the default envelope (no `->` annotation)

```ebnf
@generate: "ch == '" + escape_char($1) + "'"
@semantic_value: {type: "literal", char: $1}
@optimize: group_literals_for_switch($1)
class_literal := letter
              | digit
              | whitespace
              | class_safe_special
              | unicode_char
```

### `class_member_literal`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_item_visible_core`](#class_item_visible_core), [`class_item_core`](#class_item_core)
- emits: a typed shape (return_scalar)

```ebnf
class_member_literal := !("[:" "^"? (!":]" builtin_any_char)* ":]") !class_bracket_token class_literal -> $3
```

### `class_member_literal_nocaret`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_item_visible_nocaret_core`](#class_item_visible_nocaret_core)
- emits: a typed shape (return_scalar)

```ebnf
class_member_literal_nocaret := !("[:" "^"? (!":]" builtin_any_char)* ":]") !class_bracket_token class_literal_nocaret -> $3
```

### `class_safe_special`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quoted_literal_char`](#quoted_literal_char), [`quoted_literal_escape_tail`](#quoted_literal_escape_tail), [`quoted_class_literal_char`](#quoted_class_literal_char), [`class_range_decodable_atom`](#class_range_decodable_atom), [`class_literal`](#class_literal)
- emits: the default envelope (no `->` annotation)

```ebnf
class_safe_special := "["
                   | "!"
                   | "@"
                   | "#"
                   | "$"
                   | "%"
                   | "^"
                   | "&"
                   | "*"
                   | "("
                   | ")"
                   | "-"
                   | "+"
                   | "="
                   | "{"
                   | "}"
                   | "|"
                   | ":"
                   | ";"
                   | "\""
                   | "'"
                   | "<"
                   | ">"
                   | ","
                   | "."
                   | "?"
                   | "/"
                   | "`"
                   | "~"
                   | "_"
```

### `class_escape`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_item_visible_core`](#class_item_visible_core), [`class_item_visible_nocaret_core`](#class_item_visible_nocaret_core), [`class_item_core`](#class_item_core)
- emits: a typed shape (return_scalar)

```ebnf
@generate: resolve_escape_pattern($1)
@semantic_value: {type: "escape", pattern: $1}
@dispatch_table: {
    "\\d": "ch.is_ascii_digit()",
    "\\w": "ch.is_alphanumeric() || ch == '_'",
    "\\s": "ch.is_whitespace()",
    "\\n": "ch == '\\n'",
    "\\t": "ch == '\\t'",
    "\\r": "ch == '\\r'"
}
class_escape := "\\" class_escape_unit -> $2
```

### `class_escape_unit`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_escape`](#class_escape)
- emits: the default envelope (no `->` annotation)

```ebnf
class_escape_unit := hex_escape
                  | unicode_escape
                  | octal_escape
                  | control_escape
                  | property_escape
                  | class_simple_escape
```

### `class_simple_escape`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_escape_unit`](#class_escape_unit)
- emits: the default envelope (no `->` annotation)

```ebnf
class_simple_escape := class_simple_escape_strict
                    | class_simple_escape_relaxed
```

### `class_simple_escape_strict`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_simple_escape`](#class_simple_escape)
- emits: a typed shape (return_object)

```ebnf
class_simple_escape_strict := !"o{" !"x{" !"p" !"P" !"i" !"F" !"l" !"L" !"u" !"U" !"Q" !"E" !"A" !"B" !"C" !"G" !"K" !"R" !"X" !"Z" !"z" !("N" !"{") any_char -> {type: "escape", kind: "shorthand", char: $23}
```

### `class_simple_escape_relaxed`

- live under: `relaxed` only
- referenced by: [`class_simple_escape`](#class_simple_escape)
- emits: a typed shape (return_object)

```ebnf
@profiles: ["relaxed"]
class_simple_escape_relaxed := !"o{" !"x{" !"p" !"P" !"Q" !"E" !"A" !"B" !"C" !"G" !"K" !"R" !"X" !"Z" !"z" !("N" !"{") any_char -> {type: "escape", kind: "shorthand", char: $17}
```

### `posix_class`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_item_visible_core`](#class_item_visible_core), [`class_item_visible_nocaret_core`](#class_item_visible_nocaret_core), [`class_item_core`](#class_item_core), [`invalid_class_range`](#invalid_class_range)
- emits: a typed shape (return_object)

```ebnf
@generate: generate_posix_class_check($3)
@semantic_value: {type: "posix", name: $3, negated: $2 != null}
posix_class := "[:" posix_negation? posix_name ":]" -> {type: "posix_class", name: $3, negated: $2}
```

### `posix_negation`

- live under: every profile (no `@profiles` gate)
- referenced by: [`posix_class`](#posix_class)
- emits: a typed shape (return_scalar)

```ebnf
posix_negation := "^" -> true
```

### `class_atom`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_range`](#class_range), [`invalid_class_range`](#invalid_class_range)
- emits: the default envelope (no `->` annotation)

```ebnf
@generate: extract_char_value($1)
@semantic_value: {type: "atom", value: $1}
class_atom := quoted_class_range_atom
           | class_range_escape
           | class_literal
```

### `quoted_class_range_atom`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_atom`](#class_atom)
- emits: a typed shape (return_object)

```ebnf
quoted_class_range_atom := "\\Q" quoted_class_literal_char "\\E" -> {type: "class_quoted_range_atom", char: $2}
```

### `class_range_escape`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_atom`](#class_atom)
- emits: a typed shape (return_scalar)

```ebnf
class_range_escape := "\\" class_range_escape_unit -> $2
```

### `class_range_escape_unit`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_range_escape`](#class_range_escape)
- emits: the default envelope (no `->` annotation)

```ebnf
class_range_escape_unit := hex_escape
                        | unicode_escape
                        | octal_escape
                        | control_escape
                        | class_range_simple_escape
```

### `class_range_simple_escape`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_range_decodable_escape`](#class_range_decodable_escape), [`class_range_escape_unit`](#class_range_escape_unit)
- emits: the default envelope (no `->` annotation)

```ebnf
class_range_simple_escape := class_range_any_char_no_orphan_quote_end
```

### `class_range_any_char_no_orphan_quote_end`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_range_simple_escape`](#class_range_simple_escape)
- emits: the default envelope (no `->` annotation)

```ebnf
class_range_any_char_no_orphan_quote_end := class_range_literal_escape_letter
                                         | digit
                                         | whitespace
                                         | special_char
                                         | unicode_char
```

### `class_range_literal_escape_letter`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_range_any_char_no_orphan_quote_end`](#class_range_any_char_no_orphan_quote_end)
- emits: the default envelope (no `->` annotation)

```ebnf
class_range_literal_escape_letter := class_range_literal_escape_letter_strict
                                  | class_range_literal_escape_letter_relaxed
```

### `class_range_literal_escape_letter_strict`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_range_literal_escape_letter`](#class_range_literal_escape_letter)
- emits: the default envelope (no `->` annotation)

```ebnf
class_range_literal_escape_letter_strict := "I"
                                         | "J"
                                         | "M"
                                         | "O"
                                         | "T"
                                         | "Y"
                                         | "a"
                                         | "b"
                                         | "e"
                                         | "f"
                                         | "g"
                                         | "j"
                                         | "k"
                                         | "m"
                                         | "n"
                                         | "o"
                                         | "q"
                                         | "r"
                                         | "t"
                                         | "x"
                                         | "y"
```

### `class_range_literal_escape_letter_relaxed`

- live under: `relaxed` only
- referenced by: [`class_range_literal_escape_letter`](#class_range_literal_escape_letter)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["relaxed"]
class_range_literal_escape_letter_relaxed := "F"
                                          | "L"
                                          | "U"
                                          | "i"
                                          | "l"
                                          | "u"
```

### `letter_no_upper_e`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quoted_literal_escape_tail`](#quoted_literal_escape_tail)
- emits: the default envelope (no `->` annotation)

```ebnf
letter_no_upper_e := "A"
                  | "B"
                  | "C"
                  | "D"
                  | "F"
                  | "G"
                  | "H"
                  | "I"
                  | "J"
                  | "K"
                  | "L"
                  | "M"
                  | "N"
                  | "O"
                  | "P"
                  | "Q"
                  | "R"
                  | "S"
                  | "T"
                  | "U"
                  | "V"
                  | "W"
                  | "X"
                  | "Y"
                  | "Z"
                  | "a"
                  | "b"
                  | "c"
                  | "d"
                  | "e"
                  | "f"
                  | "g"
                  | "h"
                  | "i"
                  | "j"
                  | "k"
                  | "l"
                  | "m"
                  | "n"
                  | "o"
                  | "p"
                  | "q"
                  | "r"
                  | "s"
                  | "t"
                  | "u"
                  | "v"
                  | "w"
                  | "x"
                  | "y"
                  | "z"
```

### `posix_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`posix_class`](#posix_class)
- emits: the default envelope (no `->` annotation)

```ebnf
@generate: resolve_posix_class_name($1)
@semantic_value: $1
@dispatch_table: {
    "alnum": "ch.is_alphanumeric()",
    "alpha": "ch.is_alphabetic()",
    "digit": "ch.is_ascii_digit()",
    "lower": "ch.is_lowercase()",
    "upper": "ch.is_uppercase()",
    "space": "ch.is_whitespace()",
    "word": "ch.is_alphanumeric() || ch == '_'",
    "xdigit": "ch.is_ascii_hexdigit()"
}
posix_name := "alnum"
           | "alpha"
           | "ascii"
           | "blank"
           | "cntrl"
           | "digit"
           | "graph"
           | "lower"
           | "print"
           | "punct"
           | "space"
           | "upper"
           | "word"
           | "xdigit"
```

### `escape`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom), [`extended_class_element`](#extended_class_element)
- emits: a typed shape (return_scalar)

```ebnf
@type: "context_sensitive_escape_sequence"
@description: "Escape sequence that interprets differently based on context"
@effect: "produces_literal_character"
@precedence: {level: 10, context: "any"}
@codegen: "escape_literal_handling"
escape := "\\" escape_unit -> $2
```

### `escape_unit`

- live under: every profile (no `@profiles` gate)
- referenced by: [`escape`](#escape)
- emits: the default envelope (no `->` annotation)

```ebnf
@type: "escape_variant_choice"
@description: "Specific type of escape sequence"
@constraint: "must produce valid character value"
escape_unit := single_byte_escape
            | hex_escape
            | unicode_escape
            | octal_escape
            | control_escape
            | property_escape
            | simple_escape
```

### `single_byte_escape`

- live under: every profile (no `@profiles` gate)
- referenced by: [`escape_unit`](#escape_unit)
- emits: a typed shape (return_object)

```ebnf
@type: "single_byte_escape"
@description: "PCRE2 \\C escape that matches one code unit"
@effect: "matches_single_code_unit"
@constraint: "may be disabled by compile options or UTF/lookbehind validation"
single_byte_escape := "C" -> {type: "escape", kind: "single_byte"}
```

### `simple_escape`

- live under: every profile (no `@profiles` gate)
- referenced by: [`escape_unit`](#escape_unit)
- emits: a typed shape (return_object)

```ebnf
@type: "literal_escape"
@description: "Simple character escape like \n, \t, \\, etc."
@effect: "maps_to_literal_character"
@constraint: "interpretation depends on escaped character"
simple_escape := !"o{" !"x{" !"p" !"P" !"k" simple_escape_tail -> {type: "escape", kind: "shorthand", char: $6}
```

### `simple_escape_tail`

- live under: every profile (no `@profiles` gate)
- referenced by: [`simple_escape`](#simple_escape)
- emits: the default envelope (no `->` annotation)

```ebnf
simple_escape_tail := simple_escape_letter
                   | whitespace
                   | special_char
                   | unicode_char
```

### `simple_escape_letter`

- live under: every profile (no `@profiles` gate)
- referenced by: [`simple_escape_tail`](#simple_escape_tail)
- emits: the default envelope (no `->` annotation)

```ebnf
simple_escape_letter := simple_escape_letter_strict
                     | simple_escape_letter_relaxed
```

### `simple_escape_letter_strict`

- live under: every profile (no `@profiles` gate)
- referenced by: [`simple_escape_letter`](#simple_escape_letter)
- emits: the default envelope (no `->` annotation)

```ebnf
simple_escape_letter_strict := "C"
                            | "D"
                            | "H"
                            | "I"
                            | "J"
                            | "M"
                            | "N"
                            | "O"
                            | "R"
                            | "S"
                            | "T"
                            | "V"
                            | "W"
                            | "X"
                            | "Y"
                            | "a"
                            | "c"
                            | "d"
                            | "e"
                            | "f"
                            | "g"
                            | "h"
                            | "j"
                            | "m"
                            | "n"
                            | "o"
                            | "q"
                            | "r"
                            | "s"
                            | "t"
                            | "v"
                            | "w"
                            | "x"
                            | "y"
```

### `simple_escape_letter_relaxed`

- live under: `relaxed` only
- referenced by: [`simple_escape_letter`](#simple_escape_letter)
- emits: the default envelope (no `->` annotation)

```ebnf
@profiles: ["relaxed"]
simple_escape_letter_relaxed := "F"
                             | "L"
                             | "U"
                             | "i"
                             | "l"
                             | "u"
```

### `hex_escape`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_range_decodable_escape`](#class_range_decodable_escape), [`class_escape_unit`](#class_escape_unit), [`class_range_escape_unit`](#class_range_escape_unit), [`escape_unit`](#escape_unit)
- emits: a typed shape (return_object)

```ebnf
@type: "hexadecimal_escape"
@description: "Hex escape sequences \xFF or \x{FFFF}"
@constraint: "must be valid hexadecimal digits"
@precedence: {level: 9}
hex_escape := "x" hex_escape_short_payload -> {type: "escape", kind: "hex", digits: $2}
           | "x{" brace_ws? hex_digits brace_ws? "}" -> {type: "escape", kind: "hex", digits: $3}
```

### `hex_escape_short_payload`

- live under: every profile (no `@profiles` gate)
- referenced by: [`hex_escape`](#hex_escape)
- emits: a typed shape (return_scalar)

```ebnf
hex_escape_short_payload := hex_digit hex_digit? -> $text
```

### `unicode_escape`

- live under: `relaxed` only
- referenced by: [`class_escape_unit`](#class_escape_unit), [`class_range_escape_unit`](#class_range_escape_unit), [`escape_unit`](#escape_unit)
- emits: a typed shape (return_object)

```ebnf
@type: "unicode_escape"
@description: "Unicode escape sequence \u{FFFF}"
@constraint: "must be valid Unicode code point"
@precedence: {level: 9}
@profiles: ["relaxed"]
unicode_escape := "u{" hex_digits "}" -> {type: "escape", kind: "unicode", digits: $2}
```

### `octal_escape`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_range_decodable_escape`](#class_range_decodable_escape), [`class_escape_unit`](#class_escape_unit), [`class_range_escape_unit`](#class_range_escape_unit), [`escape_unit`](#escape_unit)
- emits: a typed shape (return_object)

```ebnf
@type: "octal_escape"
@description: "Octal escape sequence \777 or \o{777}"
@constraint: "must be valid octal digits 0-7"
@precedence: {level: 9}
octal_escape := "o{" brace_ws? octal_digits brace_ws? "}" -> {type: "escape", kind: "octal", digits: $3}
             | octal_escape_short_payload -> {type: "escape", kind: "octal", digits: $1}
```

### `octal_escape_short_payload`

- live under: every profile (no `@profiles` gate)
- referenced by: [`octal_escape`](#octal_escape)
- emits: a typed shape (return_scalar)

```ebnf
octal_escape_short_payload := octal_digit octal_digit? octal_digit? -> $text
```

### `control_escape`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_range_decodable_escape`](#class_range_decodable_escape), [`class_escape_unit`](#class_escape_unit), [`class_range_escape_unit`](#class_range_escape_unit), [`escape_unit`](#escape_unit)
- emits: a typed shape (return_object)

```ebnf
@type: "control_escape"
@description: "Control character escape \cA"
@constraint: "produces control character"
control_escape := "c" any_char -> {type: "escape", kind: "control", char: $2}
```

### `property_escape`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_range_nonliteral_atom`](#class_range_nonliteral_atom), [`class_escape_unit`](#class_escape_unit), [`escape_unit`](#escape_unit)
- emits: a typed shape (return_object)

```ebnf
@type: "property_escape"
@description: "Unicode property escape \p{Property} or \P{Property}"
@constraint: "property name must be valid Unicode property"
property_escape := "p{" prop_name "}" -> {type: "escape", kind: "property", name: $2, negated: false}
                | "P{" prop_name "}" -> {type: "escape", kind: "property", name: $2, negated: true}
                | "p" short_prop_letter -> {type: "escape", kind: "property", name: $2, negated: false}
                | "P" short_prop_letter -> {type: "escape", kind: "property", name: $2, negated: true}
```

### `short_prop_letter`

- live under: every profile (no `@profiles` gate)
- referenced by: [`property_escape`](#property_escape)
- emits: a typed shape (return_scalar)

```ebnf
short_prop_letter := ("C" | "L" | "M" | "N" | "P" | "S" | "Z" | "c" | "l" | "m" | "n" | "p" | "s" | "z") -> $text
```

### `prop_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`property_escape`](#property_escape)
- emits: a typed shape (return_scalar)

```ebnf
@type: "property_name"
@description: "Unicode property name"
prop_name := (letter | digit | whitespace | "_" | ":" | "-" | "=" | "&" | "^")+ -> $text
```

### `group`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: the default envelope (no `->` annotation)

```ebnf
group := capturing_group
      | noncapturing_group
      | named_group
      | python_named_group
```

### `capture_open`

- live under: every profile (no `@profiles` gate)
- referenced by: [`capturing_group`](#capturing_group)
- emits: a typed shape (return_object)

```ebnf
@emit_fact: { kind: regex_capture_group, name: capture }
capture_open := "(" !"?" !"*" -> {type: "atom", kind: "capture_open"}
```

### `capturing_group`

- live under: every profile (no `@profiles` gate)
- referenced by: [`group`](#group)
- emits: a typed shape (return_object)

```ebnf
capturing_group := capture_open pattern? ")" -> {type: "atom", kind: "capturing_group", body: $2}
```

### `noncapturing_group`

- live under: every profile (no `@profiles` gate)
- referenced by: [`group`](#group)
- emits: a typed shape (return_object)

```ebnf
noncapturing_group := "(?:" pattern? ")" -> {type: "atom", kind: "noncapturing_group", body: $2}
```

### `capture_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`named_group_open_angle`](#named_group_open_angle), [`named_group_open_quote`](#named_group_open_quote), [`python_named_group_open`](#python_named_group_open)
- emits: a typed shape (return_scalar)

```ebnf
@gen_emit_fact: { kind: regex_capture_name, name: $name }
capture_name := name -> $1
```

### `named_group_open_angle`

- live under: every profile (no `@profiles` gate)
- referenced by: [`named_group`](#named_group)
- emits: a typed shape (return_scalar)

```ebnf
@emit_fact: { kind: regex_capture_group, name: capture }
named_group_open_angle := "(?<" capture_name ">" -> $2
```

### `named_group_open_quote`

- live under: every profile (no `@profiles` gate)
- referenced by: [`named_group`](#named_group)
- emits: a typed shape (return_scalar)

```ebnf
@emit_fact: { kind: regex_capture_group, name: capture }
named_group_open_quote := "(?'" capture_name "'" -> $2
```

### `named_group`

- live under: every profile (no `@profiles` gate)
- referenced by: [`group`](#group)
- emits: a typed shape (return_object)

```ebnf
@emit_fact: { kind: regex_defined_capture_name, name: $name }
named_group := named_group_open_angle pattern? ")" -> {type: "atom", kind: "named_group", name: $1, body: $2}
            | named_group_open_quote pattern? ")" -> {type: "atom", kind: "named_group", name: $1, body: $2}
```

### `python_named_group_open`

- live under: every profile (no `@profiles` gate)
- referenced by: [`python_named_group`](#python_named_group)
- emits: a typed shape (return_scalar)

```ebnf
@emit_fact: { kind: regex_capture_group, name: capture }
python_named_group_open := "(?P<" capture_name ">" -> $2
```

### `python_named_group`

- live under: every profile (no `@profiles` gate)
- referenced by: [`group`](#group)
- emits: a typed shape (return_object)

```ebnf
@emit_fact: { kind: regex_defined_capture_name, name: $name }
python_named_group := python_named_group_open pattern? ")" -> {type: "atom", kind: "python_named_group", name: $1, body: $2}
```

### `atomic_group`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: a typed shape (return_object)

```ebnf
atomic_group := "(?>" pattern? ")" -> {type: "atom", kind: "atomic_group", body: $2}
             | "(*atomic:" pattern? ")" -> {type: "atom", kind: "atomic_group", body: $2}
```

### `comment_group`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: a typed shape (return_object)

```ebnf
comment_group := "(?#" comment_text ")" -> {type: "atom", kind: "comment", text: $2}
```

### `comment_text`

- live under: every profile (no `@profiles` gate)
- referenced by: [`comment_group`](#comment_group)
- emits: a typed shape (return_scalar)

```ebnf
comment_text := (!")" builtin_any_char)* -> $text
```

### `lookaround`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: the default envelope (no `->` annotation)

```ebnf
lookaround := lookahead_pos
           | lookahead_neg
           | lookbehind_pos
           | lookbehind_neg
           | non_atomic_lookahead_pos
           | non_atomic_lookbehind_pos
           | alpha_lookaround
```

### `lookahead_pos_open`

- live under: every profile (no `@profiles` gate)
- referenced by: [`lookahead_pos`](#lookahead_pos)
- emits: a typed shape (return_object)

```ebnf
@open_scope: { kind: lookaround }
lookahead_pos_open := "(?=" -> {type: "atom", kind: "lookaround_open"}
```

### `lookahead_pos`

- live under: every profile (no `@profiles` gate)
- referenced by: [`lookaround`](#lookaround)
- emits: a typed shape (return_object)

```ebnf
@close_scope: { kind: lookaround }
lookahead_pos := lookahead_pos_open pattern ")" -> {type: "atom", kind: "lookahead", positive: true, body: $2}
```

### `lookahead_neg_open`

- live under: every profile (no `@profiles` gate)
- referenced by: [`lookahead_neg`](#lookahead_neg)
- emits: a typed shape (return_object)

```ebnf
@open_scope: { kind: lookaround }
lookahead_neg_open := "(?!" -> {type: "atom", kind: "lookaround_open"}
```

### `lookahead_neg`

- live under: every profile (no `@profiles` gate)
- referenced by: [`lookaround`](#lookaround)
- emits: a typed shape (return_object)

```ebnf
@close_scope: { kind: lookaround }
lookahead_neg := lookahead_neg_open pattern ")" -> {type: "atom", kind: "lookahead", positive: false, body: $2}
```

### `lookbehind_pos_open`

- live under: every profile (no `@profiles` gate)
- referenced by: [`lookbehind_pos`](#lookbehind_pos)
- emits: a typed shape (return_object)

```ebnf
@open_scope: { kind: lookaround }
lookbehind_pos_open := "(?<=" -> {type: "atom", kind: "lookaround_open"}
```

### `lookbehind_pos`

- live under: every profile (no `@profiles` gate)
- referenced by: [`lookaround`](#lookaround)
- emits: a typed shape (return_object)

```ebnf
@close_scope: { kind: lookaround }
lookbehind_pos := lookbehind_pos_open pattern ")" -> {type: "atom", kind: "lookbehind", positive: true, body: $2}
```

### `lookbehind_neg_open`

- live under: every profile (no `@profiles` gate)
- referenced by: [`lookbehind_neg`](#lookbehind_neg)
- emits: a typed shape (return_object)

```ebnf
@open_scope: { kind: lookaround }
lookbehind_neg_open := "(?<!" -> {type: "atom", kind: "lookaround_open"}
```

### `lookbehind_neg`

- live under: every profile (no `@profiles` gate)
- referenced by: [`lookaround`](#lookaround)
- emits: a typed shape (return_object)

```ebnf
@close_scope: { kind: lookaround }
lookbehind_neg := lookbehind_neg_open pattern ")" -> {type: "atom", kind: "lookbehind", positive: false, body: $2}
```

### `non_atomic_lookahead_pos_open`

- live under: every profile (no `@profiles` gate)
- referenced by: [`non_atomic_lookahead_pos`](#non_atomic_lookahead_pos)
- emits: a typed shape (return_object)

```ebnf
@open_scope: { kind: lookaround }
non_atomic_lookahead_pos_open := "(?*" -> {type: "atom", kind: "lookaround_open"}
```

### `non_atomic_lookahead_pos`

- live under: every profile (no `@profiles` gate)
- referenced by: [`lookaround`](#lookaround)
- emits: a typed shape (return_object)

```ebnf
@close_scope: { kind: lookaround }
non_atomic_lookahead_pos := non_atomic_lookahead_pos_open pattern ")" -> {type: "atom", kind: "non_atomic_lookahead", positive: true, body: $2}
```

### `non_atomic_lookbehind_pos_open`

- live under: every profile (no `@profiles` gate)
- referenced by: [`non_atomic_lookbehind_pos`](#non_atomic_lookbehind_pos)
- emits: a typed shape (return_object)

```ebnf
@open_scope: { kind: lookaround }
non_atomic_lookbehind_pos_open := "(?<*" -> {type: "atom", kind: "lookaround_open"}
```

### `non_atomic_lookbehind_pos`

- live under: every profile (no `@profiles` gate)
- referenced by: [`lookaround`](#lookaround)
- emits: a typed shape (return_object)

```ebnf
@close_scope: { kind: lookaround }
non_atomic_lookbehind_pos := non_atomic_lookbehind_pos_open pattern ")" -> {type: "atom", kind: "non_atomic_lookbehind", positive: true, body: $2}
```

### `alpha_lookaround_open`

- live under: every profile (no `@profiles` gate)
- referenced by: [`alpha_lookaround`](#alpha_lookaround)
- emits: a typed shape (return_scalar)

```ebnf
@open_scope: { kind: lookaround }
alpha_lookaround_open := "(*" alpha_lookaround_name ":" -> $2
```

### `alpha_lookaround`

- live under: every profile (no `@profiles` gate)
- referenced by: [`lookaround`](#lookaround)
- emits: a typed shape (return_object)

```ebnf
@close_scope: { kind: lookaround }
alpha_lookaround := alpha_lookaround_open pattern? ")" -> {type: "atom", kind: "alpha_lookaround", name: $1, body: $2}
```

### `alpha_lookaround_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`alpha_lookaround_open`](#alpha_lookaround_open)
- emits: the default envelope (no `->` annotation)

```ebnf
alpha_lookaround_name := atomic_alpha_lookaround_name
                      | non_atomic_alpha_lookaround_name
```

### `atomic_alpha_lookaround_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`alpha_lookaround_name`](#alpha_lookaround_name), [`alpha_condition_assertion`](#alpha_condition_assertion)
- emits: the default envelope (no `->` annotation)

```ebnf
atomic_alpha_lookaround_name := "pla"
                             | "positive_lookahead"
                             | "nla"
                             | "negative_lookahead"
                             | "plb"
                             | "positive_lookbehind"
                             | "nlb"
                             | "negative_lookbehind"
```

### `non_atomic_alpha_lookaround_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`alpha_lookaround_name`](#alpha_lookaround_name)
- emits: the default envelope (no `->` annotation)

```ebnf
non_atomic_alpha_lookaround_name := "napla"
                                 | "non_atomic_positive_lookahead"
                                 | "naplb"
                                 | "non_atomic_positive_lookbehind"
```

### `scan_substring_group`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: a typed shape (return_object)

```ebnf
scan_substring_group := "(*" scan_substring_name ":" returned_capture_group_list pattern? ")" -> {type: "atom", kind: "scan_substring_group", name: $2, captures: $4, body: $5}
```

### `scan_substring_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`scan_substring_group`](#scan_substring_group)
- emits: the default envelope (no `->` annotation)

```ebnf
scan_substring_name := "scs"
                    | "scan_substring"
```

### `script_run_group`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: a typed shape (return_object)

```ebnf
script_run_group := "(*" script_run_name ":" pattern? ")" -> {type: "atom", kind: "script_run_group", name: $2, body: $4}
```

### `script_run_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`script_run_group`](#script_run_group)
- emits: the default envelope (no `->` annotation)

```ebnf
script_run_name := "sr"
                | "script_run"
                | "asr"
                | "atomic_script_run"
```

### `subroutine_call`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: a typed shape (return_object)

```ebnf
subroutine_call := "(?" returned_capture_subroutine ")" -> {type: "atom", kind: "subroutine_call", target: $2}
                | "(?" subroutine_target ")" -> {type: "atom", kind: "subroutine_call", target: $2}
```

### `returned_capture_subroutine`

- live under: every profile (no `@profiles` gate)
- referenced by: [`subroutine_call`](#subroutine_call)
- emits: a typed shape (return_object)

```ebnf
returned_capture_subroutine := subroutine_target returned_capture_group_list -> {subroutine: $1, captures: $2}
```

### `returned_capture_group_list`

- live under: every profile (no `@profiles` gate)
- referenced by: [`scan_substring_group`](#scan_substring_group), [`returned_capture_subroutine`](#returned_capture_subroutine)
- emits: the default envelope (no `->` annotation)

```ebnf
returned_capture_group_list := "(" returned_capture_group ("," returned_capture_group)* ")"
```

### `returned_capture_group`

- live under: every profile (no `@profiles` gate)
- referenced by: [`returned_capture_group_list`](#returned_capture_group_list)
- emits: the default envelope (no `->` annotation)

```ebnf
returned_capture_group := scs_capture_number
                       | scs_capture_name_ref
```

### `scs_capture_number`

- live under: every profile (no `@profiles` gate)
- referenced by: [`returned_capture_group`](#returned_capture_group)
- emits: a typed shape (return_scalar)

```ebnf
@gen_predicate: { name: fact_count_at_least, args: [regex_capture_group, $value], phase: post }
scs_capture_number := signed_digits -> $1
```

### `scs_capture_name_ref`

- live under: every profile (no `@profiles` gate)
- referenced by: [`returned_capture_group`](#returned_capture_group)
- emits: a typed shape (return_scalar)

```ebnf
scs_capture_name_ref := "<" scs_capture_name ">" -> $2.name
                     | "'" scs_capture_name "'" -> $2.name
```

### `scs_capture_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`scs_capture_name_ref`](#scs_capture_name_ref)
- emits: a typed shape (return_object)

```ebnf
@gen_predicate: { name: has_fact, args: [regex_capture_name, $text], phase: post }
@predicate: { name: has_fact, args: [regex_defined_capture_name, $name], phase: final }
scs_capture_name := name -> { name: $1 }
```

### `named_subroutine_target`

- live under: every profile (no `@profiles` gate)
- referenced by: [`subroutine_target`](#subroutine_target)
- emits: a typed shape (return_object)

```ebnf
@predicate: { name: has_fact, args: [regex_defined_capture_name, $name], phase: final, view: shaped }
named_subroutine_target := "&" reference_name -> {kind: "named", name: $2}
                        | "P>" reference_name -> {kind: "python_named", name: $2}
```

### `subroutine_target`

- live under: every profile (no `@profiles` gate)
- referenced by: [`subroutine_call`](#subroutine_call), [`returned_capture_subroutine`](#returned_capture_subroutine)
- emits: a typed shape (return_object, return_scalar)

```ebnf
subroutine_target := named_subroutine_target -> $1
                  | "R" -> {kind: "recursion"}
                  | signed_digits -> {kind: "numeric", value: $1.value, sign: $1.sign}
```

### `python_named_backreference`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: a typed shape (return_object)

```ebnf
@predicate: { name: has_fact, args: [regex_defined_capture_name, $ref], phase: final, view: shaped }
python_named_backreference := "(?P=" reference_name ")" -> {type: "backreference", kind: "python_named", ref: $2}
```

### `inline_modifiers`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: a typed shape (return_object)

```ebnf
inline_modifiers := "(?" modifier_spec? ")" -> {type: "atom", kind: "inline_modifiers", spec: $2}
```

### `scoped_inline_modifiers`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: a typed shape (return_object)

```ebnf
scoped_inline_modifiers := "(?" modifier_spec ":" pattern? ")" -> {type: "atom", kind: "scoped_inline_modifiers", spec: $2, body: $4}
```

### `branch_reset_group`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: a typed shape (return_object)

```ebnf
branch_reset_group := "(?|" pattern? ")" -> {type: "atom", kind: "branch_reset_group", body: $2}
```

### `callout`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: a typed shape (return_object)

```ebnf
callout := "(?C" callout_arg? ")" -> {type: "atom", kind: "callout", arg: $2}
```

### `callout_arg`

- live under: every profile (no `@profiles` gate)
- referenced by: [`callout`](#callout), [`condition_callout`](#condition_callout)
- emits: the default envelope (no `->` annotation)

```ebnf
callout_arg := callout_number
            | callout_string
```

### `callout_number`

- live under: every profile (no `@profiles` gate)
- referenced by: [`callout_arg`](#callout_arg)
- emits: the default envelope (no `->` annotation)

```ebnf
@transform: str::parse::<usize>().unwrap_or(0)
callout_number := callout_number_body
```

### `callout_number_body`

- live under: every profile (no `@profiles` gate)
- referenced by: [`callout_number`](#callout_number)
- emits: the default envelope (no `->` annotation)

```ebnf
callout_number_body := "0"+ callout_number_core?
                    | callout_number_core
```

### `callout_number_core`

- live under: every profile (no `@profiles` gate)
- referenced by: [`callout_number_body`](#callout_number_body)
- emits: the default envelope (no `->` annotation)

```ebnf
callout_number_core := "25" ("0" | "1" | "2" | "3" | "4" | "5")
                    | "2" ("0" | "1" | "2" | "3" | "4") digit
                    | "1" digit digit
                    | nonzero_digit digit
                    | nonzero_digit
```

### `callout_string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`callout_arg`](#callout_arg)
- emits: the default envelope (no `->` annotation)

```ebnf
callout_string := callout_backtick_string
               | callout_single_string
               | callout_double_string
               | callout_caret_string
               | callout_percent_string
               | callout_hash_string
               | callout_dollar_string
               | callout_brace_string
```

### `callout_backtick_string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`callout_string`](#callout_string)
- emits: a typed shape (return_object)

```ebnf
callout_backtick_string := "`" callout_backtick_payload "`" -> {quote: "backtick", payload: $2}
```

### `callout_single_string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`callout_string`](#callout_string)
- emits: a typed shape (return_object)

```ebnf
callout_single_string := "'" callout_single_payload "'" -> {quote: "single", payload: $2}
```

### `callout_double_string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`callout_string`](#callout_string)
- emits: a typed shape (return_object)

```ebnf
callout_double_string := "\"" callout_double_payload "\"" -> {quote: "double", payload: $2}
```

### `callout_caret_string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`callout_string`](#callout_string)
- emits: a typed shape (return_object)

```ebnf
callout_caret_string := "^" callout_caret_payload "^" -> {quote: "caret", payload: $2}
```

### `callout_percent_string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`callout_string`](#callout_string)
- emits: a typed shape (return_object)

```ebnf
callout_percent_string := "%" callout_percent_payload "%" -> {quote: "percent", payload: $2}
```

### `callout_hash_string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`callout_string`](#callout_string)
- emits: a typed shape (return_object)

```ebnf
callout_hash_string := "#" callout_hash_payload "#" -> {quote: "hash", payload: $2}
```

### `callout_dollar_string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`callout_string`](#callout_string)
- emits: a typed shape (return_object)

```ebnf
callout_dollar_string := "$" callout_dollar_payload "$" -> {quote: "dollar", payload: $2}
```

### `callout_brace_string`

- live under: every profile (no `@profiles` gate)
- referenced by: [`callout_string`](#callout_string)
- emits: a typed shape (return_object)

```ebnf
callout_brace_string := "{" callout_brace_payload "}" -> {quote: "brace", payload: $2}
```

### `callout_backtick_payload`

- live under: every profile (no `@profiles` gate)
- referenced by: [`callout_backtick_string`](#callout_backtick_string)
- emits: a typed shape (return_scalar)

```ebnf
callout_backtick_payload := ("``" | !"`" builtin_any_char)* -> $text
```

### `callout_single_payload`

- live under: every profile (no `@profiles` gate)
- referenced by: [`callout_single_string`](#callout_single_string)
- emits: a typed shape (return_scalar)

```ebnf
callout_single_payload := ("''" | !"'" builtin_any_char)* -> $text
```

### `callout_double_payload`

- live under: every profile (no `@profiles` gate)
- referenced by: [`callout_double_string`](#callout_double_string)
- emits: a typed shape (return_scalar)

```ebnf
callout_double_payload := ("\"\"" | !"\"" builtin_any_char)* -> $text
```

### `callout_caret_payload`

- live under: every profile (no `@profiles` gate)
- referenced by: [`callout_caret_string`](#callout_caret_string)
- emits: a typed shape (return_scalar)

```ebnf
callout_caret_payload := ("^^" | !"^" builtin_any_char)* -> $text
```

### `callout_percent_payload`

- live under: every profile (no `@profiles` gate)
- referenced by: [`callout_percent_string`](#callout_percent_string)
- emits: a typed shape (return_scalar)

```ebnf
callout_percent_payload := ("%%" | !"%" builtin_any_char)* -> $text
```

### `callout_hash_payload`

- live under: every profile (no `@profiles` gate)
- referenced by: [`callout_hash_string`](#callout_hash_string)
- emits: a typed shape (return_scalar)

```ebnf
callout_hash_payload := ("##" | !"#" builtin_any_char)* -> $text
```

### `callout_dollar_payload`

- live under: every profile (no `@profiles` gate)
- referenced by: [`callout_dollar_string`](#callout_dollar_string)
- emits: a typed shape (return_scalar)

```ebnf
callout_dollar_payload := ("$$" | !"$" builtin_any_char)* -> $text
```

### `callout_brace_payload`

- live under: every profile (no `@profiles` gate)
- referenced by: [`callout_brace_string`](#callout_brace_string)
- emits: a typed shape (return_scalar)

```ebnf
callout_brace_payload := ("}}" | !"}" builtin_any_char)* -> $text
```

### `modifier_spec`

- live under: every profile (no `@profiles` gate)
- referenced by: [`inline_modifiers`](#inline_modifiers), [`scoped_inline_modifiers`](#scoped_inline_modifiers)
- emits: a typed shape (return_object)

```ebnf
modifier_spec := "^" modifier_seq? -> {reset: true, seq: $2}
              | modifier_seq -> {reset: false, seq: $1}
```

### `modifier_seq`

- live under: every profile (no `@profiles` gate)
- referenced by: [`modifier_spec`](#modifier_spec)
- emits: a typed shape (return_object)

```ebnf
modifier_seq := modifier_group "-" modifier_group -> {set: $1, unset: $3}
             | modifier_group -> {set: $1, unset: []}
             | "-" modifier_group -> {set: [], unset: $2}
```

### `modifier_group`

- live under: every profile (no `@profiles` gate)
- referenced by: [`modifier_seq`](#modifier_seq)
- emits: a typed shape (return_array)

```ebnf
modifier_group := modifier_item+ -> [$1**]
```

### `modifier_item`

- live under: every profile (no `@profiles` gate)
- referenced by: [`modifier_group`](#modifier_group)
- emits: a typed shape (return_object, return_scalar)

```ebnf
modifier_item := "a" ascii_restrict_modifier -> {char: "a", restrict: $2}
              | "a" -> "a"
              | "xx" -> "xx"
              | "x" -> "x"
              | modifier_char
```

### `ascii_restrict_modifier`

- live under: every profile (no `@profiles` gate)
- referenced by: [`modifier_item`](#modifier_item)
- emits: a typed shape (return_scalar)

```ebnf
ascii_restrict_modifier := ("D" | "S" | "W" | "P" | "T") -> $text
```

### `modifier_char`

- live under: every profile (no `@profiles` gate)
- referenced by: [`modifier_item`](#modifier_item)
- emits: the default envelope (no `->` annotation)

```ebnf
modifier_char := "i"
              | "m"
              | "s"
              | "U"
              | "J"
              | "n"
              | "r"
```

### `conditional`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: a typed shape (return_object)

```ebnf
conditional := "(?(" condition ")" yes_branch ("|" no_branch)? ")" -> {type: "atom", kind: "conditional", condition: $2, yes_branch: $4, no_branch: $5}
```

### `yes_branch`

- live under: every profile (no `@profiles` gate)
- referenced by: [`conditional`](#conditional)
- emits: the default envelope (no `->` annotation)

```ebnf
yes_branch := conditional_branch
```

### `no_branch`

- live under: every profile (no `@profiles` gate)
- referenced by: [`conditional`](#conditional)
- emits: the default envelope (no `->` annotation)

```ebnf
no_branch := conditional_branch
```

### `conditional_branch`

- live under: every profile (no `@profiles` gate)
- referenced by: [`yes_branch`](#yes_branch), [`no_branch`](#no_branch)
- emits: a typed shape (return_array)

```ebnf
conditional_branch := piece* -> [$1**]
```

### `condition`

- live under: every profile (no `@profiles` gate)
- referenced by: [`conditional`](#conditional)
- emits: the default envelope (no `->` annotation)

```ebnf
condition := define_condition
          | version_condition
          | condition_callout_assertion
          | condition_assertion
          | name_ref
          | recursion_condition
          | name
          | signed_digits
          | digits
```

### `define_condition`

- live under: every profile (no `@profiles` gate)
- referenced by: [`condition`](#condition)
- emits: a typed shape (return_object)

```ebnf
define_condition := "DEFINE" -> {kind: "define"}
```

### `version_condition`

- live under: every profile (no `@profiles` gate)
- referenced by: [`condition`](#condition)
- emits: a typed shape (return_object)

```ebnf
version_condition := "VERSION" version_operator version_number -> {kind: "version", operator: $2, number: $3}
```

### `version_operator`

- live under: every profile (no `@profiles` gate)
- referenced by: [`version_condition`](#version_condition)
- emits: the default envelope (no `->` annotation)

```ebnf
version_operator := ">="
                 | "="
```

### `version_number`

- live under: every profile (no `@profiles` gate)
- referenced by: [`version_condition`](#version_condition)
- emits: a typed shape (return_object)

```ebnf
version_number := digits "." digits -> {major: $1, minor: $3}
               | digits -> {major: $1, minor: null}
```

### `condition_callout_assertion`

- live under: every profile (no `@profiles` gate)
- referenced by: [`condition`](#condition)
- emits: a typed shape (return_object)

```ebnf
condition_callout_assertion := condition_callout "(" condition_assertion -> {kind: "callout_assertion", callout: $1, assertion: $3}
```

### `condition_callout`

- live under: every profile (no `@profiles` gate)
- referenced by: [`condition_callout_assertion`](#condition_callout_assertion)
- emits: a typed shape (return_object)

```ebnf
condition_callout := "?C" callout_arg? ")" -> {kind: "callout", arg: $2}
```

### `condition_assertion`

- live under: every profile (no `@profiles` gate)
- referenced by: [`condition`](#condition), [`condition_callout_assertion`](#condition_callout_assertion)
- emits: a typed shape (return_object)

```ebnf
condition_assertion := "?=" pattern -> {kind: "lookahead", positive: true, body: $2}
                    | "?!" pattern -> {kind: "lookahead", positive: false, body: $2}
                    | "?<=" pattern -> {kind: "lookbehind", positive: true, body: $2}
                    | "?<!" pattern -> {kind: "lookbehind", positive: false, body: $2}
                    | alpha_condition_assertion
```

### `alpha_condition_assertion`

- live under: every profile (no `@profiles` gate)
- referenced by: [`condition_assertion`](#condition_assertion)
- emits: a typed shape (return_object)

```ebnf
alpha_condition_assertion := "*" atomic_alpha_lookaround_name ":" pattern? -> {kind: "alpha_lookaround", name: $2, body: $4}
```

### `recursion_condition`

- live under: every profile (no `@profiles` gate)
- referenced by: [`condition`](#condition)
- emits: a typed shape (return_object)

```ebnf
recursion_condition := "R" digits? -> {kind: "recursion", group: $2}
                    | "R&" name -> {kind: "recursion_named", name: $2}
```

### `directive_verb`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: a typed shape (return_object)

```ebnf
directive_verb := "(*" directive_body_quantifiable ")" -> {type: "atom", kind: "directive_verb", body: $2}
```

### `directive_verb_nonquant`

- live under: every profile (no `@profiles` gate)
- referenced by: [`piece`](#piece)
- emits: a typed shape (return_object)

```ebnf
directive_verb_nonquant := "(*" directive_body_nonquantifiable ")" -> {type: "atom", kind: "directive_verb", body: $2}
```

### `directive_body_quantifiable`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_verb`](#directive_verb)
- emits: the default envelope (no `->` annotation)

```ebnf
directive_body_quantifiable := directive_accept_named
                            | directive_relaxed_named
```

### `directive_body_nonquantifiable`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_verb_nonquant`](#directive_verb_nonquant)
- emits: the default envelope (no `->` annotation)

```ebnf
directive_body_nonquantifiable := directive_mark_named
                               | directive_verb_named
                               | directive_mark_shorthand
```

### `directive_accept_named`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_body_quantifiable`](#directive_body_quantifiable)
- emits: a typed shape (return_object)

```ebnf
directive_accept_named := "ACCEPT" directive_payload_colon? -> {kind: "named", name: $1, payload: $2}
```

### `directive_mark_named`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_body_nonquantifiable`](#directive_body_nonquantifiable)
- emits: a typed shape (return_object)

```ebnf
directive_mark_named := "MARK" directive_payload_colon_required -> {kind: "named", name: $1, payload: $2}
```

### `directive_verb_named`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_body_nonquantifiable`](#directive_body_nonquantifiable)
- emits: a typed shape (return_object)

```ebnf
directive_verb_named := directive_verb_name_nonaccept directive_payload_colon? -> {kind: "named", name: $1, payload: $2}
```

### `directive_limit_named`

- live under: every profile (no `@profiles` gate)
- referenced by: [`start_option_body`](#start_option_body)
- emits: a typed shape (return_object)

```ebnf
directive_limit_named := directive_limit_name directive_payload_equals -> {kind: "named", name: $1, payload: $2}
```

### `directive_option_named`

- live under: every profile (no `@profiles` gate)
- referenced by: [`start_option_body`](#start_option_body)
- emits: a typed shape (return_object)

```ebnf
directive_option_named := directive_option_name -> {kind: "named", name: $1, payload: []}
```

### `directive_relaxed_named`

- live under: `relaxed` only
- referenced by: [`directive_body_quantifiable`](#directive_body_quantifiable)
- emits: a typed shape (return_object)

```ebnf
@profiles: ["relaxed"]
directive_relaxed_named := !(("MARK" | "ACCEPT" | directive_verb_name_nonaccept | directive_limit_name | directive_option_name) (":" | "=" | ")")) directive_name_relaxed directive_payload_suffix? -> {kind: "named", name: $2, payload: $3}
```

### `directive_mark_shorthand`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_body_nonquantifiable`](#directive_body_nonquantifiable)
- emits: a typed shape (return_object)

```ebnf
directive_mark_shorthand := ":" directive_payload_required -> {kind: "mark_shorthand", payload: $2}
```

### `directive_payload_colon_required`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_mark_named`](#directive_mark_named)
- emits: a typed shape (return_object)

```ebnf
directive_payload_colon_required := ":" directive_payload_required -> {separator: ":", value: $2}
```

### `directive_payload_colon`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_accept_named`](#directive_accept_named), [`directive_verb_named`](#directive_verb_named)
- emits: a typed shape (return_object)

```ebnf
directive_payload_colon := ":" directive_payload_simple? -> {separator: ":", value: $2}
```

### `directive_payload_equals`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_limit_named`](#directive_limit_named)
- emits: a typed shape (return_object)

```ebnf
directive_payload_equals := "=" directive_payload_digits -> {separator: "=", value: $2}
```

### `directive_payload_digits`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_payload_equals`](#directive_payload_equals)
- emits: a typed shape (return_scalar)

```ebnf
directive_payload_digits := directive_limit_value_body -> $text
```

### `directive_limit_value_body`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_payload_digits`](#directive_payload_digits)
- emits: the default envelope (no `->` annotation)

```ebnf
directive_limit_value_body := "0"+ directive_limit_value_core?
                           | directive_limit_value_core
```

### `directive_limit_value_core`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_limit_value_body`](#directive_limit_value_body)
- emits: the default envelope (no `->` annotation)

```ebnf
directive_limit_value_core := ("1" | "2" | "3") digit digit digit digit digit digit digit digit digit
                           | "4" ("0" | "1") digit digit digit digit digit digit digit digit
                           | "42" ("0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8") digit digit digit digit digit digit digit
                           | "429" ("0" | "1" | "2" | "3") digit digit digit digit digit digit
                           | "4294" ("0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8") digit digit digit digit digit
                           | "42949" ("0" | "1" | "2" | "3" | "4" | "5") digit digit digit digit
                           | "429496" ("0" | "1" | "2" | "3" | "4" | "5" | "6") digit digit digit
                           | "4294967" ("0" | "1") digit digit
                           | "42949672" ("0" | "1" | "2" | "3" | "4" | "5" | "6" | "7") digit
                           | "429496728" digit
                           | nonzero_digit digit digit digit digit digit digit digit digit
                           | nonzero_digit digit digit digit digit digit digit digit
                           | nonzero_digit digit digit digit digit digit digit
                           | nonzero_digit digit digit digit digit digit
                           | nonzero_digit digit digit digit digit
                           | nonzero_digit digit digit digit
                           | nonzero_digit digit digit
                           | nonzero_digit digit
                           | nonzero_digit
```

### `directive_payload_required`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_mark_shorthand`](#directive_mark_shorthand), [`directive_payload_colon_required`](#directive_payload_colon_required)
- emits: a typed shape (return_scalar)

```ebnf
directive_payload_required := directive_payload_core
                           | (!")" builtin_any_char)+ -> $text
```

### `directive_payload_core`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_payload_required`](#directive_payload_required)
- emits: a typed shape (return_scalar)

```ebnf
directive_payload_core := (letter | digit | "_")+ -> $text
```

### `directive_payload_simple`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_payload_colon`](#directive_payload_colon), [`directive_payload_suffix`](#directive_payload_suffix)
- emits: a typed shape (return_scalar)

```ebnf
directive_payload_simple := (!")" builtin_any_char)* -> $text
```

### `directive_payload_suffix`

- live under: `relaxed` only
- referenced by: [`directive_relaxed_named`](#directive_relaxed_named)
- emits: a typed shape (return_object)

```ebnf
@profiles: ["relaxed"]
directive_payload_suffix := ":" directive_payload_simple? -> {separator: ":", value: $2}
                         | "=" directive_payload_simple? -> {separator: "=", value: $2}
```

### `directive_verb_name_nonaccept`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_verb_named`](#directive_verb_named), [`directive_relaxed_named`](#directive_relaxed_named)
- emits: the default envelope (no `->` annotation)

```ebnf
directive_verb_name_nonaccept := "FAIL"
                              | "F"
                              | "COMMIT"
                              | "PRUNE"
                              | "SKIP"
                              | "THEN"
```

### `directive_limit_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_limit_named`](#directive_limit_named), [`directive_relaxed_named`](#directive_relaxed_named)
- emits: the default envelope (no `->` annotation)

```ebnf
directive_limit_name := "LIMIT_HEAP"
                     | "LIMIT_MATCH"
                     | "LIMIT_DEPTH"
                     | "LIMIT_RECURSION"
```

### `directive_option_name`

- live under: every profile (no `@profiles` gate)
- referenced by: [`directive_option_named`](#directive_option_named), [`directive_relaxed_named`](#directive_relaxed_named)
- emits: the default envelope (no `->` annotation)

```ebnf
directive_option_name := "UTF32"
                      | "UTF16"
                      | "UTF8"
                      | "UTF"
                      | "UCP"
                      | "NOTEMPTY_ATSTART"
                      | "NOTEMPTY"
                      | "NO_AUTO_POSSESS"
                      | "NO_DOTSTAR_ANCHOR"
                      | "NO_JIT"
                      | "NO_START_OPT"
                      | "CASELESS_RESTRICT"
                      | "TURKISH_CASING"
                      | "CRLF"
                      | "CR"
                      | "LF"
                      | "ANYCRLF"
                      | "ANY"
                      | "NUL"
                      | "BSR_ANYCRLF"
                      | "BSR_UNICODE"
```

### `directive_name_relaxed`

- live under: `relaxed` only
- referenced by: [`directive_relaxed_named`](#directive_relaxed_named)
- emits: a typed shape (return_scalar)

```ebnf
@profiles: ["relaxed"]
directive_name_relaxed := letter (letter | digit | "_" | "-")* -> $text
```

### `extended_class`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: a typed shape (return_object)

```ebnf
extended_class := "(?[" extended_class_content "])" -> {type: "atom", kind: "extended_class", body: $2}
```

### `extended_class_content`

- live under: every profile (no `@profiles` gate)
- referenced by: [`extended_class`](#extended_class), [`extended_class_nested`](#extended_class_nested)
- emits: the default envelope (no `->` annotation)

```ebnf
extended_class_content := extended_class_element*
```

### `extended_class_element`

- live under: every profile (no `@profiles` gate)
- referenced by: [`extended_class_content`](#extended_class_content)
- emits: the default envelope (no `->` annotation)

```ebnf
extended_class_element := extended_class_nested
                       | escape
                       | extended_class_backspace_escape
                       | extended_class_regular
```

### `extended_class_nested`

- live under: every profile (no `@profiles` gate)
- referenced by: [`extended_class_element`](#extended_class_element)
- emits: the default envelope (no `->` annotation)

```ebnf
extended_class_nested := "[" extended_class_content "]"
```

### `extended_class_backspace_escape`

- live under: every profile (no `@profiles` gate)
- referenced by: [`extended_class_element`](#extended_class_element)
- emits: a typed shape (return_object)

```ebnf
extended_class_backspace_escape := "\\b" -> {type: "escape", kind: "shorthand", char: "b"}
```

### `extended_class_regular`

- live under: every profile (no `@profiles` gate)
- referenced by: [`extended_class_element`](#extended_class_element)
- emits: the default envelope (no `->` annotation)

```ebnf
extended_class_regular := letter
                       | digit
                       | whitespace
                       | extended_class_special
                       | unicode_char
```

### `extended_class_special`

- live under: every profile (no `@profiles` gate)
- referenced by: [`extended_class_regular`](#extended_class_regular)
- emits: the default envelope (no `->` annotation)

```ebnf
extended_class_special := "!"
                       | "\""
                       | "#"
                       | "$"
                       | "%"
                       | "&"
                       | "'"
                       | "("
                       | ")"
                       | "*"
                       | "+"
                       | ","
                       | "-"
                       | "."
                       | "/"
                       | ":"
                       | ";"
                       | "<"
                       | "="
                       | ">"
                       | "?"
                       | "@"
                       | "^"
                       | "_"
                       | "`"
                       | "{"
                       | "|"
                       | "}"
                       | "~"
```

### `code_block`

- live under: every profile (no `@profiles` gate)
- referenced by: [`atom`](#atom)
- emits: the default envelope (no `->` annotation)

```ebnf
code_block := code_block_lang
           | code_block_plain
```

### `code_block_plain`

- live under: every profile (no `@profiles` gate)
- referenced by: [`code_block`](#code_block)
- emits: a typed shape (return_object)

```ebnf
code_block_plain := "(?{" code_content "})" -> {type: "atom", kind: "code_block", lang: null, content: $2}
```

### `code_block_lang`

- live under: every profile (no `@profiles` gate)
- referenced by: [`code_block`](#code_block)
- emits: a typed shape (return_object)

```ebnf
code_block_lang := "(?{" code_lang ":" ws? code_content "})" -> {type: "atom", kind: "code_block", lang: $2, content: $5}
```

### `code_lang`

- live under: every profile (no `@profiles` gate)
- referenced by: [`code_block_lang`](#code_block_lang)
- emits: the default envelope (no `->` annotation)

```ebnf
code_lang := "lua"
          | "js"
          | "javascript"
          | "rhai"
          | "native"
          | "wasm"
```

### `code_content`

- live under: every profile (no `@profiles` gate)
- referenced by: [`code_block_plain`](#code_block_plain), [`code_block_lang`](#code_block_lang), [`code_balanced_braces`](#code_balanced_braces)
- emits: the default envelope (no `->` annotation)

```ebnf
code_content := code_element*
```

### `code_element`

- live under: every profile (no `@profiles` gate)
- referenced by: [`code_content`](#code_content)
- emits: the default envelope (no `->` annotation)

```ebnf
code_element := code_string_double
             | code_string_single
             | code_balanced_braces
             | code_escaped_char
             | code_regular_char
```

### `code_string_double`

- live under: every profile (no `@profiles` gate)
- referenced by: [`code_element`](#code_element)
- emits: the default envelope (no `->` annotation)

```ebnf
code_string_double := "\"" code_string_double_char* "\""
```

### `code_string_double_char`

- live under: every profile (no `@profiles` gate)
- referenced by: [`code_string_double`](#code_string_double)
- emits: the default envelope (no `->` annotation)

```ebnf
code_string_double_char := code_string_escape
                        | code_not_quote_or_backslash
```

### `code_string_single`

- live under: every profile (no `@profiles` gate)
- referenced by: [`code_element`](#code_element)
- emits: the default envelope (no `->` annotation)

```ebnf
code_string_single := "'" code_string_single_char* "'"
```

### `code_string_single_char`

- live under: every profile (no `@profiles` gate)
- referenced by: [`code_string_single`](#code_string_single)
- emits: the default envelope (no `->` annotation)

```ebnf
code_string_single_char := code_string_escape
                        | code_not_squote_or_backslash
```

### `code_string_escape`

- live under: every profile (no `@profiles` gate)
- referenced by: [`code_string_double_char`](#code_string_double_char), [`code_string_single_char`](#code_string_single_char)
- emits: the default envelope (no `->` annotation)

```ebnf
code_string_escape := "\\" any_char
```

### `code_balanced_braces`

- live under: every profile (no `@profiles` gate)
- referenced by: [`code_element`](#code_element)
- emits: the default envelope (no `->` annotation)

```ebnf
code_balanced_braces := "{" code_content "}"
```

### `code_escaped_char`

- live under: every profile (no `@profiles` gate)
- referenced by: [`code_element`](#code_element)
- emits: the default envelope (no `->` annotation)

```ebnf
code_escaped_char := "\\" any_char
```

### `code_regular_char`

- live under: every profile (no `@profiles` gate)
- referenced by: [`code_element`](#code_element)
- emits: the default envelope (no `->` annotation)

```ebnf
code_regular_char := letter
                  | digit
                  | whitespace
                  | code_safe_special
                  | unicode_char
```

### `code_not_quote_or_backslash`

- live under: every profile (no `@profiles` gate)
- referenced by: [`code_string_double_char`](#code_string_double_char)
- emits: the default envelope (no `->` annotation)

```ebnf
code_not_quote_or_backslash := letter
                            | digit
                            | whitespace
                            | code_safe_special
                            | unicode_char
                            | "'"
                            | "{"
                            | "}"
```

### `code_not_squote_or_backslash`

- live under: every profile (no `@profiles` gate)
- referenced by: [`code_string_single_char`](#code_string_single_char)
- emits: the default envelope (no `->` annotation)

```ebnf
code_not_squote_or_backslash := letter
                             | digit
                             | whitespace
                             | code_safe_special
                             | unicode_char
                             | "\""
                             | "{"
                             | "}"
```

### `code_safe_special`

- live under: every profile (no `@profiles` gate)
- referenced by: [`code_regular_char`](#code_regular_char), [`code_not_quote_or_backslash`](#code_not_quote_or_backslash), [`code_not_squote_or_backslash`](#code_not_squote_or_backslash)
- emits: the default envelope (no `->` annotation)

```ebnf
code_safe_special := "!"
                  | "@"
                  | "#"
                  | "$"
                  | "%"
                  | "^"
                  | "&"
                  | "*"
                  | "("
                  | ")"
                  | "-"
                  | "+"
                  | "="
                  | "["
                  | "]"
                  | "|"
                  | ":"
                  | ";"
                  | "<"
                  | ">"
                  | ","
                  | "."
                  | "?"
                  | "/"
                  | "`"
                  | "~"
                  | "_"
```

### `letter`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quoted_literal_char`](#quoted_literal_char), [`literal_char`](#literal_char), [`name`](#name), [`class_literal_nocaret`](#class_literal_nocaret), [`quoted_class_literal_char`](#quoted_class_literal_char), [`class_range_decodable_atom`](#class_range_decodable_atom), [`class_literal`](#class_literal), [`prop_name`](#prop_name), [`directive_payload_core`](#directive_payload_core), [`directive_name_relaxed`](#directive_name_relaxed), [`extended_class_regular`](#extended_class_regular), [`code_regular_char`](#code_regular_char), [`code_not_quote_or_backslash`](#code_not_quote_or_backslash), [`code_not_squote_or_backslash`](#code_not_squote_or_backslash), [`any_char`](#any_char)
- emits: the default envelope (no `->` annotation)

```ebnf
letter := "A"
       | "B"
       | "C"
       | "D"
       | "E"
       | "F"
       | "G"
       | "H"
       | "I"
       | "J"
       | "K"
       | "L"
       | "M"
       | "N"
       | "O"
       | "P"
       | "Q"
       | "R"
       | "S"
       | "T"
       | "U"
       | "V"
       | "W"
       | "X"
       | "Y"
       | "Z"
       | "a"
       | "b"
       | "c"
       | "d"
       | "e"
       | "f"
       | "g"
       | "h"
       | "i"
       | "j"
       | "k"
       | "l"
       | "m"
       | "n"
       | "o"
       | "p"
       | "q"
       | "r"
       | "s"
       | "t"
       | "u"
       | "v"
       | "w"
       | "x"
       | "y"
       | "z"
```

### `digit`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quant_bound_core`](#quant_bound_core), [`literal_open_brace`](#literal_open_brace), [`quoted_literal_char`](#quoted_literal_char), [`quoted_literal_escape_tail`](#quoted_literal_escape_tail), [`literal_char`](#literal_char), [`backreference_digits`](#backreference_digits), [`name`](#name), [`class_literal_nocaret`](#class_literal_nocaret), [`quoted_class_literal_char`](#quoted_class_literal_char), [`class_range_decodable_atom`](#class_range_decodable_atom), [`class_literal`](#class_literal), [`class_range_any_char_no_orphan_quote_end`](#class_range_any_char_no_orphan_quote_end), [`prop_name`](#prop_name), [`callout_number_core`](#callout_number_core), [`directive_limit_value_core`](#directive_limit_value_core), [`directive_payload_core`](#directive_payload_core), [`directive_name_relaxed`](#directive_name_relaxed), [`extended_class_regular`](#extended_class_regular), [`code_regular_char`](#code_regular_char), [`code_not_quote_or_backslash`](#code_not_quote_or_backslash), [`code_not_squote_or_backslash`](#code_not_squote_or_backslash), [`any_char`](#any_char), [`digits`](#digits)
- emits: the default envelope (no `->` annotation)

```ebnf
digit := "0"
      | "1"
      | "2"
      | "3"
      | "4"
      | "5"
      | "6"
      | "7"
      | "8"
      | "9"
```

### `nonzero_digit`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quant_bound_core`](#quant_bound_core), [`backreference_digits`](#backreference_digits), [`backreference_digits_single`](#backreference_digits_single), [`callout_number_core`](#callout_number_core), [`directive_limit_value_core`](#directive_limit_value_core)
- emits: the default envelope (no `->` annotation)

```ebnf
nonzero_digit := "1"
              | "2"
              | "3"
              | "4"
              | "5"
              | "6"
              | "7"
              | "8"
              | "9"
```

### `hex_digit`

- live under: every profile (no `@profiles` gate)
- referenced by: [`hex_escape_short_payload`](#hex_escape_short_payload), [`hex_digits`](#hex_digits)
- emits: the default envelope (no `->` annotation)

```ebnf
hex_digit := "0"
          | "1"
          | "2"
          | "3"
          | "4"
          | "5"
          | "6"
          | "7"
          | "8"
          | "9"
          | "A"
          | "B"
          | "C"
          | "D"
          | "E"
          | "F"
          | "a"
          | "b"
          | "c"
          | "d"
          | "e"
          | "f"
```

### `octal_digit`

- live under: every profile (no `@profiles` gate)
- referenced by: [`octal_escape_short_payload`](#octal_escape_short_payload), [`octal_digits`](#octal_digits)
- emits: the default envelope (no `->` annotation)

```ebnf
octal_digit := "0"
            | "1"
            | "2"
            | "3"
            | "4"
            | "5"
            | "6"
            | "7"
```

### `whitespace`

- live under: every profile (no `@profiles` gate)
- referenced by: [`whitespace_literal`](#whitespace_literal), [`quoted_literal_char`](#quoted_literal_char), [`quoted_literal_escape_tail`](#quoted_literal_escape_tail), [`class_literal_nocaret`](#class_literal_nocaret), [`quoted_class_literal_char`](#quoted_class_literal_char), [`class_literal`](#class_literal), [`class_range_any_char_no_orphan_quote_end`](#class_range_any_char_no_orphan_quote_end), [`simple_escape_tail`](#simple_escape_tail), [`prop_name`](#prop_name), [`extended_class_regular`](#extended_class_regular), [`code_regular_char`](#code_regular_char), [`code_not_quote_or_backslash`](#code_not_quote_or_backslash), [`code_not_squote_or_backslash`](#code_not_squote_or_backslash), [`any_char`](#any_char), [`ws`](#ws)
- emits: the default envelope (no `->` annotation)

```ebnf
whitespace := " "
           | "\t"
           | "\n"
           | "\r"
           | "\f"
           | "\v"
```

### `unicode_char`

- live under: every profile (no `@profiles` gate)
- referenced by: [`quoted_literal_char`](#quoted_literal_char), [`quoted_literal_escape_tail`](#quoted_literal_escape_tail), [`literal_char`](#literal_char), [`name`](#name), [`class_literal_nocaret`](#class_literal_nocaret), [`quoted_class_literal_char`](#quoted_class_literal_char), [`class_range_decodable_atom`](#class_range_decodable_atom), [`class_literal`](#class_literal), [`class_range_any_char_no_orphan_quote_end`](#class_range_any_char_no_orphan_quote_end), [`simple_escape_tail`](#simple_escape_tail), [`extended_class_regular`](#extended_class_regular), [`code_regular_char`](#code_regular_char), [`code_not_quote_or_backslash`](#code_not_quote_or_backslash), [`code_not_squote_or_backslash`](#code_not_squote_or_backslash), [`any_char`](#any_char)
- emits: a typed shape (return_scalar)

```ebnf
@sample: "é"
unicode_char := !builtin_ascii_char builtin_any_char -> $2
```

### `any_char`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_simple_escape_strict`](#class_simple_escape_strict), [`class_simple_escape_relaxed`](#class_simple_escape_relaxed), [`control_escape`](#control_escape), [`code_string_escape`](#code_string_escape), [`code_escaped_char`](#code_escaped_char)
- emits: the default envelope (no `->` annotation)

```ebnf
any_char := letter
         | digit
         | whitespace
         | special_char
         | unicode_char
```

### `special_char`

- live under: every profile (no `@profiles` gate)
- referenced by: [`class_range_any_char_no_orphan_quote_end`](#class_range_any_char_no_orphan_quote_end), [`simple_escape_tail`](#simple_escape_tail), [`any_char`](#any_char)
- emits: the default envelope (no `->` annotation)

```ebnf
special_char := "!"
             | "@"
             | "#"
             | "$"
             | "%"
             | "^"
             | "&"
             | "*"
             | "("
             | ")"
             | "-"
             | "+"
             | "="
             | "{"
             | "}"
             | "|"
             | "\\"
             | ":"
             | ";"
             | "\""
             | "'"
             | "<"
             | ">"
             | ","
             | "."
             | "?"
             | "/"
             | "["
             | "]"
             | "`"
             | "~"
```

### `digits`

- live under: every profile (no `@profiles` gate)
- referenced by: [`signed_digits`](#signed_digits), [`condition`](#condition), [`version_number`](#version_number), [`recursion_condition`](#recursion_condition)
- emits: the default envelope (no `->` annotation)

```ebnf
@transform: str::parse::<usize>().unwrap_or(0)
digits := digit+
```

### `hex_digits`

- live under: every profile (no `@profiles` gate)
- referenced by: [`hex_escape`](#hex_escape), [`unicode_escape`](#unicode_escape)
- emits: a typed shape (return_scalar)

```ebnf
hex_digits := hex_digit+ -> $text
```

### `octal_digits`

- live under: every profile (no `@profiles` gate)
- referenced by: [`octal_escape`](#octal_escape)
- emits: a typed shape (return_scalar)

```ebnf
octal_digits := octal_digit+ -> $text
```

### `ws`

- live under: every profile (no `@profiles` gate)
- referenced by: [`code_block_lang`](#code_block_lang)
- emits: the default envelope (no `->` annotation)

```ebnf
ws := whitespace+
```

<!-- END DERIVED -->
