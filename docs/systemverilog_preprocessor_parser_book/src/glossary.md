# Glossary

Terms used throughout this book. Where a term has a normative definition, the integration contract `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md` is authoritative; this glossary paraphrases it for quick lookup.

## AST envelope

The JSON tree returned by the sv_preprocessor AST-dump entry points. It is the `root` field of the `AstDumpPayload` carried by `NamedGrammarAstDumpOutcome` / `GrammarAstDumpOutcome`. Every parse roots at the single typed object `{type: "systemverilog_preprocessor_file", items: [ <pp_item> … ]}`. See [AST Envelope Structure](ast-envelope.md).

## AST shape contract manifest

The file `rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json` (`version: 1`, `grammar: "systemverilog_preprocessor"`). It records the per-rule expected JSON shape for each sample — thirteen since `1.0.8`: the six earlier ones (`single_define`, `conditional`, `macro_with_formals`, `macro_body_comment_backtick`, `condition_comment_special_char`, `macro_default_on_last_formal`) and seven whose JSON-pointer claims pin the trees `1.0.8` added or corrected (`clause22_directives`, `pragma_expression_forms`, `macro_usage_line`, `define_continuation`, `define_space_before_parenthesis_is_object_like`, `macro_text_escaped_quote_and_string`, `include_macro_path`) — and embeds the declared-annotation inventory: **100 annotation entries across 46 distinct rules** as of contract `1.0.8` / schema `6`. It is the regression lock `ast_shape_contract_gate` runs.

## Conditional-compilation tree

The recursive `` `ifdef`` / `` `ifndef`` / `` `elsif`` / `` `else`` / `` `endif`` chain, modelled by typed rules: `pp_conditional` (`{if_branch, elsif_branches, else_branch}` — the terminating `pp_endif` is matched but not surfaced), `pp_if_branch` (`{keyword, macro, tail, items}`), `pp_elsif_branch` (`{condition, items}`), `pp_else_branch` (`{tail, items}`), `pp_endif` (`{tail}`), plus the 2-branch `pp_if_keyword` polarity dispatch rule (`{kind: "ifdef"}` / `{kind: "ifndef"}`) the `1.0.2` `SVPP-0001` fix added. Each branch's `items` is itself a `pp_item*` array, so a `pp_conditional` can nest inside any branch. `pp_if_branch.keyword` is now the typed `pp_if_keyword` polarity object `{kind: "ifdef"|"ifndef"}` — read the polarity from `if_branch.keyword.kind` (was the malformed `<invalid_sequence_access>` object at `1.0.1` / schema `1`, the `SVPP-0001` defect; see below). See [Top-Level Rules](rules-top-level.md) and the [Conditional Compilation](examples-conditional.md) worked example.

## Declared-annotation inventory

The machine-checkable enumeration of every typed-shape annotation the sv_preprocessor grammar emits: `generated/systemverilog_preprocessor_return_annotations.json` (`version: 1`, `grammar: "systemverilog_preprocessor"`, `annotation_count: 189`). It is the live source of truth for the typed surface and is mirrored content-for-content by the embedded inventory in `rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json` (189 entries). **137** entries are `annotation_type: "return_object"`, **46** `return_scalar` and **6** `return_array`, over 96 distinct rules. A scalar is a rule that returns its matched text (`text_run -> $text`, `macro_usage_arguments -> $text`) or passes one element through (`macro_default_group_atom -> $1`); the six arrays are `macro_formal_list`, `macro_simple_name`, `pragma_expression_list`, the two macro strings' regions (`macro_string_region`, `macro_triple_string_region`, since `1.0.21`) and `macro_string_continuation` (since `1.0.25`), whose fragments the regions spread into one list.

## {first, rest} list convention (macro_formals — historical, removed in 1.0.3)

The raw separated-list carrier `{first: <head element>, rest: <raw [[separator, element], …] iteration>}`. In the sv_preprocessor grammar this was used in **exactly one** rule — `macro_formals` (`lparen macro_formal (comma macro_formal)* rparen -> {first: $2, rest: $3}`) — at ≤ release `1.0.2` / schema `2`. It was a Category-A raw-envelope misuse: the `comma` separator carried no payload, yet a consumer had to walk past `rest[i][1]` to reach each `macro_formal`. **Corrected in `1.0.3` / schema `3`** (POST-SV-AUDIT.2.1, `PGEN-POST-SV-AUDIT-0002`): `macro_formals` was flattened to the clean `[$2, $3::2*]` extraction-spread, so `pp_define.formals` is now a **flat `macro_formal[]` array** (the `return_array` glossary term), mirroring the SystemVerilog grammar's slice-58 list flatten. The other token/atom lists (`condition_expr.atoms`, `macro_default_value.atoms`, `macro_body.fragments`) were always plain `x+` arrays, never `{first, rest}`. This term is retained only for consumers reading code vendored against ≤ `1.0.2`; the current shape is documented under [Walking the AST](walking-the-ast.md#iterating-the-macro_formal_list-list) and the schema-`3` row of [Changelog Index](changelog-index.md) / [Schema Versioning](schema-versioning.md).

## `<invalid_sequence_access>` (SVPP-0001 — resolved defect)

The literal sentinel string PGEN's emit-time machinery substitutes when a bare positional `$N` reference resolves to an **inline alternation group**. In sv_preprocessor this affected exactly one field — `pp_if_branch.keyword` — and is **resolved as of parser release `1.0.2` / schema `2`** (`SVPP-0001`). *Historical (release `1.0.1`, schema `1`):* for `` `ifdef`` / `` `ifndef`` conditional input, `items[].body.if_branch.keyword` was a malformed nested object containing three `"<invalid_sequence_access>"` strings instead of the keyword token, because `pp_if_branch := (kw_ifdef | kw_ifndef) macro_name … -> {keyword: $1, …}` bound `$1` to the inline `(kw_ifdef | kw_ifndef)` group — the same emit-time defect class fixed for `rtl_const_expr` in RTL-CE-Slice-2 and tracked for `rtl_frontend` / `vhdl` `binop_chain`. The `` `define`` / non-conditional surface was always unaffected. **Fix:** the inline alternation is lifted into the named rule `pp_if_keyword := kw_ifdef -> {kind: "ifdef"} | kw_ifndef -> {kind: "ifndef"}` (the proven RTL-CE-Slice-2 / `systemverilog.ebnf` idiom); `pp_if_branch`'s bare `keyword: $1` now binds the clean named rule, so `if_branch.keyword` is the typed polarity object `{kind: "ifdef"}` / `{kind: "ifndef"}` with no `<invalid_sequence_access>` anywhere. **Current consumer guidance:** read the conditional polarity from `if_branch.keyword.kind` and the guard macro from `if_branch.macro`. Status `Released`; the schema-`1`→`2` transition is shown with the pre-fix history kept honestly in [Conditional Compilation](examples-conditional.md); recorded in `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md` § "Resolved Defects — `SVPP-0001`" and `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` (`SVPP-0001`).

## macro_body_fragment (13 kinds)

The `kind`-tagged dispatch for the tokenized `` `define`` replacement text (`macro_body := macro_body_element+ -> {fragments: [$1**]}`, one flat list; an element is a fragment or a [macro string](#macro-string), whose fragments lie in the same list). The **13** kinds (12 through `1.0.20`; `triple_stringize`, the 2023 edition's `` `""" ``, since `1.0.21`) are `line_continuation`, `token_paste`, `stringize`, `triple_stringize`, `escaped_quote`, `directive`, `macro_reference`, `text`, `lparen`, `rparen`, `comma`, `question`, `colon`, each `{kind, body}` since `1.0.11`, `body` being `[trivia, spelling]` (9 through `1.0.7`; `line_continuation` and `escaped_quote` since `1.0.8`; `directive` since `1.0.9` — a directive inside macro text, through `1.0.8` a `macro_reference`). `"macro_reference"` and `"text"` carry a `body`; the rest are bare `{kind}` atoms. `"token_paste"` is the SystemVerilog ``` `` ``` operator, `"stringize"` the `` `" `` operator, `"escaped_quote"` the `` `\`" `` escape. A `"text"` fragment keeps a plain string literal and a `//` comment whole (since `1.0.8`). See [Top-Level Rules](rules-top-level.md#family-macro-body-13-kind-fragment).

## macro_default_atom (7 kinds + the balanced group)

The `kind`-tagged dispatch for a macro formal's default value (`macro_default_value := macro_default_atom+ -> {atoms: $1}`). Seven kinds — `token_paste`, `stringize`, `macro_reference` (`{kind, body}`), `text` (`{kind, body}`), `question`, `colon` — plus the balanced `{kind: "paren_group", atoms}` (since `1.0.7`, `SVPP-0004`), inside which, and only there, a comma surfaces as `{kind: "comma"}`. A `"text"` atom keeps a string literal whole since `1.0.8`, so a quoted comma (`a="x,y"`) no longer ends the default.

## condition_atom (12 kinds — removed in 1.0.9)

Through schema `6`, the `` `elsif `` condition was a flat 12-kind token list (`condition_expr := condition_atom+ -> {atoms: $1}`) running to the line end — which swallowed code written after the condition (ledger `SVPP-0012`). REMOVED in release `1.0.9` (schema `7`): an `` `elsif `` takes the `` `ifdef `` condition, `{macro, tail, items}` — an identifier, a macro usage, or under `sv_2023` an `( ifdef_macro_expression )` tree. See [Top-Level Rules](rules-top-level.md).

## parseability_probe

The CLI wrapper around `pgen::embedding_api` used for terminal-side verification, AST inspection, and bug-report reproducers. Sub-commands include `--parse`, `--parse-dump-ast`, and `--parse-dump-ast-pretty`. For sv_preprocessor the parser is on-demand-only, so the probe must be built with the generated backend before use (see [Build Recipe](build-recipe.md)). The full flag set, exit codes, and registered grammars are in the [`parseability_probe` CLI Reference](../../reference/PARSEABILITY_PROBE.md).

## Clause-22 directive

A compiler directive of IEEE 1800 clause 22 — the twenty keywords §22.1 lists, minus `` `__FILE__ `` / `` `__LINE__ ``, which §22.13 makes predefined text MACROS. Since `1.0.8` every one has a production (`SV-CORPUS-GRAD.13c.2v.1`). The grammar's `directive_keyword` rule lists them, and a negative lookahead over it is what keeps a malformed directive from re-reading as a macro-usage line.

## Macro-usage line

A source line that OPENS with a text macro usage — `` `uvm_object_utils(my_comp) ``, `` `ASSERT(name, prop) ``, `` `__LINE__ `` (IEEE 1800 §22.5.1 Syntax 22-3). It is a `non_directive_line`: this parser records directive structure and passes source text through; expanding the usage is the expansion stage's job. Refused through `1.0.7` — 4,182 of the 16,336 SystemVerilog corpus files stopped at one (`SV-CORPUS-GRAD.13c.2v.2`).

## Line continuation

A backslash immediately before the newline inside `` `define `` macro text: the text continues on the next line (§22.5.1). It surfaces as a bare `{kind: "line_continuation"}` fragment between the two lines' fragments. Through `1.0.7` the body ended at the first newline (`SVPP-0006`). A backslash followed by white space is NOT a continuation. Since `1.0.22` the rule holds wherever the backslash stands: after another backslash (`a \\` at a line's end is one backslash of text and a continuation; through `1.0.21` the define ended there) and after a `//` comment's text. Inside a string literal the backslash and the line end are characters of the one `text` fragment that holds the string (ledger `SVPP-0049`, `SVPP-0050`).

## Corpus census (this parser over the SystemVerilog corpus)

`docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/census.py`: the GENERATED parser inside the release `parseability_probe`, run over every file the SystemVerilog lanes read, each rejection classed by the backtick word that opens the line where the parse stopped and joined to a written disposition (`residual_dispositions.tsv`); `--before BIN` adds transitions and AST identity against another binary; `--bank` runs the clause-22 reproducer bank. See [Status and Distance](status-and-distance.md#the-systemverilog-corpus-read-by-this-parser-2026-10-17).

## Over-acceptance

A file the parser ACCEPTS that its requirement refuses — the opposite of a rejection, and invisible to a census that reads only
rejections, because an accepted file never reaches the disposition table. Two were found in release `1.0.8` this way (ledger
`SVPP-0010`, `SVPP-0011`; see [Status and Distance](status-and-distance.md#wrong-verdicts-the-census-of-refusals-could-not-see-found-2026-10-18-fixed-in-release-109)).
Measuring it needs an answer key that says which files must be refused: the next release joins the SystemVerilog answer key's
`must_reject` and `deferred:svpp_owned` rows to this parser's verdict.

## Parser release version

The parser library's release identity, currently `1.0.30`. Bumped on every functional change to the parser, including bug fixes, performance work, and grammar changes. It moves independently of the schema version: a release can carry the same schema version as the previous one (no shape change) or a bumped one (shape changed) — the `1.0.2` `SVPP-0001` fix carries schema `2`, the `1.0.3` POST-SV-AUDIT `macro_formals` Category-A fix carries schema `3`, `1.0.5` (`condition_text -> $text`) carries schema `4`, the `1.0.6` `SVPP-0003` acceptance fix keeps schema `4`, the `1.0.7` `SVPP-0004` macro-default correction carries schema `5`, `1.0.8` (every IEEE 1800 clause-22 directive) carries schema `6`, `1.0.9` (per-edition profiles, lexed passthrough text) carries schema `7`, and `1.0.10` (the tolerated multi-line formal list under `sv_2023_tolerant`) keeps schema `7`. Recorded in `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md` § "Contract Identity". See [Schema Versioning](schema-versioning.md).

## pp_item dispatch

The primary top-level dispatcher of the sv_preprocessor AST. `pp_item` is an **18-branch** `kind`-tagged shape — `"define"`, `"undef"`, `"include"`, `"timescale"`, `"default_nettype"`, `"celldefine"`, `"endcelldefine"`, `"resetall"`, `"undefineall"`, `"unconnected_drive"`, `"nounconnected_drive"`, `"pragma"`, `"line"`, `"begin_keywords"`, `"end_keywords"`, `"conditional"`, `"non_directive_line"`, `"blank_line"` (10 through `1.0.7`) — each carrying a `body` since `1.0.11` (the `"celldefine"`, `"endcelldefine"` and `"blank_line"` branches had none through `1.0.10`). Every parse roots at `{type: "systemverilog_preprocessor_file", items}`. Dispatch on `kind`; the branch indices shifted in `1.0.8`. See [Top-Level Rules](rules-top-level.md#pp_item-dispatch).

## Profile

A named EDITION reading of the grammar (`@profiles` gates). Since release `1.0.9` the family has the SystemVerilog
family's four: `sv_2017` (IEEE 1800-2017, **the default** — `@default_profile`), `sv_2023` (IEEE 1800-2023),
`sv_2023_tolerant` (as `sv_2023` for every directive) and `verilog_2005` (IEEE 1364-2005), with the aliases `2017`,
`2023`, `1364-2005`, `ieee1800-2017`, … Pass one with `parseability_probe --parse systemverilog_preprocessor FILE
--profile sv_2023`, or `set_grammar_profile(Some("sv_2023"))` on the generated parser; `None` restores the default. The
entry rule is `systemverilog_preprocessor_file` under every profile. See [Editions and Profiles](profiles.md). (Through
`1.0.8` the family had one profile, `default`, with no edition axis.)

## Edition contrast

A form two editions read differently — `` `ifdef (A) `` derives under `sv_2023` and is refused under `sv_2017`; a
`` `timescale `` written over two lines is the reverse. The census marks such a refusal `edition_contrast:<profile>`
(the profile under which the file derives). Every contrast is a bank case under each profile it splits.

## Line discipline

Whether a directive's tokens may be separated by NEWLINES. IEEE 1800-2023 §22.2: *"Unless specified below as supporting
multiple lines, compiler directives shall be all on one line"* — only the macro text and a conditional's block of text
are so specified. IEEE 1364-2005 and 1800-2017 have no such sentence, so under `verilog_2005` / `sv_2017` a directive
may be written over several lines (iverilog's `br_gh782b.v` writes a `` `timescale `` one token per line), a formal
list included; `` `include `` and `` `line `` own their line in every edition. Under `sv_2023` a block comment that
crosses a line INSIDE a directive breaks the rule too (release `1.0.9`): the comment carries the directive onto a second
line. Macro text keeps 1800-2023's own licence for multi-line comments.

## Malformed directive (group item)

`{kind: "malformed_directive", body: {text}}` — a line inside a CONDITIONAL GROUP that does not parse, recorded whole
instead of refused (release `1.0.9`). §22.6: an ignored group need only be lexically valid, and whether a group is
ignored is decided by the expansion stage, which has the compilation's symbols and includes. The line is still lexed
(an unclosed string or comment refuses the file); at the top level the same line is refused; the conditional keywords
are never recorded so. See [Groups, Comments and Lines That Do Not Parse](examples-groups.md).

A define that does not parse is recorded to the end of its [logical line](#logical-line-of-a-macros-text), not its
physical line (release `1.0.26`): a backslash immediately before the line end carries it onto the next line, as it would
if the group were compiled, and its text is read with the edition's macro-text tokens. See [Ignored define](#ignored-define).

## Ignored define

A `` `define `` inside a conditional group the compiler ignores (its condition is false). It is not processed, so nothing
it says about a macro happens, but it still occupies lines, and it must still follow the language's lexical rules (IEEE
1800 §22.6, 1364-2005 §19.4). Since release `1.0.26` it reaches as far as it would if the group were compiled: in
`` `ifdef X `` / `` `define M a \ `` / `` `endif `` / `` `endif `` with `X` undefined, the first `` `endif `` is the define's
text and the second ends the group. A block comment that a 1364-2005 or 1800-2017 define leaves open is an ordinary
comment there, so `` `define M a /* b `` / `` `endif */ `` / `` `endif `` is accepted (compiled, the same define is refused:
those editions end the macro text at the line end, inside the comment). The parser, which cannot know whether a group is
compiled, and both readers of the preprocessing service, which can, read it alike.

## Text run (lexeme)

The passthrough text of a line, read as LEXEMES since `1.0.9`: block comments (which may span lines), line comments,
strings (one line, or backslash-continued), triple-quoted strings (`sv_2023`), escaped identifiers, macro usages and
other characters. A directive word inside a comment or a string is text, and a directive word outside them ends the
run, so a directive may begin mid-line. The tree keeps the run as ONE string (`text: [[trivia], "…"]`).

## Actual arguments (of a macro usage in a directive)

The `( … )` after a macro usage that stands in a directive's parameter (`` `include `M(f) ``, `` `timescale `T / 1ps ``),
kept as ONE string in `arguments`. Since release `1.0.9` it is LEXED per §22.5.1: a string, a block comment and an
escaped identifier are single atoms, and a `)` inside `[ ]` or `{ }` that no `(` opened there is a character, so only a `)` outside
all of them ends the list (`` `include `M(")") ``). Ledger `SVPP-0015`.

## Certificate (proof / witness / UNKNOWN)

Every grammar rule is either PROVEN unreachable or WITNESSED by a generated sample whose parse exercises it; a rule
with neither is UNKNOWN. The grammar is *fully certified* when nothing is UNKNOWN and no proof fails re-verification; a
generated sample the parser refuses is reported beside it (`sample_parse_failures`) and read, never discounted. The
published bar is seed 0, 40 samples, the base configuration (`docs/book/src/grammar-certification-status.md`).

## Probe (of the certificate), and a missed probe

When the certificate's 40 samples leave a rule without a witness, the generator writes texts aimed at that rule: it
forces the choices on the way from the entry rule to it and draws the rest. Each such text is a *probe*. A probe
*misses* when the parser accepts its text and reads it through other rules. The certificate tries a rule a bounded
number of times at a seed, so a rule whose probes often miss can be left UNKNOWN at one seed while it is live.
Where a rule's alternatives come in a group, a probe writes the group's first alternative. This grammar therefore
puts the one-character alternative first in the head of a run of macro text (release `1.0.21`; the changelog has the
stop that showed it). The table of missed probes per rule is
`docs/tasks/artifacts/sv_corpus_grad/cert_probe_misses/probe_table.py`.

## Sample parse failure

A sample the certificate's generator wrote from the grammar that the generated parser then refuses. It is one of three
things, never discounted: a LEXICAL BOUNDARY the grammar never declared for generation (the parser is right; the
generator concatenated two tokens that re-read differently), a READING generation cannot make (the parser is right; see
*Generation sample* below), or a parser DEFECT (the text is valid and refused).
Release `1.0.9`'s first build had 101 over 32 seeds; reading each one found three parser defects no corpus file
holds. See *Follow restriction* below.

## Follow restriction (`[>! … ]`)

A grammar annotation on a rule: its match must not be followed by the listed pattern. The parser ignores it (the
rule's own regex already holds the boundary); the stimuli generator appends the separator the pattern cannot start.
This grammar declares with it that a `/` before `/` or `*` is a comment opener, that an escaped identifier ends at white
space, that a `//` comment ends its line, and that an object-like macro's name is not followed by `(`.

## Generation sample (`@sample`)

A grammar annotation on a rule: what the stimuli generator writes for it, instead of drawing from its body. The parser
ignores it. This grammar declares with it (release `1.0.11`) that a bracket or brace written as a character, in a macro's
actuals or default, is a closer or a parenthesis. The parser accepts an opener there too, because it reads one as a
character only after its pair rule failed on the rest of the line. Generation cannot see the rest of the line: a generated
stray `{` and a later stray `}` read as a pair, and the list's `)` moved.

## End-of-input anchor

A terminal that matches only at the end of the text (`end_of_input := /\z/`), used where a line construct may end the
file without a newline (a define's last line, a passthrough line, a `` `line ``). The generator renders it as nothing,
so it draws an alternative holding one only where nothing mandatory follows — never inside a conditional group, whose
closing keyword follows.

## Error-test half (of the census)

The census's over-acceptance reading: it selects the corpus's preprocessor-themed suite error tests by each suite's
naming convention and requires every one the parser ACCEPTS to carry a written reason (`error_test_dispositions.tsv` —
the error is the expansion stage's or SystemVerilog's, not the directive structure's). Headline
`SVPP-CORPUS-CENSUS-ERROR-TESTS: … accepted=A unadjudicated_accepts=U`. See [Over-acceptance](#over-acceptance).

## Recursive envelope

The default JSON shape produced by un-annotated rules — a recursive composition of arrays (for sequences and the `x*` / `x+` quantified iterations; note the formal list, `macro_formal_list` (`macro_formals` until `1.0.17`), is the clean typed `return_array` flat list, not a recursive `{first, rest}` envelope, as of `1.0.3` / schema `3`), strings (for terminal and regex leaves), and matched-branch passthroughs (for alternations). An un-matched optional is the empty array `[]`, never `null` (verified empirically — e.g. `` `define MAX`` captures `{name: …, formals: [], body: []}`). In sv_preprocessor the recursive envelope is what you reach when you descend below the typed surface: the identifier / macro-name tokens, the literal-text runs (`macro_default_text`, `non_directive_text`, `directive_tail`, `directive_comment_tail` — but **not** `condition_text`, which is a flat `$text` string since `1.0.5`/schema `4`), `unsigned_number`, `time_unit`, `macro_reference`, and the keyword / punctuation token rules. See [AST Envelope Structure](ast-envelope.md) and [The Json Carrier](json-carrier.md).

## Grammar Reference (derived)

The chapter [Grammar Reference](grammar-reference.md): every rule of `grammars/systemverilog_preprocessor.ebnf`, in grammar order, with the profiles it is live under, the rules that reference it, whether it emits a typed shape, and its definition rendered from the raw AST the code generator reads; above them, the profile-gated rules and every AST `type` / `kind` value with the rules that emit it. It is GENERATED by `scripts/report_grammar_reference.sh` and never edited by hand. The parser book gate holds it to the grammar in two tiers: the sha256 of the grammar bytes it names must equal the file's (so a grammar edit cannot be committed without it), and, when the debug `ast_pipeline` is present, a fresh derivation must equal what is published. Added 2026-11-04 (`PARSER-BOOK-LOCKSTEP.1`) on the director's order that every PGEN parser's book stay in lockstep with its EBNF.

## Return annotation

A `-> ...` clause appended to a grammar rule definition in `grammars/systemverilog_preprocessor.ebnf` that overrides the default recursive-envelope shape with a typed JSON value. Example: `systemverilog_preprocessor_file := pp_item* -> {type: "systemverilog_preprocessor_file", items: $1}`. The annotation language (`$N` positional references, `{field: value}` object literals, `[...]` array literals, string literals) is specified in `docs/contracts/PGEN_RETURN_ANNOTATION_PARSER_INTEGRATION_CONTRACT.md`. The sv_preprocessor surface uses three annotation kinds — `return_object` (an object literal: **95** of the 112 annotations at `1.0.10`), `return_array` (an array literal: **3** — `macro_formals`, the `1.0.3` POST-SV-AUDIT Category-A `[$2, $3::2*]` extraction-spread, and since `1.0.9` `macro_simple_name` and `pragma_expression_list`), and `return_scalar` (**14** at `1.0.10`; the first two were `condition_text -> $text` at `1.0.5`/schema `4` and `macro_default_group_atom` at the `1.0.7` `SVPP-0004` fix) — the [Grammar Reference](grammar-reference.md) counts them, rule by rule, on every release; there is no `binop_chain`-style expression carrier (the grammar is directive / line-oriented, not expression-precedence-oriented).

## Schema version

Tracks the AST output shape. Bumped only when the output shape changes in a way consumers may need to adapt to (a new annotation on a previously-unannotated rule, a restructured annotation, a user-visible grammar-shape change). Pure performance work and internal codegen reorganization do **not** bump it. The AST-dump schema version is currently `15` (release `1.0.26`: in a conditional's group a define that does not parse is one `malformed_directive` to the end of its logical line, and under the 1364-2005 profile `` `\`"abc" `` is one escaped name). Schema `14` came with release `1.0.25` (between two `` `""" `` a string literal is one `text` fragment). Schema `13` came with release `1.0.23` (an escaped name in a define ends before a backslash that stands immediately before a line end, and the define continues; before it `12`, release `1.0.22`: a string literal that a macro continues over a line is one `text` fragment, and a define line that ends in two backslashes continues; before it `11`, release `1.0.21`: a macro string is read as the string it builds, so `//` and `/*` between its two `` `" `` are text, and under the 2023 edition `` `""" `` is a fragment of its own kind, `triple_stringize`; before it schema `10`, release `1.0.19`: in a macro's default value a parenthesis inside brackets or braces is a nested group; schema `9`, release `1.0.17`, put every byte of an accepted file in the tree, by added fields only) — it was bumped `1 → 2` by the `1.0.2` `SVPP-0001` correctness fix (the `pp_if_branch.keyword` shape changed from the malformed `<invalid_sequence_access>` object to the typed `{kind: "ifdef"|"ifndef"}` `pp_if_keyword` polarity discriminator), `2 → 3` by the `1.0.3` POST-SV-AUDIT Category-A `macro_formals` correction (`pp_define.formals` changed from the raw `{first, rest}` iteration envelope to the clean flat `macro_formal[]` list — a deliberate audit-driven shape correction, `PGEN-POST-SV-AUDIT-0002`, **not** a released-parser bug), `3 → 4` at `1.0.5` (`condition_text -> $text` — a `condition_atom` "text" atom's `body` became a flat string), and `4 → 5` by the `1.0.7` `SVPP-0004` macro-default balanced-parentheses correction (default-on-last-formal now yields structured formals; paren-bearing defaults yield one `paren_group` atom), `5 → 6` by `1.0.8` (every IEEE 1800 clause-22 directive and a line that opens with a macro usage), and `6 → 7` by `1.0.9` (per-edition profiles, lexed passthrough text, directives anywhere on a line); `1.0.10` keeps `7`; `7 → 8` by release `1.0.11`, and no release since has moved it. Note it is **not** a field of `AstDumpPayload` (that struct has only `dump_json`/`truncated`/`full_bytes`/`emitted_bytes`); consumers **pin** the schema version they built against from `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md` § "Contract Identity" and re-check the contract's "Schema Versioning" table when bumping PGEN. That table uses the integer `12` / `11` / `10` / `9` / `8` / `7` / `6` / `5` / `4` / `3` / `2` rows plus `1.0.0` / `0.1.0` milestone labels for the typing-campaign timeline (schema `10` from release `1.0.19`; schema `9` @ releases `1.0.17`–`1.0.18`; schema `8` @ releases `1.0.11`–`1.0.16`; schema `7` @ releases `1.0.9`–`1.0.10`; schema `6` @ release `1.0.8`; schema `5` @ release `1.0.7`; schema `4` @ releases `1.0.5`–`1.0.6`; schema `3` @ releases `1.0.3`–`1.0.4`; schema `2` @ release `1.0.2`; schema `1.0.0` @ release `1.0.1`; schema `0.1.0` @ release `1.0.0`); use the milestone labels when reading the changelog. See [Schema Versioning](schema-versioning.md).

## Typed shape

The JSON value produced by an annotated rule. In sv_preprocessor it takes three sub-forms: a **root object** carrying `type` (only `systemverilog_preprocessor_file`); a **`kind`-tagged dispatch object** (`pp_item`, `include_path`, `nettype_value`, and the three atom/fragment dispatchers); and a **named-field object** for single-sequence rules (`pp_define`, `pp_undef`, `pp_include`, `pp_timescale`, `pp_default_nettype`, the conditional-tree rules, `macro_formal`, `time_literal`, …). There is **no** `binop_chain` / expression carrier. Consumers dispatch on `obj["type"]` at the root and `obj["kind"]` for variants. See [The Json Carrier](json-carrier.md) and [Top-Level Rules](rules-top-level.md).

## Un-annotated leaf (rule of thumb)

A value reached through an un-annotated rule surfaces as that rule's **recursive envelope**, not a bare JSON string. The text is nested inside the envelope, reached by walking to the terminal — for an identifier or text run this is typically `[ <trivia-prefix>, "<text>" ]`, with the text at index `[1]`. Do **not** assume any identifier-valued or text-valued field (`pp_define.name`, `pp_if_branch.macro`, every `"text"` atom's `body`, `time_literal.value` / `.unit`, the `*_comment` / `tail` fields) is a scalar string: in the [single-define worked example](examples-single-define.md), `pp_define.name` is `[ [ " " ], "FOO" ]`, not the string `"FOO"`. The robust consumer rule is to walk to the terminal string rather than indexing a fixed depth. See [The Json Carrier](json-carrier.md) and [Walking the AST](walking-the-ast.md).

## SVPP-Slice-1

The single comprehensive typing slice (landed 2026-05-14, parser release `1.0.1`, schema version `1`) that typed the entire `grammars/systemverilog_preprocessor.ebnf` directive surface at once — the `systemverilog_preprocessor_file` root; the 10-kind `pp_item` dispatch; the 7 per-directive shapes (`define` / `undef` / `include` / `timescale` / `default_nettype` / `celldefine` / `endcelldefine`); `include_path` / `nettype_value` / `time_literal`; the 5-node conditional-compilation tree; `condition_expr` / `condition_atom` (12 kinds); `macro_formals` / `macro_formal` / `macro_default_value` / `macro_default_atom` (8 kinds); `macro_body` / `macro_body_fragment` (9 kinds); and the passthrough lines — **64 return annotations across 27 distinct rules**, on top of the pre-typing baseline of one root annotation. Unlike the main SystemVerilog and regex parsers, whose return annotations were added rule-by-rule over a long per-slice campaign (each slice bumping the schema version), sv_preprocessor was typed in one pass. The slice shipped one annotation defect, `SVPP-0001` (above) — **since fixed in parser release `1.0.2` / schema `2`**, which lifted the inline `(kw_ifdef | kw_ifndef)` alternation into the named `pp_if_keyword` rule and took the surface to 66 annotations / 28 distinct rules. A subsequent POST-SV-AUDIT Category-A correction (parser release `1.0.3` / schema `3`, `PGEN-POST-SV-AUDIT-0002`) then corrected `macro_formals` from the raw `{first, rest}` envelope to the clean `[$2, $3::2*]` flat list (count unchanged at 66 / 28; only that rule's annotation form changed `return_object` → `return_array`). This batch-plus-two-fix history is why the sv_preprocessor [Changelog Index](changelog-index.md) and [Schema Versioning](schema-versioning.md) timeline are short by design. Subsequent shape-affecting slices, if any, each get their own contract row and changelog entry.

## Expander (the preprocessing service)

The second layer over this family's AST: it takes the directive AST plus a **context** (edition profile, predefined macros, include directories, the unit's earlier files, the declared policy options, and a **file provider** — `FileProvider`, *path → bytes* with `exists` and `canonicalize`, the disk by default or the consumer's own store, since `SVPP-EXPANSION.9.2`) and produces the **preprocessed output** (`text`, `source_map`, `events`, `diagnostics`, `included_files`). Today its logic is the hand-written expansion stage in `rust/src/families/systemverilog/preprocessor.rs`; `SVPP-EXPANSION.9.3` re-points it at this AST. Contract: `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_EXPANSION_CONTRACT.md`; chapter: [Preprocessing as a Service](preprocessing-service.md).

## Reader (`engine`; the option `expander`)

Which code reads the directives for the expander: the **stage** (`expander=stage`, `Engine::Stage` — the line-oriented scanner in `preprocessor.rs`, the default) or the **tree** (`expander=tree`, `Engine::Tree`, the probe's `--expander tree` — `SVPP-EXPANSION.9.3`: this grammar's generated parser reads each item once by the profile's edition, and the macro engine, the events, the source map and the refusals are the stage's own). Since sub-slice (d) part 1 (2026-10-21) every item kind the grammar yields is read from the tree (a conditional's branches are re-read piece by piece by the grammar's own rules, since a shaped node keeps no inner spans; keyword regions are rendered by the stage's own pass over the expanded text; a protected envelope is consumed as opaque); nothing is skipped silently. Since (d) part 2 a line the grammar rejects is refused with the clause the stage names (every directive's production, an open string or comment, the stage's post-pass — in the stage's own spellings), and the first lane reading under the tree is published (sv_2017: 42 of 16,336 verdicts moved, every one a refusal held to a clause; the per-file cost 11× the stage's on the lane's debug probe, the svpp parse of every unit file). The default flips to the tree when that cost has a measured mitigation and the remaining two readings are read.

## Consumption mode

One of the three first-class ways a downstream project uses this family together with the expander: **AST only** (the project expands itself or never expands), **PGEN expands** (the project compiles against the preprocessed output), **intercept** (the project edits the AST — injects a define, serves an include from its own store — and hands it to the expander). The first two are live; the third is contracted for `SVPP-EXPANSION.9.3`.

## File provider

The context member that answers *path → bytes* for an `` `include `` and for the unit's files. Its default reads the disk; a consumer's implementation serves memory, which is what makes the service usable in-process without a filesystem. Contracted for `SVPP-EXPANSION.9.2`.

## Preprocessed-output schema

The version axis of the expander's output, independent of this family's AST-dump schema: schema `1` is today's five-field output; schema `2` (`SVPP-EXPANSION.9.3`) adds the macro-expansion chain to every source-map entry. A change to one axis never silently changes the other.

## Bare parse (the fused cascade twin of the generated parser)

The generated parser carries two forms of every rule the engine's cascade plan covers: the PROTOCOL form (the
`parse_<rule>` method with its per-entry frame — recursion guard, entry counter, coverage push, trace scope, rule
context, memo round trip) and a FUSED form (`cascade_match_<rule>` / `cascade_build_<rule>`, the same parse logic with
the frame elided). `parse()` takes the fused form when nothing observes the frame (no coverage, no trace, no counter
reader, no memo statistics) — a *bare parse*; `parse_from(entry)` and a direct rule-method call always run the
protocol form. The [expander](#expander-the-preprocessing-service) drives `parse_pp_item` directly; since `ENGINE-UNIVERSAL-SERVICES.121` L0
(`PGEN-ENGINE-UNIVERSAL-SERVICES-0199`, 2026-10-27) its item loop enters the fused twin through the emitted `enter_bare_parse()` under `parse()`'s own
predicate, so its item parses are bare whenever nothing observes the frame (the expander's logger is a no-op unless a trace
verbosity is set) — the 1.9 MB file under `--preprocess --expander tree` on the debug probe: the chain's debug whole-pipeline clock does not resolve L0 (tree 107.75 / 113.96 → 75.52 / 80.34 → 90.64 / 79.39 s user, while the stage reader L0 cannot touch read 86.16 / 85.69 → 63.38 / 63.95 → 71.29 / 70.18 s — the instrument's noise is above L0's share); the RELEASE clock on the two pinned probes of one build profile (`0f689f8afb22` = B1, `14323e77c004` = L0, five runs each at a quiet host): tree 7.46–7.79 s → 6.94–7.50 s user, the stage control 6.40–6.71 → 6.65–6.78 s, the svpp phase being ~1.3 s of that pipeline; the DIRECT witness, `sample` over the whole preprocessing phase: under B1 the svpp parser's 1,166 sampled frames carry 0 `cascade_<rule>` frames (the protocol graph only), under L0 the 1,201 frames carry 184 `cascade_<rule>` frames — the fused twin runs on the expander's path. Measured on `uvm_component.svh` (122,681 bytes, the debug probe): a bare parse reads the file in
1.31 s, the protocol form in 1.61 s — the frame is about a fifth of the per-entry cost; the rest is the runtime body's
(`ENGINE-UNIVERSAL-SERVICES.121`; its first two levers landed 2026-10-27, `PGEN-ENGINE-UNIVERSAL-SERVICES-0198`: the same bare parse 1.20 s → 0.85 / 0.79 s, the regex looked up by slot instead of by pattern text and a miss that builds no error).

**Corrected 2026-11-10 (`PGEN-ENGINE-UNIVERSAL-SERVICES-0204`): the item loop is fused only below `pp_item`, not from it.**
A rule's method switches to its fused form only if the engine's plan made the rule a *sub-root*: a fused rule that
something outside the fused rules calls. A rule only fused rules call is *internal*, and its method has no switch.
The plan knows one way into the grammar, the entry rule, so it classes `pp_item` as internal. When the expander calls
`parse_pp_item` after `enter_bare_parse()`, the eighteen alternatives of `pp_item` therefore run in the protocol form,
and the fused form begins at the first sub-root beneath them (`inline_trivia`, `text_run` and others). The 184 fused
frames the sampler counted above were those rules. Measured in one binary, on the same bytes: `pp_item` called once per
item does 26.1 % more work than the entry rule called once on a 42,192-line file with no directive, 20.1 % more on
the UVM library's sources and 6.5 % more on its macro headers (work is counted in *instructions retired*: the machine
instructions the process executed, which repeat to within 0.3 % on a busy host). The numbers and the lever are in
`ENGINE-UNIVERSAL-SERVICES.121` L5. Read again on release `1.0.18` (2026-11-12): 15.7 %, 15.1 % and 6.4 % more work, which is 0.63 % and 0.67 % of a whole preprocess-and-parse run of the first two. The engine lever that would remove it changes every emitted parser; for that gain it is not built.

**A rule method that fails, and `speculate` (2026-11-12, `PGEN-ENGINE-UNIVERSAL-SERVICES-0213`).** A *rule method* is
the parser's public method for one rule of the grammar, `parse_<rule>()`. When one is called directly and fails, the
parser is not put back: `parse_conditional_tail()` on three spaces and a newline reads the spaces, fails, and leaves
the *cursor* (the byte the next rule method reads from) at byte 3, so a `newline` read next covers bytes 3..4 and not
the whole line 0..4. Inside the grammar this never shows, because a rule that tries a piece puts the parser back
itself when the piece fails. Since this date every generated parser also offers that to its caller:
`parser.speculate(|p| p.parse_conditional_tail())` returns the same error and leaves the cursor at byte 0, and
`parser.position()` returns the cursor. Both readings are a test of this family
(`a_failed_rule_method_and_the_speculative_entry`), on the protocol form and under the fused twin. The expander's
reader of conditionals does not call `speculate`: it looks at the text ahead and calls the one rule that text opens.
Release `1.0.20` built the other form, clocked the two in one binary and kept this one: asking the grammar is 6 % to
12 % slower. A test asks the grammar at each of those decisions instead (see *Reader's copies* below). The engine's chapter is
*Embedding and Downstream Integration § Driving A Generated Parser Rule By Rule* in the main book.

## Unterminated layout

White space and comments after the last item of a file, with no newline (`pp_unterminated_layout`, release `1.0.11`). They read as a final `blank_line` whose `text` holds them: `x` then a newline then `/* tail */` is two items. Through `1.0.10` the engine's end-of-input skipper took these bytes before its full-consumption check, so they parsed as part of a file and refused as an item. The grammar's `@whitespace_sensitive: { regex_tokens: true, trailing: true }` turns that skipper off, so what a file accepts is what its items tile.


## Round trip (tree to text)

The check that an accepted file's tree holds every byte of the file (release `1.0.17`). A tool reads, from the grammar's annotations, the order in which each kind of object's fields were read; it walks the tree in that order, joins the strings, and compares the result with the file's text. A byte in no field, or a field out of order, is a difference. It runs at every release over the bank of pinned cases, the stress test's generated samples and the whole corpus, in each edition (`docs/tasks/artifacts/sv_corpus_grad/svpp_round_trip/roundtrip.py`).

## Comment census

A set of directive texts with a numbered comment written in every gap between tokens and at every line end. Each is parsed and each number is searched for in the tree; a number in no string is a dropped comment. It found the 36 to 46 dropped comments that release `1.0.17` closed. It can only notice a lost comment; lost punctuation is found by the round trip.

## Shape, and shape coverage

A *shape* is one kind of object the tree can hold: its field names together with the fixed labels the grammar writes into it, for example `{kind: "binary", operator: "<->", left, right, operator_token}`. Two operators are two shapes. The grammar has 87. *Shape coverage* is the count, per shape, of how many objects the round trip's rebuilt trees held. A round trip over thousands of files proves nothing about a shape none of them holds, so the release run stops when a shape's count is zero. Found the day `1.0.17` shipped: three shapes had a count of zero.

## Generation stress, depth budget, dead branch

The *generation stress* writes 48,000 random samples per edition from the grammar and gives each to the parser; a sample the parser refuses is a defect in one of the two. The generator works under a *depth budget*: how deeply rules may nest in one sample. When an alternative it picked cannot be finished inside the budget it writes another alternative of the same rule and reports nothing. A *dead branch* is an alternative that was picked and never finished in any seed: text the stress never contained. Since 2026-11-12 the stress counts dead branches. At the default budget of 24 one seed has 25. Since release `1.0.18` the release run's stress uses a budget of 48, where twelve seeds leave none, and stops if one appears or a sample is refused. The deeper run found ledger entry `SVPP-0033`, which `1.0.18` closed.

One kind of alternative is set apart, since 2026-11-12. The grammar declares one rule *ordered*: `pp_group_item` (an item inside a conditional group). Through release `1.0.18` a second rule was ordered, `p_macro_usage_arguments` (the arguments of a macro used as a directive's parameter); since `1.0.19` each edition has one form of that list, so there is nothing left to order (ledger `SVPP-0035`). For an ordered rule the generator always tries the first alternative first, and a later one only where the earlier ones have just run out of budget. A later alternative tried there and not finished is an *untested fallback*, not a dead branch: its failure says the budget was already spent at that place, and nothing about the alternative. The stress counts and prints untested fallbacks and does not stop on them. By the first definition, one such try in 48,000 samples would have stopped a release run.

The same ordering explains what the random stress never writes at all. Under the default edition it never picks eighteen alternatives the grammar can reach, and every one is the second alternative of that rule or lies behind it: a malformed directive inside a conditional group. (Nineteen through release `1.0.18`: the nineteenth was the one-line form of a macro's arguments under the older editions, a form those editions no longer have.) More samples would not change that, and neither does steering. The gates that steer generation at each alternative in turn count these as completed, but their samples hold no malformed directive either: the generator finishes them in fragments that are not files, and what it writes for a rule's second alternative the parser reads by the first wherever the first matches. (An earlier version of this page said the quality gate writes them. It does not; corrected 2026-11-12.)

So the parser's reading of a malformed directive inside a conditional group is pinned by hand-written cases. The grammar lets fifteen directive words stand in one (fourteen under Verilog-2005, which has no `` `undefineall ``). Until 2026-11-12 the bank's cases held three of the fifteen. It now holds all of them under each edition, and the release run counts them and stops if one is missing. The release run also steers generation under each of the four editions, where only the default edition was steered before, and stops if a steered sample is refused.

## Refusal rule

A rule marked `@refusal` that names the clause a refused input breaks. It accepts nothing: it runs only in a second pass a consumer asks for after a parse refused, so it cannot move a verdict. Each carries a stable `code` and a `clause`. See [the refusals](rules-top-level.md#family-refusals-release-1012-citations-1013).

## Declared deltas

The shape changes a release states it makes, removed from a tree so a census can read what is left (`docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/declared_deltas.py`). Release `1.0.11` moves every tree on purpose, because a text run now carries its terminator, so comparing trees byte for byte reads 100 % movers and says nothing. `census.py --declared-deltas` compares them with exactly those fields removed. Any other move still counts as a move, which the census's self-test proves.

## Matched pair, opener

1800 §22.5.1 ends a macro's argument list, and a formal's default, at a `)` or a comma "outside matched pairs of left and right parentheses (), square brackets [], braces {}, double quotes "", or an escaped identifier". A *matched pair* is one of those: an *opener* (`(`, `[`, `{`, `"`) and the closer of its own kind. A comment counts the same way, from `/*` to `*/` or from `//` to the end of its line. An opener that nothing closes keeps the list open to the end of the text, so the usage has no list, or the define is refused. A closer that no opener of its kind precedes is an ordinary character. Since release `1.0.19` the parser reads every opener this way; through `1.0.18` it read a `[`, a `{` and, in a default, a `"` or a comment opener with no closer as characters (ledger `SVPP-0036`).

## Pairs differential

The test that holds this parser and the preprocessing service to one reading of the sentence above (`the_grammar_and_the_scanner_close_a_list_at_the_same_byte`, in the family's tests). It writes every string of up to four or five characters over an alphabet of delimiters, puts each after a list's `(`, and asks two readers where the list closes: the parser's rule for that list, and the service's scanner. Unit: strings on which the two answers differ. It must read 0. Two alphabets: the pairs alphabet, `( ) [ ] { } , a`; and the wide one, which adds a quote, a backslash, a slash, a star and a space. Three forms of a list: the one-line form, the form that may cross lines (2005 and 2017 editions), and a formal's default. On release `1.0.18` it read 3,978 of 37,448 for the one-line form over the pairs alphabet. Since release `1.0.20` a quotation mark and a line end are read together, under each edition: through `1.0.19` that combination was left out, because the service's scanner was known to differ there (ledger `SVPP-0038`, closed). For the one-line form the scanner is given the text up to its first line end, which is what the service gives it for a directive's parameter. The test reads 686,801 strings in twenty-two runs; the instrument `pairs_census` reads any other alphabet and length.

## Triple-quoted string

A string literal form of the 2023 edition (1800-2023 §5.9). It opens with three quotation marks, `"""`, and runs to the next three. Inside it a line end and a quotation mark are ordinary characters, and a backslash escapes the character after it. The older editions have no such form: there, three quotation marks are an empty string, `""`, and then a quotation mark that opens another string. This parser reads the form under `sv_2023` and `sv_2023_tolerant` only. Under those profiles, where three quotation marks stand the triple-quoted string's opening is read and never an empty string: `x = """3";` is refused, because nothing closes the string. The standard gives the two forms and no sentence that says which one three quotation marks begin. Its operators are read by the longest token (`<<=` is one operator, not `<<` and `=`), and Verilator 5.050 reads these texts the same way (`EOF in unterminated """ string`). In passthrough text and in a macro's default value the string may cross lines; §22.5.1 says a line end inside it does not end a macro definition. In a directive's parameter it stays on the directive's line (§22.2). Since release `1.0.20`; ledger `SVPP-0038` and `SVPP-0039`. **Not yet in macro text**, where the standard allows it too: there, and in the preprocessing service outside an argument list, the string is still read one quotation mark at a time, which goes wrong when it holds a quotation mark of its own or crosses a line (ledger `SVPP-0040` and `SVPP-0041`, open; release `1.0.21`).

## Bare line end

A line end with no backslash right before it. A string literal written with one pair of quotation marks cannot cross one (1364-2005 §3.6; 1800-2017 and 1800-2023 §5.9): `"a` at the end of a line is no string, and no later line closes it. Under the 1800 editions a backslash right before the line end continues the string onto the next line; under 1800-2023 two backslashes there are an escaped backslash and the line end is bare (§5.9.1: "a line continuation sequence requires a third backslash"). 1364-2005 has no continuation: its string is "contained on a single line". This parser reads both of those wrongly through `1.0.26` (ledger `SVPP-0068`, `SVPP-0069`). Through preprocessing service `1.1.0` the code that finds the end of a macro's argument list ignored this, and a string that crossed a bare line end closed its list on the next line (ledger `SVPP-0038`).

## Reader's copies (of the grammar)

The expander reads a conditional (`` `ifdef `` … `` `endif ``) piece by piece: the keyword, the condition, an optional `//` comment, the line end, the items, the next keyword. To choose the next rule it looks at the text ahead; it does not ask the grammar. That look repeats four facts the grammar states in its own rules: what white space and block comments may stand before a token (`inline_trivia`), where a keyword ends (the regex `\b` after the word), that a trailing comment opens with `//`, and what a line end is (`\r?\n`). These are the reader's *copies*. A copy that drifts from the grammar shows no failure: the reader gives up on the text and the grammar's whole reading takes over, which is correct and slower. The *copies' census* is the test that holds them (`the_single_readings_copies_answer_as_the_grammar_does`): at every such decision it asks the grammar's own rule, through `speculate`, and counts the decisions where the two answers differ. Unit: decisions. It must read 0. It reads 33,357 written and enumerated texts under two editions and the family's 1,504 fixture texts under four profiles. On release `1.0.19`'s reader it read 5,053 of 130,701 keyword decisions: a keyword followed by a character outside ASCII, where the reader tested for a letter or a digit and the grammar's `\b` uses the regex engine's wider word class. No file of the corpus holds that shape, and no text was read wrongly. The same test holds the reader's two forms, predicting and asking, to the same items.

## The service returns

A property the preprocessing service is held to since its release `1.1.2`: whatever text it is given, the call comes back, with the expanded text or with a refusal. The other outcome is a *panic*: the program stops in the middle of the call, and a consumer that embeds the service stops with it. The test `the_service_returns_on_every_short_text` gives the service every string of up to four symbols over a character of two bytes (`é`), a quotation mark, a backtick, a slash, a star, a backslash, a line end, a letter and a parenthesis, in every place a text can stand: source text, a macro's text, an actual argument, a default value, a macro string, a condition, each directive's argument, an ignored group. Both readers, 190,256 texts. Unit: texts on which the call did not return. It must read 0. Through service `1.1.1` it read 7,200 of 29,524 under the stage reader and 6,618 under the tree reader: a character of more than one byte, cut in the middle by a scanner that stepped one byte at a time (ledger `SVPP-0042`). It was found by an en dash that the standard prints in one of its own examples.

## Macro string

A form the 1800 editions give a macro's text for building a string literal from the macro's arguments (1800-2017 §22.5.1; 1364-2005 has none). It opens and closes with `` `" ``, a grave accent and a quotation mark. Between the two, a formal argument is replaced by its actual and a macro usage is expanded, which a plain string literal forbids; the expansion holds a quotation mark at each end. `` `define MSG(x) `"value: x`" `` makes `` `MSG(7) `` the string `"value: 7"`. Inside one, `` `\`" `` writes an escaped quotation mark. The 2023 edition adds `` `""" ``, the same with three quotation marks. A macro string runs from its `` `" `` to the `` `" `` that closes it. The closing token stands on the same line, or on a later line where a backslash continues each line between: a macro string holds no line end that no backslash precedes (1800-2023 §5.9: "A quoted string shall be contained in a single line unless the newline character is immediately preceded by a \ (backslash)", and a macro string builds a quoted string). Under the 2023 edition a triple-quoted string inside a macro string closes on its line too; where one would cross a line, the `` `" `` before it opens no macro string, and the string is read as part of the macro's text, where it may cross lines. What stands between the two tokens is the string the macro builds: `//` and `/*` there are characters of the string and open no comment, so `` `define URL(x) `"http://x/y`" `` makes `` `URL(h) `` the string `"http://h/y"`. A `` `" `` that no `` `" `` closes opens no macro string. The parser's tree reads it this way since release `1.0.21` (schema `11`); through `1.0.20` it read `//` there as a comment (ledger `SVPP-0044`).

## Joined file (of generated samples)

A file the release chain reads as one text. The stress test has the generator write 4,000 texts per seed from the grammar and parses each one alone. The generator also writes a seed's texts into one file, a line end after each: the *joined file*. Each text in it was accepted alone; the file as a whole is a new text. The chain parses each joined file (step `joined_samples_<profile>`, twelve files under each of four profiles) and rebuilds it from its tree in the round trip. Unit: files refused. It must read 0. A refused joined file means the reading of one text changed because of the texts around it. The second run of release `1.0.21`'s chain read 1 of 12 under the 2023 edition: a `` `define `` of one text ran on into the texts after it (the changelog's entry for `1.0.21` has the reading). `joined_sample_refusal.py`, beside the stress tool, names the text and the fewest texts before it that are needed.

## Escaped name (in macro text)

What a backslash begins in a macro's text when it does not stand immediately before a line end (there it is a [line continuation](#line-continuation)). SystemVerilog's escaped identifier starts with a backslash and ends with white space, and may hold any printable character (§5.6.1): `\bus+index` is one name. In a macro's text the name ends at white space or at a backtick that begins a token (a paste ``` `` ```, a `` `" ``, a usage such as `` `M ``), because such a token "delimits lexical tokens" (§22.5.1). Inside the name a quotation mark opens no string and `//` or `/*` no comment: they are characters of the name. A formal named inside it is replaced by its argument, as code in use expects (``` `define K(n) wire \n``_k ; ``` builds `\q_k` from `q`). Through release `1.0.21` the parser read a backslash with the one character after it and the preprocessing service read it as an ordinary character, so `` `define A(x) wire \"x\" ; `` was refused and `` `define B wire \a//b ; `` lost `//b ;` as a comment (ledger `SVPP-0050`). In a source line and in an argument of a usage the name runs to white space, a backtick included (ledger `SVPP-0053`, `SVPP-0054`).

## Logical line (of a macro's text)

The physical lines of a `` `define `` that a [line continuation](#line-continuation) joined. A [macro string](#macro-string) closes on its logical line: its closing `` `" `` stands on the line of its opening one, or on a line that a backslash joined to it. Under 1800-2023 a block comment or a [triple-quoted string](#triple-quoted-string) can carry a define past a line end with no backslash. That line end ends the logical line all the same, and a `` `" `` with no closing token before it stands alone: the expansion refuses it. This parser's tree reads a macro string so since `1.0.21`. Through preprocessing service `1.1.5` the service looked for the closing token in text it had already joined, and paired two tokens across such a line end (ledger `SVPP-0052`). Since `1.1.6` each `` `" `` is read once, when the define is read, and carries what it is.

## Moved row (of a corpus reading)

A release chain reads every corpus file again with the new binaries and compares each reading, row by row, with the copy it took before the build. A row is one file under one profile: its verdict (`pass`, `fail` when the parser refuses the expanded text, `pp_fail` when the preprocessor refuses the file), the byte of the expanded text at which the parser refused, and the source line and column of that refusal. A row with any other cell than before is a *moved row* (a mover). The chain stops on a moved row unless the release named it in its table of declared movers before the chain ran: by its two verdicts, or, since `1.0.21`, as a row whose verdict stands and whose refusal stands at another byte because the release writes other text before it. Release `1.0.21` declared one row of the first kind under each of three profiles and three of the second under the 2017 edition. Instrument: `scripts/sv_rekey_movers.py`; `scripts/sv_rekey_mover_text.py` reads one moved row under two probes and says whether the service's text moved.

## Paste

The token ``` `` ``` of a macro's text (1800-2017 §22.5.1; 1364-2005 has none). It joins the text on its two sides with nothing between, so ``` `define NAME(x) net_``x ``` makes `` `NAME(3) `` the one word `net_3`. It is one token: in ``` a , ``"b" ``` the quotation mark after it opens the string `"b"`. Through release `1.0.20` the preprocessing service read the paste's second grave accent and that quotation mark as a `` `" `` (ledger `SVPP-0046`).

## Readers' differential

The test that holds the three readers of a macro's text to one reading (`the_two_readers_and_the_tree_read_every_short_text_alike`, in the family's tests; since release `1.0.21`). The three readers are the preprocessing service's default reader, its older reader, and this parser's tree. The test writes every string of up to four symbols over two alphabets and places each as source text, as a macro's text and as an argument: 29524 and 44444 texts per edition, under the 2017 and the 2023 edition. Unit: texts on which two of the readers differ, counted by the kind of difference. Four kinds must read 0: a reader panics; the two readers expand one text to two texts; the older reader refuses a text the default reader accepts; the tree's fragments rendered back are not the text the service keeps. On release `1.0.20` the third read 27 and the second 4. The kinds that are still open are pinned at their counts with their ledger entries (`SVPP-0049`, `SVPP-0050`), so a count that moves fails the test.
