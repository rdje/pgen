# Top-Level Rules

This chapter is the per-rule shape reference for the PGEN sv_preprocessor parser. It documents the `systemverilog_preprocessor_file` root, the `pp_item` dispatch, the fifteen directive shapes (every clause-22 directive since release `1.0.8`), the conditional-compilation tree, the condition / macro-formal / macro-body atom families, and the passthrough lines — grouped by rule family.

> **Status:** release `1.0.24` (AST-dump schema `13`). The schema is the one of `1.0.23`. Under `verilog_2005` and `sv_2017`, `1.0.24` refuses a `` `define `` whose line ends inside a block comment, also where the comment closes on a later line with nothing after it (the older editions end the macro text at the line end); no tree of an accepted text changes. Before it, `1.0.23` ended an escaped name before a backslash that stands immediately before a line end, for the macro's own name and for a usage in its text: the define continues (the shape schema `13` changes). No corpus tree moves. Before it, `1.0.22` (schema `12`) read a backslash in a macro's text as the standard's sentences do: immediately before a line end it continues the line, wherever it stands; before anything else it begins an escaped name, in which a quotation mark, `//` and `/*` open nothing. A string literal continued over a line is one `text` fragment (the shape schema `12` changes, with a define line that ends in two backslashes). No corpus tree moves. Before it, `1.0.21` (schema `11`) read a macro's text by its tokens. A macro string, from its `` `" `` to the `` `" `` that closes it, is the string it builds: `//` and `/*` inside it are text (the one shape schema `11` changes under every 1800 profile). Under the 1800-2023 profiles a triple-quoted string in macro text is one piece that may cross lines, and `` `""" `` is a fragment of the new kind `triple_stringize`. No corpus tree moves. Before it, `1.0.20` kept schema `10` and read a quotation mark by the edition: under the 1800-2023 profiles three quotation marks open a triple-quoted string, in passthrough text, in a directive's parameter and in a default value, so `x = """3";` is refused there and a default may hold a triple-quoted string that crosses a line. It moves no tree of a text that was accepted, and no corpus verdict. Before it, `1.0.19` closed three defects of the tree and moved no corpus tree. A list, of a usage's arguments or of a define's formals, closes where the preprocessing service closes it: an opener that nothing closes keeps it open, and in a default value a parenthesis inside brackets or braces is a nested `paren_group` (the one shape schema `10` changes). Before it, `1.0.18` closed two defects and moved no corpus tree. Under `verilog_2005` and `sv_2017` a block comment in a macro whose text ends with a backslash is ended by its `*/`, where it ran on to the next one (ledger `SVPP-0034`). And a default value's text is declared piece by piece, so the stimuli generator ends an escaped identifier with white space and writes no quote that a string did not open (ledger `SVPP-0033`). `1.0.17` adds fields and changes none: every position the annotations did not name (a directive's own word and the layout before it, its line end, the `` `endif `` line, separators, a formal list's punctuation) is a named field, so a file's text rebuilds from its tree. `1.0.16` moved no tree and no accepted input: it closes two defects of the sample generator, and for that an escaped macro name before a formal list is the `$text` rule `macro_escaped_formals_name_text` and the layout's block comment has a one-line and a line-crossing alternative. `1.0.15` moves no tree: the directive alternatives of `pp_item` sit behind one look-ahead ([`pp_item` dispatch](#pp_item-dispatch)) and the layout before a macro fragment is read once ([the macro body](#family-macro-body-12-kind-fragment)). `1.0.14` names a string continued past a backslash as `string_unterminated` and cites the conditional boxes. `1.0.13` changes only the text of the refusal clauses: each names every standard it is live under ([the refusals](#family-refusals-release-1012-citations-1013)). `1.0.12` names a refused input's clause ([the refusals](#family-refusals-release-1012-citations-1013)) and reads a usage's actuals over lines where the edition lets a directive cross one. `1.0.11` carries the bytes the tree dropped (`end`, `text`, a `body` on every dispatch branch and every fragment), hands the file's end to the grammar, closes a macro default where §22.5.1 says and reads an escaped name in `` `undef `` and the `` `ifdef `` family. `1.0.10` added the SystemVerilog family's sixth tolerated spelling — a `` `define ``'s formal argument list continued over physical lines, read under `sv_2023_tolerant` alone by the gated rule [`tolerated_formal_newline`](grammar-reference.md#tolerated_formal_newline); `1.0.9` added the four edition profiles and lexed passthrough text; release `1.0.8` (AST-dump schema `6`) derives every clause-22 directive, a line that opens with a macro usage, the backslash continuation and the `` `include `` macro path — see [Schema Versioning](schema-versioning.md). Earlier: SVPP-Slice-1 landed the full grammar typing in one comprehensive batch; the `1.0.2` `SVPP-0001` correctness fix then lifted the inline `(kw_ifdef | kw_ifndef)` alternation into the named `pp_if_keyword` rule; the `1.0.3` POST-SV-AUDIT Category-A fix corrected `macro_formals` from the raw `{first, rest}` envelope to the clean `[$2, $3::2*]` list; `1.0.5`/schema `4` added `condition_text -> $text`; and the `1.0.7` `SVPP-0004` macro-default balanced-parentheses correction (schema `5`) added `macro_default_paren_group` + `macro_default_group_atom`. As of parser release `1.0.7` / AST-dump schema version `5` the surface is **68 return annotations across 31 distinct rules** in `grammars/systemverilog_preprocessor.ebnf` (65 `return_object` + 1 `return_array` [`macro_formals`] + 2 `return_scalar` [`condition_text`, `macro_default_group_atom`]). At `1.0.10` it is **112 return annotations across 60 distinct rules** (95 `return_object` + 3 `return_array` + 14 `return_scalar`, unchanged since `1.0.9`), counted on every release in the derived [Grammar Reference](grammar-reference.md), which also lists every rule this chapter does not group. Every shape in this chapter is drawn from the live inventory at `generated/systemverilog_preprocessor_return_annotations.json` (cross-checked against the embedded inventory in `rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json` — identical content; the contract-embedded copy omits only the cosmetic `raw_text` field, the `(rule, branch_index, annotation_type, normalized_text)` tuples are byte-identical, 112 entries at `1.0.10`). That artifact, not this prose, is the machine-checkable source of truth.

## How to read this chapter

This is a **curated, grouped** reference — not a raw 64-line dump and not a copy of any IEEE 1800 LRM. For each family it gives the `kind` discriminators and field lists that the parser actually emits, transcribed from each rule's normalized return-annotation text. Where a rule has per-branch typing, the `kind` value names the matched branch; where a rule has a single sequence shape, the named fields are listed directly.

Two conventions appear throughout:

- **Dispatch rules** emit `{kind: "<branch>", body: $N}`, every branch since `1.0.11`. Consumers dispatch on `obj["kind"]`.
- **Absent optionals are `[]`, never `null`.** An un-matched optional grammar element (`macro_body?`, a conditional's `conditional_tail?`, a line end at the end of the file, …), and a `` `define ``'s `formals` when it has no formal list, surfaces as the empty array `[]`. This was verified empirically against the live parser — see [The Json Carrier](json-carrier.md).

This grammar is **directive- and line-oriented**. Unlike the VHDL and rtl_frontend grammars, it has **no** operator-precedence cascade and **no** `binop_chain` carrier. One family is a parsed expression: the IEEE 1800-2023 `` `ifdef ( … ) `` condition, a tree of `binary`, `not` and `group` nodes since `1.0.9` ([below](#family-the-1800-2023-condition-expression-sv_2023--sv_2023_tolerant)). (Through `1.0.8` an `` `elsif `` condition was `condition_expr`, a flat list of atoms; that rule is gone, and this paragraph described it until `1.0.16`.)

The annotation-language conventions (`$N`, `{field: value}`, `[...]`, string literals) follow `docs/contracts/PGEN_RETURN_ANNOTATION_PARSER_INTEGRATION_CONTRACT.md`.

## Entry point

| Profile | Entry rule | Description |
|---|---|---|
| `sv_2017` (the default) | `systemverilog_preprocessor_file` | IEEE 1800-2017 clause 22; read when no profile is given. |
| `sv_2023` | `systemverilog_preprocessor_file` | IEEE 1800-2023 clause 22. |
| `sv_2023_tolerant` | `systemverilog_preprocessor_file` | `sv_2023` plus the SystemVerilog family's closed list of tolerated spellings — in this grammar one, since `1.0.10`: a `` `define ``'s formal argument list continued over physical lines. |
| `verilog_2005` | `systemverilog_preprocessor_file` | IEEE 1364-2005 clause 19. |

Every profile enters at the same rule; what differs is which gated rules exist. The rules each profile adds or withholds are listed in the [Grammar Reference](grammar-reference.md#profiles), and the editions are explained in [Editions and Profiles](profiles.md). The grammar's `@default_profile` is `sv_2017`: a parse that names no profile reads IEEE 1800-2017.

There is no per-grammar convenience function for sv_preprocessor; the host surface is the generic `parse_grammar_profile*` family, with the family resolved by `GrammarFamily::from_str("systemverilog_preprocessor")` and a profile by `family.profile("sv_2017")` (an empty spelling gives the default); the `parse_grammar_profile_named` string overload takes `"systemverilog_preprocessor"` and a profile spelling of the table above. The spelling `"default"`, which this book showed until `1.0.16`, is no profile of this family and has been refused since `1.0.9`. See [Public API Surface](public-api.md).

## `systemverilog_preprocessor_file` (root)

Per `grammars/systemverilog_preprocessor.ebnf`:

<!-- BEGIN DERIVED svpp_contract_reference.py rules: systemverilog_preprocessor_file | prose-read-at: 4dbe515584c2 -->
```ebnf
@profile_alias: { "2017": sv_2017, "ieee1800-2017": sv_2017, "ieee_1800_2017": sv_2017 }
@profile_alias: { "2023": sv_2023, "ieee1800-2023": sv_2023, "ieee_1800_2023": sv_2023 }
@profile_alias: { "1364-2005": verilog_2005, "ieee1364-2005": verilog_2005, "ieee_1364_2005": verilog_2005 }
@default_profile: sv_2017
@entry: true
systemverilog_preprocessor_file := pp_item* refused_top_level?
-> {type: "systemverilog_preprocessor_file", items: $1}
```
<!-- END DERIVED svpp_contract_reference.py -->

The rule's second element, `refused_top_level?`, puts nothing in the tree (the annotation reads `$1` alone); it is how a line that derives no item is refused by name ([refusals](#family-refusals-release-1012-citations-1013)). The annotation produces a typed JSON object at the root of every parse:

```json
{
  "type": "systemverilog_preprocessor_file",
  "items": [/* array of pp_item shapes */]
}
```

`items` is the array of typed `pp_item` objects, one per top-level line/directive in source order. Consumers walking the sv_preprocessor AST dispatch on `obj["type"] == "systemverilog_preprocessor_file"` at the root, then iterate `obj["items"]`. This is the only rule that carries a `type` discriminator; every other dispatcher uses `kind`.

## `pp_item` dispatch

`pp_item` is the primary top-level dispatcher — an 18-kind `kind`-tagged shape covering every preprocessor line form. Since `1.0.15` its sixteen directive kinds are the alternatives of `pp_directive`, which `pp_item` enters only when the line's first character after its white space and block comments is a backtick; `pp_item` rebuilds the directive's object, so the value is what it was. The shape covers every preprocessor line form (10 branches through `1.0.7`; release `1.0.8` added the eight kinds of the seven clause-22 directives the grammar had not derived — `SV-CORPUS-GRAD.13c.2v.1`):

<!-- BEGIN DERIVED svpp_contract_reference.py rules: pp_item pp_directive directive_ahead | prose-read-at: adbca619113d -->
```ebnf
pp_item := &directive_ahead pp_directive -> {kind: $2.kind, body: $2.body}
         | pp_non_directive_line  -> {kind: "non_directive_line",  body: $1}
         | pp_blank_line          -> {kind: "blank_line",          body: $1}
pp_directive := pp_define              -> {kind: "define",              body: $1}
              | pp_undef               -> {kind: "undef",               body: $1}
              | pp_include             -> {kind: "include",             body: $1}
              | pp_timescale           -> {kind: "timescale",           body: $1}
              | pp_default_nettype     -> {kind: "default_nettype",     body: $1}
              | pp_celldefine          -> {kind: "celldefine",          body: $1}
              | pp_endcelldefine       -> {kind: "endcelldefine",       body: $1}
              | pp_resetall            -> {kind: "resetall",            body: $1}
              | pp_undefineall         -> {kind: "undefineall",         body: $1}
              | pp_unconnected_drive   -> {kind: "unconnected_drive",   body: $1}
              | pp_nounconnected_drive -> {kind: "nounconnected_drive", body: $1}
              | pp_pragma              -> {kind: "pragma",              body: $1}
              | pp_line                -> {kind: "line",                body: $1}
              | pp_begin_keywords      -> {kind: "begin_keywords",      body: $1}
              | pp_end_keywords        -> {kind: "end_keywords",        body: $1}
              | pp_conditional         -> {kind: "conditional",         body: $1}
directive_ahead := /(?:[ \t]+|\/\*([^*]|\*+[^*\/])*\*+\/)*`/
```
<!-- END DERIVED svpp_contract_reference.py -->

| `kind` | `body` shape |
|---|---|
| `"define"` | `pp_define` — `{name, formals, body, end}` |
| `"undef"` | `pp_undef` — `{name, comment}` |
| `"include"` | `pp_include` — `{path, comment}` |
| `"timescale"` | `pp_timescale` — `{unit, precision, comment}`, or `{macro, comment}` when the whole specification is one macro usage |
| `"default_nettype"` | `pp_default_nettype` — `{nettype, comment}` |
| `"celldefine"` | `pp_celldefine` — `{comment}` (`1.0.11`) |
| `"endcelldefine"` | `pp_endcelldefine` — `{comment}` (`1.0.11`) |
| `"resetall"` | `pp_resetall` — `{comment}` (`1.0.8`) |
| `"undefineall"` | `pp_undefineall` — `{comment}` (`1.0.8`) |
| `"unconnected_drive"` | `pp_unconnected_drive` — `{drive, comment}`, `drive` `{kind: "pull0"}` / `{kind: "pull1"}` (`1.0.8`) |
| `"nounconnected_drive"` | `pp_nounconnected_drive` — `{comment}` (`1.0.8`) |
| `"pragma"` | `pp_pragma` — `{name, expressions, comment}` (`1.0.8`) |
| `"line"` | `pp_line` — `{number, filename, level}` (`1.0.8`) |
| `"begin_keywords"` | `pp_begin_keywords` — `{version, comment}` (`1.0.8`) |
| `"end_keywords"` | `pp_end_keywords` — `{comment}` (`1.0.8`) |
| `"conditional"` | `pp_conditional` — `{if_branch, elsif_branches, else_branch}` |
| `"non_directive_line"` | `pp_non_directive_line` — `{text, end}`; `end` is the terminator as a string (`1.0.11`) |
| `"blank_line"` | `pp_blank_line` — `{kind: "blank", text}`; `text` is the line's bytes, its layout and terminator (`1.0.11`). The file's last line may have no terminator |

Every branch carries a `body` since `1.0.11` (schema `8`). Through `1.0.10` the `"celldefine"`, `"endcelldefine"` and `"blank_line"` branches were bodyless, and a consumer that needed the celldefine comment had to re-parse the line.

## Family: core directives (7 shapes)

<!-- BEGIN DERIVED svpp_contract_reference.py rules: pp_define pp_undef pp_include pp_timescale pp_default_nettype pp_celldefine pp_endcelldefine | prose-read-at: ea23727eb8c0 -->
```ebnf
pp_define := pp_define_escaped_formals
           | kw_define macro_simple_name formals_open macro_formal_list formal_rparen macro_body? define_end
          -> {name: $2, formals: $4, body: $6, end: $7, keyword: $1, formals_open: $3, formals_close: $5}
           | kw_define macro_object_name !formals_open macro_body? define_end
          -> {name: $2, formals: [], body: $4, end: $5, keyword: $1}
pp_undef := kw_undef undef_name directive_comment_tail newline?
         -> {name: $2, comment: $3, keyword: $1, end: $4}
pp_include := kw_include include_path directive_comment_tail line_end
           -> {path: $2, comment: $3, keyword: $1, end: $4}
pp_timescale := kw_timescale timescale_value p_slash timescale_value directive_comment_tail newline?
             -> {unit: $2, precision: $4, comment: $5, keyword: $1, slash: $3, end: $6}
              | kw_timescale p_macro_usage directive_comment_tail newline?
             -> {macro: $2, comment: $3, keyword: $1, end: $4}
pp_default_nettype := kw_default_nettype nettype_param directive_comment_tail newline?
                   -> {nettype: $2, comment: $3, keyword: $1, end: $4}
pp_celldefine := kw_celldefine directive_comment_tail newline?
              -> {comment: $2, keyword: $1, end: $3}
pp_endcelldefine := kw_endcelldefine directive_comment_tail newline?
                 -> {comment: $2, keyword: $1, end: $3}
```
<!-- END DERIVED svpp_contract_reference.py -->

**Since `1.0.17` (schema `9`)** each of these also returns `keyword`, its own word as a token with the layout that stands
before it on the line, and `end`, its line end (`[[layout], "\n"]`, `[]` at the end of a file with no newline, the string
`"\n"` for `` `include ``; `` `define `` already had `end`). `pp_timescale` returns `slash`, the `/` as a token.
`pp_define` returns `formals_open` and `formals_close` when it has a formal list. Nothing that was there moved.

| Rule | Shape | Notes |
|---|---|---|
| `pp_define` | `{keyword, name, formals_open, formals, formals_close, body, end}` (`formals_open` and `formals_close` only with a formal list) | `end` is a string (since `1.0.11`): the white space left before the newline and the newline, or what remains at the end of a file with no last newline. Under the two 2023 profiles a macro with an escaped name and a formal list is read by `pp_define_escaped_formals`, with the same fields and `name_end`, the white-space character that ends the name. `name` is the un-annotated name envelope `[[layout], "NAME"]`; `formals` is the typed `macro_formal_list` (`macro_formals` until `1.0.17`) — a clean flat `macro_formal[]` list as of `1.0.3` / schema `3` (the POST-SV-AUDIT Category-A `[$2, $3::2*]` extraction-spread; was the raw `{first, rest}` envelope at ≤ `1.0.2` / schema `2`) — or `[]` when absent; `body` is the typed `macro_body` or `[]` when absent. |
| `pp_undef` | `{keyword, name, comment, end}` | `comment` is the optional `directive_comment_tail` (inline trivia + optional line comment). |
| `pp_include` | `{keyword, path, comment, end}` | `path` is the typed `include_path`. |
| `pp_timescale` | `{keyword, unit, slash, precision, comment, end}` | `unit` / `precision` are each a time literal `{value, unit}` or a macro usage (`timescale_value`); the `/` separator is `slash` since `1.0.17` (it was consumed and not surfaced). When the whole specification is one macro usage the shape is `{keyword, macro, comment, end}`. |
| `pp_default_nettype` | `{keyword, nettype, comment, end}` | `nettype` is the typed `nettype_value`, or a macro usage (`nettype_param`). |
| `pp_celldefine` | `{keyword, comment, end}` | The `body` of `{kind: "celldefine"}` since `1.0.11`. |
| `pp_endcelldefine` | `{keyword, comment, end}` | The `body` of `{kind: "endcelldefine"}` since `1.0.11`. |

⛔ **`` `include `` must end its line** since `1.0.8` (`pp_include := … directive_comment_tail line_end`): IEEE 1800 §22.4, both editions, *"Only white space or a comment may appear on the same line as the `` `include `` compiler directive"* — through `1.0.7` `` `include "a.sv" x `` was accepted, the `x` re-read as a second, passthrough item (`SV-CORPUS-GRAD.13c.2v.4`, ledger `SVPP-0007`). Every other fixed-end directive keeps its optional `newline?`: IEEE 1800-2023 §22.2 lets *"each directive whose syntax shows a defined end to the directive … be followed by another valid language element on the same line"*, which the tree records as a following `non_directive_line` item.

### Include path / nettype / time literal

<!-- BEGIN DERIVED svpp_contract_reference.py rules: include_path nettype_value p_time_literal | prose-read-at: 39d662758d10 -->
```ebnf
include_path := quoted_string       -> {kind: "quoted", text: $1}
              | angle_path          -> {kind: "angle",  text: $1}
              | include_macro_usage -> {kind: "macro",  body: $1}
nettype_value := p_nettype_word -> {kind: "identifier", body: $1}
p_time_literal := p_unsigned_number p_time_unit
               -> {value: $1, unit: $2}
```
<!-- END DERIVED svpp_contract_reference.py -->

| Rule | Shape |
|---|---|
| `include_path` (3 kinds) | `{kind: "quoted", text}` (`` `include "f.svh"``) / `{kind: "angle", text}` (`` `include <pkg.svh>``) / `{kind: "macro", body}` (`` `include `home(myfile)`` — IEEE 1800 §22.5.1, both editions: *"The `` `include `` directive can be followed by a macro, instead of a string literal"*; `body` is `{name, arguments}`, `name` the macro's backtick-identifier envelope, `arguments` the balanced `( … )` span as one string or `[]` when absent; a directive keyword is refused there — `` `include `else ``; since `1.0.8`, `SV-CORPUS-GRAD.13c.2v.7`). |
| `nettype_value` (1 kind) | `{kind: "identifier", body}`, `body` the word's envelope: `` `default_nettype none `` reads `{kind: "identifier", body: [[" "], "none"]}`. The word is one of Syntax 22-7's eleven. (This row listed a second, bodyless kind `{kind: "none"}` until `1.0.16`; the parser builds none.) |
| `p_time_literal` | `{value, unit}` — `value` is the un-annotated number envelope; `unit` is the un-annotated unit envelope (`s`/`ms`/`us`/`ns`/`ps`/`fs`): `` `timescale 1ns / 1ps `` reads `unit: {value: [[" "], "1"], unit: [[], "ns"]}`. |

## Family: the clause-22 directives added in `1.0.8` (8 shapes)

Release `1.0.8` (`SV-CORPUS-GRAD.13c.2v.1`) derives the seven IEEE 1800 clause-22 directives the grammar had refused — measured over the SystemVerilog corpus, `` `begin_keywords `` stopped 93 files and `` `resetall `` 69 at release `1.0.7`. Each kind carries its body (the `pp_undef` precedent), so no comment is dropped at the dispatch:

<!-- BEGIN DERIVED svpp_contract_reference.py rules: pp_resetall pp_undefineall pp_unconnected_drive pp_nounconnected_drive pp_pragma pp_line pp_begin_keywords pp_end_keywords | prose-read-at: d6a032aea5c8 -->
```ebnf
pp_resetall := kw_resetall directive_comment_tail newline?
            -> {comment: $2, keyword: $1, end: $3}
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
pp_undefineall := kw_undefineall directive_comment_tail newline?
               -> {comment: $2, keyword: $1, end: $3}
pp_unconnected_drive := kw_unconnected_drive drive_param directive_comment_tail newline?
                     -> {drive: $2, comment: $3, keyword: $1, end: $4}
pp_nounconnected_drive := kw_nounconnected_drive directive_comment_tail newline?
                       -> {comment: $2, keyword: $1, end: $3}
pp_pragma := kw_pragma pragma_name pragma_expression_list? directive_comment_tail line_end
          -> {name: $2, expressions: $3, comment: $4, keyword: $1, end: $5}
pp_line := kw_line line_number line_filename line_level line_terminator
        -> {number: $2, filename: $3, level: $4, keyword: $1, end: $5}
pp_begin_keywords := kw_begin_keywords version_param directive_comment_tail newline?
                  -> {version: $2, comment: $3, keyword: $1, end: $4}
pp_end_keywords := kw_end_keywords directive_comment_tail newline?
                -> {comment: $2, keyword: $1, end: $3}
```
<!-- END DERIVED svpp_contract_reference.py -->

**Since `1.0.17` (schema `9`)** each returns `keyword` and `end` as the core directives do (`` `pragma ``'s `end` is the
string `"\n"`, because its line must end there). `pp_unconnected_drive.drive` has `token`, the word as a token.
A macro usage that stands as a `` `line `` parameter has `lead`, the white space before it.

| Rule | Clause | Shape | What it accepts — and refuses |
|---|---|---|---|
| `pp_resetall` | §22.3 | `{keyword, comment, end}` | `` `resetall `` with an optional comment |
| `pp_undefineall` | §22.5.3 (*"takes no arguments"*) | `{keyword, comment, end}` | `` `undefineall `` |
| `pp_unconnected_drive` | §22.9 | `{keyword, drive, comment, end}` | `` `unconnected_drive pull0 `` / `pull1` — `drive` is `{kind: "pull0", token}` / `{kind: "pull1", token}` (`token` since `1.0.17`); a bare directive or `pull2` is refused |
| `pp_nounconnected_drive` | §22.9 | `{keyword, comment, end}` | `` `nounconnected_drive `` |
| `pp_pragma` | §22.11, Syntax 22-8 | `{keyword, name, expressions, comment, end}` | `name` the `pragma_name` envelope; `expressions` the comma-separated `pragma_expression` list (`[]` when absent). ⛔ Nothing may follow on the line (§22.2 counts `` `pragma `` among the directives *"that include an indeterminate amount of text"*): `` `pragma p a, `` is refused |
| `pp_line` | §22.12, Syntax 22-9 | `{keyword, number, filename, level, end}` | `` `line 5 "f.sv" 0 ``. ⛔ *"only white space may appear on the same line … Comments are not allowed"*: the separators are spaces and tabs only, and a comment, a missing parameter, a level other than `0`/`1`/`2` or a number that is not a positive integer is refused |
| `pp_begin_keywords` | §22.14, Syntax 22-10 | `{keyword, version, comment, end}` | the nine `version_specifier`s of IEEE 1800-2023's list (1800-2017's eight plus `"1800-2023"`); any other text — `"VAMS-2.3"`, an unquoted spelling — is refused. The per-edition admission is the expansion stage's (`W_SVPP_KEYWORDS_VERSION_NOT_IN_EDITION`) |
| `pp_end_keywords` | §22.14 | `{keyword, comment, end}` | `` `end_keywords `` |

The `pragma` value grammar follows Syntax 22-8 exactly:

<!-- BEGIN DERIVED svpp_contract_reference.py rules: pragma_expression_list pragma_expression_next pragma_expression pragma_value | prose-read-at: 4356567f94e1 -->
```ebnf
pragma_expression_list := pragma_expression pragma_expression_next*
                       -> [$1, $2*]
pragma_expression_next := comma pragma_keyword assign pragma_value -> {kind: "keyword_value", keyword: $2, value: $4, assign: $3, comma: $1}
                        | comma pragma_keyword                     -> {kind: "keyword", keyword: $2, comma: $1}
                        | comma pragma_value                       -> {kind: "value", value: $2, comma: $1}
pragma_expression := pragma_keyword assign pragma_value -> {kind: "keyword_value", keyword: $1, value: $3, assign: $2}
                   | pragma_keyword                     -> {kind: "keyword", keyword: $1}
                   | pragma_value                       -> {kind: "value", value: $1}
pragma_value := lparen pragma_expression_list rparen -> {kind: "list", expressions: $2, open: $1, close: $3}
              | pragma_number     -> {kind: "number", text: $1}
              | quoted_string     -> {kind: "string", text: $1}
              | identifier        -> {kind: "identifier", name: $1}
```
<!-- END DERIVED svpp_contract_reference.py -->

**Since `1.0.17` (schema `9`)** the separators are fields. A `keyword_value` expression has `assign`, the `=` as a token.
An expression after the first has `comma`, the comma before it as a token (`pragma_expression_next`). A `list` value has
`open` and `close`, its parentheses as tokens. `` `pragma p a = (x, y), 5 `` reads its second expression as
`{kind: "value", comma: [[], ","], value: {kind: "number", text: [[" "], "5"]}}`.

So `` `pragma protect encoding = (enctype = "BASE64", line_length = 76), begin `` reads as `name` `protect` and two expressions: a `keyword_value` whose value is a `list` of two `keyword_value`s (a `string` and a `number`), then the bare `keyword` `begin`. `pragma_number` is A.8.7's `number` — a real (`3.5e-2`), a sized or unsized based integral number (`4'b10_1x`, `8 'sd 255`, `'hFF`) or an unsigned decimal.

## Family: conditional-compilation tree (release `1.0.9`)

The `pp_item` `"conditional"` branch carries a `body` that is the typed `pp_conditional` object, the root of the
`` `ifdef`` / `` `ifndef`` … `` `elsif`` … `` `else`` … `` `endif`` tree. Per `grammars/systemverilog_preprocessor.ebnf`
(release `1.0.9`):

<!-- BEGIN DERIVED svpp_contract_reference.py rules: pp_conditional pp_if_keyword pp_if_branch pp_elsif_branch pp_else_branch pp_endif pp_group_item | prose-read-at: 8c7b376a7ae9 -->
```ebnf
pp_conditional := pp_if_branch pp_elsif_branch* pp_else_branch? refused_conditional_end? pp_endif
               -> {if_branch: $1, elsif_branches: $2, else_branch: $3, endif: $5}
pp_if_keyword := kw_ifdef  -> {kind: "ifdef", token: $1}
               | kw_ifndef -> {kind: "ifndef", token: $1}
pp_if_branch := pp_if_keyword if_condition conditional_tail? newline? pp_group_item*
             -> {keyword: $1, macro: $2, tail: $3, items: $5, end: $4}
pp_elsif_branch := kw_elsif if_condition conditional_tail? newline? pp_group_item*
                -> {macro: $2, tail: $3, items: $5, keyword: $1, end: $4}
pp_else_branch := kw_else conditional_tail? newline? pp_group_item*
               -> {tail: $2, items: $4, keyword: $1, end: $3}
pp_endif := kw_endif conditional_tail? newline?
         -> {tail: $2, keyword: $1, end: $3}
@quantified_separator: { insert: "\n", satisfied_by: ["\n", "\r\n"] }
@branch_policy: ordered
pp_group_item := pp_item
               | pp_malformed_directive -> {kind: "malformed_directive", body: $1}
```
<!-- END DERIVED svpp_contract_reference.py -->

**Since `1.0.17` (schema `9`)** the `` `endif `` line is in the tree: `pp_conditional.endif` is `{keyword, tail, end}`.
Every branch has `end`, the end of its keyword's line; the `elsif` and `else` branches have `keyword`; and
`if_branch.keyword` gains `token` beside `kind`. A block comment that ends a keyword's line with no `//` comment after it
is in that line's `end`.

| field | holds |
|---|---|
| `if_branch.keyword` / `.macro` | the polarity (`{kind: "ifdef", token}` / `{kind: "ifndef", token}`; `token` is the word as a token, since `1.0.17`) and the CONDITION (below) |
| `elsif_branches[i].macro` | the `` `elsif `` condition — the same three forms (schema `7`: through schema `6` this was `condition: {atoms}`, a run to the line end) |
| `.tail` (if / elsif / else) | a trailing `//` comment on the directive's line (`[[" "], "// FOO"]`), or `[]`. A block comment that ends the line with no `//` comment after it is in the branch's `end` since `1.0.17` (it was in no field), and the `` `endif `` line is `pp_conditional.endif`. Any other text after the directive on its line is the group's FIRST ITEM — 1800-2023 §22.6: the block of text ends at the next `` `elsif `` / `` `else `` / `` `endif ``, and *"White space is not considered when determining termination"*. A conditional on one line (`` `ifdef A wire w; `endif ``) is one `conditional` whose `if_branch.items[0]` is the text. |
| `.end` (if / elsif / else), `.keyword` (elsif / else), `endif` | since `1.0.17`: the keyword line's end, `[[layout], "\n"]` or `[]` at the end of the file; the `` `elsif `` / `` `else `` word as a token; and the `` `endif `` line, `{keyword, tail, end}` |
| `.items` | the group: `pp_item` kinds, plus `{kind: "malformed_directive", body: {text}}` — a line inside the group that does not parse, recorded whole. An ignored group need only be lexically valid (§22.6), and whether a group is ignored is the expansion stage's to decide; the text is still lexed, so an unclosed string or comment refuses the file. At the top level the same line is refused. The conditional keywords are never recorded so. |

**The condition** (`macro`) takes one of three shapes:

| shape | when | example |
|---|---|---|
| `[[trivia], "NAME"]` — the identifier envelope | a `text_macro_identifier`, every profile | `` `ifdef DEBUG `` → `[[" "], "DEBUG"]` |
| `` {kind: "macro_usage", name: [[trivia], "`M"], arguments} `` | a macro usage, every profile (a defined macro *"can be used anywhere"*) | `` `ifdef `M `` |
| `{kind: "expression", expression: <node>}` | `( ifdef_macro_expression )`, `sv_2023` / `sv_2023_tolerant` only | `` `ifdef (A && !B) `` |

The expression `node` is `{kind: "identifier", name}`, `{kind: "not", operand, operator_token}`, `{kind: "binary", operator,
operator_token, left, right}` (`operator` one of `"&&"`, `"||"`, `"->"`, `"<->"`; `!` binds tightest, then `&&`, `||`, and `->` / `<->`
lowest, right-associative), `{kind: "group", open, expression, close}` for a parenthesized sub-expression, or a `macro_usage`.
The `expression` shape itself is `{kind: "expression", open, expression, close}`. `operator_token`, `open` and `close` are since `1.0.17`.

**Consumer walk.** Dispatch a `pp_item` on `kind == "conditional"`; read `body.if_branch.keyword.kind` and its
`macro`, dispatching the condition on its shape (an array is the identifier envelope, an object has a `kind`); recurse
`items`, handling `malformed_directive` as an opaque line; iterate `body.elsif_branches`; then `body.else_branch` (`[]`
when absent). The tree records every group — this parser does not evaluate conditions.

## Family: the 1800-2023 condition expression (`sv_2023` / `sv_2023_tolerant`)

Through schema `6` the `` `elsif `` condition was `condition_expr`, a flat 12-kind atom list running to the line end;
it is GONE in schema `7`. The condition is now one of the three shapes in the table above; the third, an
`( ifdef_macro_expression )`, derives only under the 1800-2023 profiles:

<!-- BEGIN DERIVED svpp_contract_reference.py rules: ifdef_paren_expression ifdef_implication ifdef_or ifdef_and ifdef_unary ifdef_primary implication_iff implication_if | prose-read-at: e7a5379523c5 -->
```ebnf
@profiles: ["sv_2023", "sv_2023_tolerant"]
ifdef_paren_expression := lparen ifdef_implication rparen
                       -> {kind: "expression", expression: $2, open: $1, close: $3}
@profiles: ["sv_2023", "sv_2023_tolerant"]
ifdef_implication := ifdef_or implication_iff ifdef_implication -> {kind: "binary", operator: "<->", left: $1, right: $3, operator_token: $2}
                   | ifdef_or implication_if ifdef_implication -> {kind: "binary", operator: "->", left: $1, right: $3, operator_token: $2}
                   | ifdef_or -> $1
@profiles: ["sv_2023", "sv_2023_tolerant"]
ifdef_or := ifdef_and logical_or ifdef_or -> {kind: "binary", operator: "||", left: $1, right: $3, operator_token: $2}
          | ifdef_and -> $1
@profiles: ["sv_2023", "sv_2023_tolerant"]
ifdef_and := ifdef_unary logical_and ifdef_and -> {kind: "binary", operator: "&&", left: $1, right: $3, operator_token: $2}
           | ifdef_unary -> $1
@profiles: ["sv_2023", "sv_2023_tolerant"]
ifdef_unary := bang ifdef_unary -> {kind: "not", operand: $2, operator_token: $1}
             | ifdef_primary -> $1
@profiles: ["sv_2023", "sv_2023_tolerant"]
ifdef_primary := lparen ifdef_implication rparen -> {kind: "group", expression: $2, open: $1, close: $3}
               | identifier -> {kind: "identifier", name: $1}
               | p_escaped_identifier -> {kind: "identifier", name: $1}
               | p_macro_usage -> $1
@profiles: ["sv_2023", "sv_2023_tolerant"]
implication_iff := directive_trivia /<->/
@profiles: ["sv_2023", "sv_2023_tolerant"]
implication_if := directive_trivia /->/
```
<!-- END DERIVED svpp_contract_reference.py -->

**Since `1.0.17` (schema `9`)** the operators and parentheses are fields: `open` and `close` on the parenthesized
expression and on a `group`, `operator_token` on a `binary` and on a `not` node (the operator as a token; `operator`
keeps its string). The two implication operators are two rules, `implication_iff` and `implication_if`, where one rule
returned the operator's spelling.

`` `ifdef (A && !B || C -> D) `` (the release probe, `--profile sv_2023`) gives
`{kind: "binary", operator: "->", left: {kind: "binary", operator: "||", left: {kind: "binary", operator: "&&", …}, …},
right: {kind: "identifier", name: [[" "], "D"]}}` — `!` binds tightest, then `&&`, `||`, and `->` / `<->` lowest.

## Family: macro formals + default values (7-kind atom + the balanced group)

<!-- BEGIN DERIVED svpp_contract_reference.py rules: macro_formal_list macro_formal macro_formal_next formals_open formal_default macro_default_value macro_default_atom macro_default_leaf macro_default_paren_group macro_default_group_atom macro_default_square_group macro_default_curly_group | prose-read-at: d366b451be25 -->
```ebnf
macro_formal_list := macro_formal macro_formal_next*
                  -> [$1, $2*]
macro_formal := formal_name formal_default?
             -> {name: $1, default: $2}
macro_formal_next := formal_comma formal_name formal_default?
                  -> {name: $2, default: $3, comma: $1}
formals_open := /\(/   # no leading trivia: §22.5.1, see macro_formal_list
@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]
formal_default := formal_assign macro_default_value?
macro_default_value := macro_default_atom+
                    -> {atoms: $1}
macro_default_atom := macro_default_leaf
                    | macro_default_paren_group
                    | macro_default_square_group
                    | macro_default_curly_group
                    | macro_default_stray -> {kind: "text", body: $1}
macro_default_leaf := macro_token_paste -> {kind: "token_paste", body: $1}
                    | macro_stringize   -> {kind: "stringize", body: $1}
                    | macro_reference   -> {kind: "macro_reference", body: $1}
                    | macro_default_text -> {kind: "text",  body: $1}
                    | question          -> {kind: "question", body: $1}
                    | colon             -> {kind: "colon", body: $1}
macro_default_paren_group := lparen macro_default_group_atom* rparen
                          -> {kind: "paren_group", open: $1, atoms: $2, close: $3}
macro_default_group_atom := macro_default_atom -> $1
                         | comma -> {kind: "comma", body: $1}
macro_default_square_group := macro_default_square_open macro_default_in_square* macro_default_square_close
                           -> {kind: "square_group", open: $1, atoms: $2, close: $3}
macro_default_curly_group := macro_default_curly_open macro_default_in_curly* macro_default_curly_close
                          -> {kind: "curly_group", open: $1, atoms: $2, close: $3}
```
<!-- END DERIVED svpp_contract_reference.py -->

**Since `1.0.17` (schema `9`)** the list's rule is `macro_formal_list`: the same flat list, in which a formal after the
first also has `comma`, the comma before it as a token (`macro_formal_next`). The parentheses are fields of the
`` `define ``: `formals_open` and `formals_close`.

| Rule | Shape | Notes |
|---|---|---|
| `macro_formal_list` (`macro_formals` until `1.0.17`) | `[macro_formal, …]` | A **clean flat list** of typed `macro_formal` objects, in source order — `[$1, $2*]` since `1.0.17`, when the parentheses became fields of the `` `define `` (through `1.0.16` the canonical `[$2, $3::2*]` extraction-spread (`object_properties` idiom)), `annotation_type: "return_array"`. At ≤ release `1.0.2` / schema `2` this was the raw `{first, rest}` separator envelope — a Category-A raw-envelope misuse corrected in `1.0.3` / schema `3` (POST-SV-AUDIT.2.1, `PGEN-POST-SV-AUDIT-0002`). See [Walking the AST](walking-the-ast.md#iterating-the-macro_formals-list) and [Schema Versioning](schema-versioning.md). ⛔ **`formals_open` skips nothing** (since `1.0.8`, ledger `SVPP-0008`): IEEE 1800-2017 §22.5.1 *"The left parenthesis shall follow the text macro name immediately, with no space in between"*. So `` `define M(x) y `` is function-like (`formals: [x]`), and `` `define M (x) y `` is OBJECT-like — `formals: []`, the body fragments `lparen`, `text "x"`, `rparen`, `text " y"`. Through `1.0.7` both read as function-like. |
| `macro_formal` | `{name, default}`, and `{comma, name, default}` for a formal after the first (`macro_formal_next`, since `1.0.17`) | `name` is the name envelope. `comma` is the comma before the formal, as a token. `default` is `[]` when there is no `= <default>`; otherwise it is the two-element list of the `=` token and the typed `macro_default_value`, `[[[" "], "="], {atoms: […]}]`, with `[]` in the value's place for an empty default (`a =`). |
| `macro_default_value` | `{atoms}` | `atoms` is the recursive-envelope `macro_default_atom+` array. |
| `macro_default_atom` (6 leaf kinds + 3 groups) | `{kind, body}` for `"token_paste"`, `"stringize"`, `"macro_reference"`, `"text"`, `"question"`, `"colon"` and, inside a `paren_group`, `"comma"`; `{kind, open, atoms, close}` for the three matched pairs `"paren_group"`, `"square_group"`, `"curly_group"`. §22.5.1: a comma or `)` inside a matched pair or an escaped identifier is the default's own, so `` `define P(p, a = x[)], b = \y) ) p a b `` has three formals. Inside `[ ]` or `{ }` a comma is a character (`"text"`), and so is a closer of another kind. A parenthesis there opens a nested `"paren_group"` since `1.0.19` (schema `10`; through `1.0.18` the two parentheses were `"text"` atoms). A closing bracket or brace that no pair opened is a character. An opener that nothing closes (a bracket, a brace, a quote, a comment opener) keeps the default open: `` `define T(a = [) a `` is refused since `1.0.19`, where it had one formal (ledger `SVPP-0036`). Release `1.0.11`; ledger `SVPP-0020`. |

⭐ **Release `1.0.9`** (ledger `SVPP-0013`): a `(` right after the name ALWAYS opens the list — a list that does not
parse makes the define malformed, never object-like (through `1.0.8` it fell back to an object-like define whose text
began `(`: UVM-core's `` `define uvm_declare_type_alias(TYPE,NAME,SFX=) `` among 15 corpus files). The list's layout is
white space ONLY — a comment between formals is refused (§22.5.1: *"separated by commas and optionally white space"*) —
and a newline is white space under `sv_2017` / `verilog_2005`, not under `sv_2023` (§22.2's one-line rule). An EMPTY
default (`b=)`) is a default with no atoms; a default of any kind is IEEE 1800 only.

## Family: macro body (13-kind fragment)

<!-- BEGIN DERIVED svpp_contract_reference.py rules: macro_body macro_body_fragment macro_fragment_text | prose-read-at: ab5c3095ad22 -->
```ebnf
macro_body := macro_body_element+
           -> {fragments: [$1**]}
macro_body_fragment := macro_trivia macro_fragment_text -> {kind: $2.kind, body: [$1, $2.text]}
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
<!-- END DERIVED svpp_contract_reference.py -->

| Rule | Shape | Notes |
|---|---|---|
| `macro_body` | `{fragments}` | `fragments` is the recursive-envelope `macro_body_fragment+` array (the macro replacement text, tokenized). |
| `macro_body_fragment` (13 kinds; 12 through `1.0.20`) | `{kind, body}` for every kind since `1.0.11` (since `1.0.15` the rule reads the layout once and `macro_fragment_text` holds one alternative per fragment text; the values are unchanged), `body` being `[trivia, spelling]`: the spaces, tabs and block comments before the fragment and its own text, so a join re-emits the macro text (for `"line_continuation"` the spelling is the backslash-newline). Through `1.0.10` nine kinds carried no body and the trivia before them was lost (2,014 of the corpus's 5,385 defines). The macro-body atom set adds `"comma"`, `"line_continuation"` and `"escaped_quote"` (vs the 8-kind `macro_default_atom`) but, like the default-atom set, has no `"logical_or"` / `"logical_and"` / `"bang"`. |

The `"token_paste"` fragment is the SystemVerilog ``` `` ``` paste operator; `"stringize"` is the `` `" `` stringize operator; `"escaped_quote"` is `` `\`" `` (§22.5.1: *"The `` `define `` macro text can also include `` `" ``, `` `\`" ``, and ``` `` ```"*; `1.0.8`). A `"text"` fragment's second element is the run of literal replacement characters, as one string.

⭐ **Three changes in `1.0.8` a consumer of the fragments sees** (schema `5` → `6`):

- **`"line_continuation"`** — a backslash immediately before the newline continues the macro text on the next line (§22.5.1). Through `1.0.7` the body ENDED at the first newline: `` `define M(a) a + \ `` + `  b` gave the text `"a + \"` and a separate `non_directive_line` item for `  b` (ledger `SVPP-0006`). Now the fragments run `text "a + "`, `line_continuation`, `text "b"`, and no stray item follows. A backslash followed by white space is not a continuation.
- **A plain string literal is ONE text atom** — §22.5.1 *"Macro substitution and argument substitution shall not occur within string literals"*: `$display("got `%b`, (%0d)", v)` keeps `"got `%b`, (%0d)"` whole, where the run used to stop at the backtick (refusing the define) or split at `(`, `,`, `:`. `` `define BACKTICK "`" `` no longer reads its `` `" `` as a stringize marker.
- **A `//` comment is ONE text atom**, up to — not including — a continuation backslash (IEEE 1800-2023: *"If a one-line comment is followed by a backslash and newline character, the comment ends before the backslash and the macro text continues on the next line"*).

⭐ **Release `1.0.9`** (schema `6` → `7`): a DIRECTIVE inside macro text — `` `define X `ifdef A 1 `endif `` — is a
`` {kind: "directive", body: [[trivia], "`ifdef"]} `` fragment, processed where the macro is used (1800-2023: *"Any compiler
directives appearing within the macro text shall be ignored until the macro is used"*); through `1.0.8` it was a
`macro_reference` named `` `ifndef `` (23 corpus files' trees move, OpenTitan's `prim_assert_standard_macros.svh` among
them). The fragments' leading layout is macro text's own: a block comment there crosses a line only where each newline
is backslash-preceded under `sv_2017` / `verilog_2005`, anywhere under `sv_2023` (BlackParrot's
`bp_common_core_if.svh` continues its comments so). A define ends at its line end, never mid-line, and the
punctuation fragments are regex terminals — through `1.0.8` their default layout skip let a body run on into a next
line opening with `(` (`SVPP-0014`). `` `" ``, `` `\`" `` and ``` `` ``` are IEEE 1800 only.

## Family: passthrough text (release `1.0.9`)

<!-- BEGIN DERIVED svpp_contract_reference.py rules: pp_non_directive_line non_directive_text text_run text_lexeme text_run_end pp_blank_line | prose-read-at: a361633a3bf9 -->
```ebnf
pp_non_directive_line := !directive_keyword non_directive_text text_run_end
                      -> {text: $2, end: $3}
non_directive_text := inline_trivia text_run
text_run := text_run_head text_lexeme* -> $text
text_lexeme := text_block_comment
             | text_triple_string
             | text_line_comment
             | text_quoted
             | text_escaped_identifier
             | text_macro_usage
             | text_chars
             | text_slash
text_run_end := newline -> $text
              | &mid_line_directive -> $text
              | end_of_input -> $text
pp_blank_line := blank_line_text
              -> {kind: "blank", text: $1}
```
<!-- END DERIVED svpp_contract_reference.py -->

| Rule | Shape | Notes |
|---|---|---|
| `pp_non_directive_line` | `{text, end}` | `end` is the run's terminator as a string: the newline, or empty before a mid-line directive and at the end of the file (`1.0.11`). The text is not a directive, LEXED: a block comment (it may span lines), a line comment, a string (one line, or continued by a backslash-newline, §5.9), a triple-quoted string (`sv_2023`, `sv_2023_tolerant`), an escaped identifier (A.9.3; the empty one included), a text macro usage, other characters. A directive word inside a comment or string is text; an unclosed string or comment refuses the file. The two string forms are read by the edition (`text_quoted`, since `1.0.20`): under the 2023 profiles, where three quotation marks stand they open a triple-quoted string and are never an empty string followed by a quotation mark, so `x = """3";` refuses the file; under `verilog_2005` and `sv_2017` the same text is an empty string and the string `"3"`. The item ends at a line end, at the end of input, or before a directive that may stand mid-line — so `` assign a = `ifdef X 1 `else 0 `endif ; `` is a `non_directive_line` (`"assign a = "`), a `conditional`, and another `non_directive_line` (`" ;"`). `` `include `` and `` `line `` own their line. `text` is still ONE string (`$text`), as the `1.0.8` line was. |
| `pp_blank_line` | `{kind: "blank", text}` | A line of layout only, `text` its bytes; the body of `{kind: "blank_line"}` at the `pp_item` dispatch. Since `1.0.11` it also takes the white space and comments after the file's last item, with no newline (`pp_unterminated_layout`), so what the file accepts is what the items tile. |
| `pp_group_item` → `malformed_directive` | `{kind: "malformed_directive", body: {text}}` | Inside a conditional group only: a line that does not parse, recorded whole (§22.6; see the conditional family above). |

## Family: refusals (release `1.0.12`, citations `1.0.13`)

These rules build no tree. They name the clause a refused input breaks, and only when a consumer asks, in a second pass over the same bytes. The first pass never enters them, so they cannot change what the parser accepts ([`@refusal`](../../book/src/annotation-system.md), in the platform book's annotation chapter).

Two rules place them: `refused_top_level` is tried where the file's items stopped (`pp_item* refused_top_level?`), and `refused_conditional_end` where a conditional's `` `endif `` was due. The first rule to match is the answer.

| `code` | The input | The clause in IEEE 1800 | Under `verilog_2005`, IEEE 1364-2005 |
|---|---|---|---|
| `directive_no_arguments` | `` `timescale `` and nothing else on the line (`sv_2023`, `sv_2023_tolerant`) | 1800-2023 §22.2, a directive is on one line | not live |
| `parenthesized_condition` | `` `ifdef (A) `` (`sv_2017`, `verilog_2005`) | the parenthesized condition is 1800-2023's Syntax 22-5 | §19.4 Syntax 19-5 |
| `conditional_orphan` | `` `else ``, `` `elsif `` or `` `endif `` with nothing open | Syntax 22-5 | §19.4 Syntax 19-5 |
| `condition_malformed` | `` `ifdef 9 `` | Syntax 22-5 | §19.4 Syntax 19-5 |
| `define_list_unclosed` | a formal list crossing a line (`sv_2023`; `sv_2023_tolerant` when the list does not derive) | 1800-2023 §22.2 and §22.5.1 | not live |
| `define_malformed` | `` `define 9 `` | §22.5.1 | §19.3.1 |
| `undef_malformed` | `` `undef 9 `` | §22.5.2 Syntax 22-4 | §19.3.2 Syntax 19-4 |
| `include_trailing_text` | `` `include "a.svh" x `` | §22.4, only white space or a comment on the line | §19.5 |
| `include_malformed` | `` `include a.svh `` | §22.4 | §19.5 Syntax 19-6 (the quoted form alone) |
| `include_mid_line` | `` x `include "a.svh" `` | §22.4 | §19.5 |
| `timescale_malformed` | `` `timescale frump `` | §22.7 Syntax 22-6 | §19.8 Syntax 19-8 |
| `default_nettype_malformed` | `` `default_nettype invalid `` | §22.8 Syntax 22-7 | §19.2 Syntax 19-1 |
| `unconnected_drive_malformed` | `` `unconnected_drive pull2 `` | §22.9 | §19.9 |
| `pragma_malformed` | `` `pragma `` with no name | §22.11 Syntax 22-8 | §19.10 Syntax 19-9 |
| `line_malformed` | `` `line 1 "f" 3 `` | §22.12 Syntax 22-9 | §19.7 Syntax 19-7 |
| `line_mid_line` | `` x `line 1 "f" 0 `` | §22.12 | §19.7 |
| `begin_keywords_unknown_specifier` | `` `begin_keywords "VAMS-2.3" `` | §22.14, an unrecognized specifier is an error | §19.11 |
| `begin_keywords_edition` | `` `begin_keywords "1800-2023" `` under `sv_2017` | that edition's Syntax 22-10 | §19.11 Syntax 19-10 |
| `begin_keywords_malformed` | `` `begin_keywords 1800 `` | §22.14 Syntax 22-10 | §19.11 Syntax 19-10 |
| `string_unterminated` | a string left open on its line, or continued past a backslash and never closed | §5.9, and §22.6 inside a conditional | §3.6, and §19.4 inside a conditional |
| `block_comment_unterminated` | a block comment reaching the end of the file | §5.4 | §3.3 |
| `triple_string_unterminated` | a triple-quoted string reaching the end of the file (`sv_2023`, `sv_2023_tolerant`) | 1800-2023 §5.9 Syntax 5-3 | not live |
| `backtick_outside_macro` | a backtick that opens no directive or usage | §22.2 and §22.5.1 | clause 19 |
| `lone_carriage_return` | a carriage return with no newline after it | this grammar's line end | this grammar's line end |
| `conditional_unterminated` | the file ends where `` `endif `` was due | Syntax 22-5 | §19.4 Syntax 19-5 |
| `conditional_second_else` | a second `` `else `` | Syntax 22-5 | §19.4 Syntax 19-5 |
| `elsif_malformed` | an `` `elsif `` after the `` `else ``, or one whose condition does not derive | Syntax 22-5 | §19.4 Syntax 19-5 |
| `conditional_end_expected` | any other line where the conditional's end was due | Syntax 22-5 | §19.4 Syntax 19-5 |
| `line_not_derived` | any other top-level line that derives no item; today, a string that continues past a backslash and never closes (`x "a\` then `b`), a known gap below | clause 22 | clause 19 |

The last two rules are the catch-alls: a more specific rule that matched first is the answer.

**`line_not_derived` is the guard.** It answers when no named rule does. Since `1.0.14` no row of the corpus's four profiles reads it, and it stays so a line nothing names is still refused.

A clause states the rule of every standard it is live under, because the second pass answers the same whichever edition asked, so a reader under `verilog_2005` reads 1364-2005's section beside 1800's. `not live` means the rule is gated away from that profile. What a clause says about a standard is checked against the standard's text in this repository (`refusal_citations`, since `1.0.13`): the section is a heading of it, the syntax box belongs to that section, a quoted sentence is in it.

A directive with a defined end has no malformed form of its own: `` `celldefine x `` is the directive and then the text `x`, which is accepted.

## Atom-set summary

| Rule | Branches |
|---|---|
| `macro_body_fragment` | 13 — `line_continuation`, `token_paste`, `stringize`, `triple_stringize` (1800-2023 profiles, since `1.0.21`), `escaped_quote`, `directive`, `macro_reference`, `text`, `lparen`, `rparen`, `comma`, `question`, `colon` |
| `macro_default_atom` | 6 leaf kinds + the matched pairs `paren_group`, `square_group`, `curly_group` |

(`condition_atom`, the third atom family through schema `6`, is gone: the `` `elsif `` condition is an identifier, a
macro usage or a 2023 expression.)

## Total surface and the machine-checkable source

The full typed surface as of contract `1.0.24` is **184 return annotations across 93 distinct rules** — **140 `annotation_type: "return_object"` + 39 `return_scalar` + 5 `return_array`**. `1.0.24` adds none. `1.0.23` added three, each the `-> $text` of an escaped name read in pieces (`macro_escaped_name_text`, and a second alternative of `macro_reference_escaped_text`): the same string in the same place. `1.0.22` adds none: its ten new rules (`macro_text_backslash`, `macro_text_string_continued` and eight beside them) are pieces of a text run and carry no annotation. `1.0.21` adds the macro string's rules, which build the fragment objects `macro_body_fragment` builds and lay them into the same list, and the `triple_stringize` alternative. Before it (140 on 79 rules): `1.0.20` adds none: its new rules are lexemes inside text the tree already held as one string. `1.0.19` adds one `-> $text`, on `macro_usage_arguments_line`. Before it: `1.0.18` adds two `-> $text`, on the two rules of a default value's text, which return the string they returned as patterns; `1.0.17` held 137 across 76 (110 + 24 + 3). `1.0.17` names the positions the tree dropped (three rules gone, five new); `1.0.16` held 135 across 76 (105 + 27 + 3), having added one, the `$text` of an escaped macro name before a formal list (`macro_escaped_formals_name_text`); `1.0.15` held 134 across 75 (105 + 26 + 3). It was 126 across 69 (101 + 22 + 3) from `1.0.12` through `1.0.14`; `1.0.15` moves no value and regroups the annotations: `pp_item` holds 3 where it held 18 and `pp_directive` holds the 16 directive kinds, `macro_body_fragment` holds 1 where it held 12 and `macro_fragment_text` holds 14, and the four fragment texts that are rules of their own (`macro_token_paste_text`, `macro_stringize_text`, `macro_escaped_quote_text`, `macro_reference_escaped_text`) are `$text` scalars. The detail below is the surface as `1.0.12` counted it (the arrays are `macro_formals`, `pragma_expression_list` since `1.0.8`, and `macro_simple_name` since `1.0.9` — its `[$1, $3]` rebuilds the name envelope around the lookahead that refuses a directive's name; the 21 scalars are `$text` / passthrough results: `text_run`, `group_lexical_line`, `macro_text_run_line`, `macro_text_run_2023`, `macro_usage_arguments`, `pragma_value_list`, `macro_default_group_atom`, the five `ifdef_*` levels, `implication_op`'s two, and since `1.0.11` `blank_line_text`'s two, `text_run_end`'s three and `define_end`'s two). The history: 64 / 27 at SVPP-Slice-1, 66 / 28 after `1.0.2`'s `pp_if_keyword`, 67 / 29 at `1.0.5`, 68 / 31 at `1.0.7`, **+32 / +15 at `1.0.8`** — the eight new `pp_item` branches, the eight directive rules and their `pull_drive` / `pragma_*` value grammar, `include_macro_usage`, and the two new `macro_body_fragment` kinds — and **+12 / +14 at `1.0.9`** (19 rules added — the group fallback, the text run, the 2023 expression, the parameter macro usages, the escaped-formals define, `macro_simple_name` — and 5 removed: `condition_expr` / `condition_atom` / `condition_text`, `pull_drive`, `time_literal`). This chapter is a curated grouping; the authoritative, machine-checkable enumeration of every `(rule, branch_index, annotation_type, normalized_text)` tuple is:

- `generated/systemverilog_preprocessor_return_annotations.json` — the live return-annotation inventory (`version: 1`, `grammar: "systemverilog_preprocessor"`, `annotation_count: 184`; this line read `125` from `1.0.11` until `1.0.16` corrected it).
- `rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json` — the embedded inventory used by the AST shape-contract regression lock (`declared_annotation_inventory.annotations`, 184 entries; identical tuples — the contract-embedded copy omits only the cosmetic `raw_text` field; this line read `112 entries` and `thirteen samples` until `1.0.16` corrected it), beside 30 samples whose JSON-pointer claims pin the trees `1.0.8` changed or added.

If this chapter and either artifact disagree, the artifact wins — and the integration contract `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md` wins over both.

## How to follow per-slice changes

Each shape-affecting slice after SVPP-Slice-1 gets a row in [Schema Versioning](schema-versioning.md) and a Highlights section in `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md`. The [Changelog Index](changelog-index.md) ties them together.
