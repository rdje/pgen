# docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md

## Purpose
Define the current downstream integration contract for PGEN's `systemverilog_preprocessor` frontend/parsing stage.

## Contract Identity
- Contract version:
  - `1.0.30`
- Parser release version:
  - `1.0.30` (`ENGINE-UNIVERSAL-SERVICES.163`, `.164`, `.178` and `.179`: nested conditionals cost memory in line with
    their depth; a text too deep for the parse stack is refused with the diagnostic and never ends the process; schema `15` and
    the preprocessing service `1.1.13` unchanged)
  - previously `1.0.29`
- systemverilog_preprocessor AST-dump schema version:
  - `15` (first release `1.0.26`; **in a conditional's group a define that does not parse is one `malformed_directive` to the end of its logical line, as the define would extend compiled: `` `define 9 \ `` and the line after it are one item, where schema `14` held a `malformed_directive` and a `non_directive_line`; and under `verilog_2005` `` `define M `\`"abc" `` holds one `macro_reference` `` `\`"abc" `` (1364-2005 has no `` `\`" ``), where schema `14` held `` `\` `` and a text** — `SV-CORPUS-GRAD.13c.2v.68`, ledger `SVPP-0067`; breaking for those two shapes. Schema `14` (first release `1.0.25`; **between two `` `""" `` a string literal is one `text` fragment, as it is between two `` `" `` since `1.0.21`: `` `define T `"""a "(b)" c`""" `` holds `triple_stringize`, one text `a "(b)" c`, `triple_stringize`, where schema `13` held the texts `a "` and `b` and `" c` with an `lparen` and an `rparen` between them** — `SV-CORPUS-GRAD.13c.2v.65`, ledger `SVPP-0064`; breaking for that one shape under the 1800-2023 profiles. No corpus file holds `` `""" ``, so no corpus tree moves. Release `1.0.25` also refuses a define whose text is split across a string literal, which changes no tree of an accepted text.) Schema `13`: first release `1.0.23`, kept by `1.0.24`; **an escaped name in a define ends before a backslash that stands immediately before a line end: the macro's own name, and the name of a usage in its text** — `SV-CORPUS-GRAD.13c.2v.58`, ledger `SVPP-0055`; breaking for a define that writes such a name directly before a backslash-newline (the name held the backslash and the define ended at that line; the name is without it and the define continues). No corpus define holds the shape, so no corpus tree moves. Schema `12`: first release `1.0.22`; **a string literal of macro text that a backslash-newline continues is one lexeme of its `text` fragment, and a backslash immediately before a line end is a `line_continuation` wherever it stands, after another backslash too** — `SV-CORPUS-GRAD.13c.2v.54`, ledger `SVPP-0049` and `SVPP-0050`; breaking for a define that continues a string literal over a line (its later lines were fragments of their own) and for one whose line ends in two backslashes (it ended at that line). One corpus define holds the first shape, in a file the parser refuses earlier, for a macro string outside macro text, so no corpus tree moves; none holds the second. Schema `11`: first release `1.0.21`; **a macro string is read as the string it builds: between a `` `" `` and the `` `" `` that closes it, `//` and `/*` are text of the fragments there and open no comment, and the layout before a fragment there is white space alone; under the 1800-2023 profiles `` `""" `` is one fragment of a new kind, `"triple_stringize"`, and a triple-quoted string in macro text is one lexeme of its text fragment** — `SV-CORPUS-GRAD.13c.2v.50` and `.13c.2v.52`, ledger `SVPP-0040` and `SVPP-0044`; breaking for a text that writes `//` or `/*` inside a macro string, and for `` `""" `` under the 1800-2023 profiles; no corpus define holds either. Schema `10` was first release `1.0.19`, kept by `1.0.20`, which moved no tree of an accepted text; **in a macro's default value, a parenthesis inside brackets or braces opens a nested group, as it does outside every pair: `x[f(1)]` holds a `square_group` whose atoms are the text `f` and a `paren_group`, where schema `9` held the text atoms `f`, `(`, `1`, `)`** — `SV-CORPUS-GRAD.13c.2v.46`, ledger `SVPP-0036`; breaking for that one shape, which no corpus default holds. Schema `9` was first release `1.0.17`; **the tree holds every byte of an accepted file**: each position an annotation did not name is a named field now, added beside the existing ones, and a file's text rebuilds from its tree — `SV-CORPUS-GRAD.13c.2v.35`, ledger `SVPP-0032`. Schema `8` was first release `1.0.11`; **the carrier holds the bytes it dropped, the file's end belongs to the grammar, a macro default closes where §22.5.1 says** — `SV-CORPUS-GRAD.13c.2v.22`, ledger `SVPP-0017` – `SVPP-0021`; see the Release 1.0.11 highlights). Previous: `7` (first release `1.0.9`; **per-edition profiles, lexed passthrough text, directives anywhere on a line, a conditional group's unparsable line recorded, and five corrected trees** — `SV-CORPUS-GRAD.13c.2v.8` – `.14`, ledger `SVPP-0010` – `SVPP-0014`; see [Editions and Profiles](#editions-and-profiles-release-109) and the schema-`7` row). Schema `6` (first release `1.0.8`) derived every IEEE 1800 clause-22 directive.
- Annotation count:
  - `189` (137 `return_object` + 46 `return_scalar` + 6 `return_array`; 96 distinct rules) since `1.0.27`, whose one new annotation is the 1364-2005 alternative of `group_define_escaped_usage` (`-> $text`, an escaped name that begins `` \`" ``, the shape its other two alternatives give; `macro_reference_escaped_quote_name_2005` is its rule). `188` (137 `return_object` + 45 `return_scalar` + 6 `return_array`; 96 distinct rules) since `1.0.26`, whose three new annotations are each a `-> $text`: the two alternatives of `group_define_escaped_usage` and the 1364-2005 alternative of `macro_reference_escaped_text`, first among its alternatives, so the two older ones are its branches `1` and `2`. `185` (137 `return_object` + 42 `return_scalar` + 6 `return_array`; 95 distinct rules) since `1.0.25`, whose movement is on the macro text's rules alone: `macro_fragment_text` loses its two lone-token alternatives, the two macro strings' fragments read a backslash-newline and the text after it through `macro_string_continuation` (three new rules, the fragments they build the ones they were), and the `` `""" `` string's text is the 1800-2023 macro string's run. `184` (140 `return_object` + 39 `return_scalar` + 5 `return_array`; 93 distinct rules) since `1.0.23`, whose three new annotations are the `-> $text` of an escaped name read in pieces (the two alternatives of `macro_escaped_name_text` and the second alternative of `macro_reference_escaped_text`): the same string in the same place for every name that no backslash-newline follows. `181` (140 + 36 + 5; 92 distinct rules) since `1.0.21`. The new annotations are on the macro string's rules (`macro_body_element`, `macro_string_region`, `macro_string_fragment`, `macro_string_fragment_text`, and their twins for `` `""" `` under the 1800-2023 profiles): they build the fragment objects `macro_body_fragment` builds, and `macro_body` gathers them into one flat list (`{fragments: [$1**]}`, where it was `{fragments: $1}`). `macro_fragment_text` gains the `"triple_stringize"` alternative. `140` (110 + 27 + 3; 79 distinct rules) since `1.0.19`, whose one new annotation is the `-> $text` of `macro_usage_arguments_line`, the 1800-2023 form of a parameter usage's list as a rule of its own: the same string in the same place. `139` (110 + 26 + 3; 78 distinct rules) since `1.0.18`, whose two new annotations are the `-> $text` of a default value's text (`macro_default_chunk_line`, `macro_default_chunk_multiline`): the same string in the same place, so no tree moves. `137` (110 + 24 + 3; 76 distinct rules) since `1.0.17`: the annotations that name the positions the tree dropped, with three rules gone (`macro_formals`, `pragma_value_list`, `implication_op`) and five new (`macro_formal_list`, `macro_formal_next`, `pragma_expression_next`, `implication_iff`, `implication_if`). `135` (105 `return_object` + 27 `return_scalar` + 3 `return_array`; 76 distinct rules) in `1.0.16`, whose one new annotation is the `$text` of an escaped macro name before a formal list (`macro_escaped_formals_name_text`). `134` (105 `return_object` + 26 `return_scalar` + 3 `return_array`; 75 distinct rules) in `1.0.15`: the sixteen directive objects moved from `pp_item` to `pp_directive`, `pp_item` and `macro_body_fragment` build their object from it and from `macro_fragment_text` (fourteen objects), and four fragment texts are `$text` rules. This line read `126` in the `1.0.15` release as first committed; corrected 2026-11-10 (`PGEN-SV-CORPUS-GRAD-0487`). `126` (101 `return_object` + 22 `return_scalar` + 3 `return_array`; 69 distinct rules) from `1.0.12` to `1.0.14`, whose one new annotation is the `$text` of a usage's actuals continued over lines; `125` since `1.0.11`, which adds the default groups, the carried terminators and `blank_line_text`; `1.0.10`'s one new rule `tolerated_formal_newline` is layout inside `formal_ws`; `1.0.9` adds the group fallback (`pp_group_item`, `pp_malformed_directive`, `group_lexical_line`), the lexed text run (`text_run`), the 2023 expression (`ifdef_paren_expression` … `implication_op`), the parameter macro usages (`p_macro_usage`, `line_macro_usage`), `p_time_literal` / `p_pull_drive`, the escaped-formals define, `macro_simple_name` and the macro-text runs, and removes `condition_expr` / `condition_atom` / `condition_text`, `pull_drive` and `time_literal`. `1.0.8` was `100` over 46 rules.
- Current grammar family label:
  - `systemverilog_preprocessor`
- Per-family mdBook:
  - `docs/systemverilog_preprocessor_parser_book/` (HTML built locally at `docs/systemverilog_preprocessor_parser_book-html/`, a build output that is not in Git)
- Per-family gate:
  - `make -C rust SHELL=/opt/homebrew/bin/bash systemverilog_preprocessor_parser_book_gate`
- Derived sections:
  - the grammar quotes and the annotation totals below are rendered from the grammar and the manifest when the svpp
    book is built, in its chapter *Integration Contract* (`docs/systemverilog_preprocessor_parser_book/src/integration-contract.md`
    includes this file). In this file each is its two marker lines, with nothing between them: a section a script
    writes is not kept in Git (`REPO-HYGIENE.3` item 9). Read the rendered contract in the built book, or run
    `python3 scripts/mdbook_derived_blocks.py expand docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md`.
- Per-family ast-shape-contract manifest:
  - `rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json`

## Maintenance Update — the engine of SystemVerilog `1.0.257` changes this parser's code, and nothing a consumer reads (`PGEN-SV-AST-SHAPE-FIDELITY-0019`; release/contract/schema versions UNCHANGED)

- **What changed.** `ENGINE-UNIVERSAL-SERVICES.189`: an inline group's first alternative no longer takes its rule's
  template. The generated parser of this family is 2,304 bytes longer.
- **What a consumer reads does not change.** Over the SystemVerilog corpus (16,251 files, `sv_2017`), `1.0.30` before and
  after the change accept the same 16,156 files and give the same tree for each (measured on the two release
  probes).
- **Instructions per parse**, on the corpus's eight largest files (0.67 to 1.9 MB): −0.09 % to +0.36 %. The small files
  are not read: their counts are mostly the process's start, and they parted by up to ±4.5 % between the probes.
- **For a consumer:** nothing to do.

## Maintenance Update — an AST dump of a deep input no longer ends the host process (`PGEN-ENGINE-UNIVERSAL-SERVICES-0222`; embedding API `2.4.1`; release/contract/schema versions UNCHANGED)

- **What was wrong (ledger `SVPP-0076`).** A parse runs on a thread of its own and refuses what is too deep for it. Its AST dump did not:
  the tree went back to the calling thread and was copied, written and freed there by recursion. `` `ifdef `` nested 800 times ended the process on a
  thread of 2 MiB (debug build, the ledger entry has the date and the reading). Without a dump nothing of the kind was found.
- **Now** the dump is encoded where the parse ran. No verdict, tree or dump byte changes, and no call changes its form.
- **For a consumer:** nothing to do. A thread of 2 MiB is enough to ask for a dump; `rust/docs/EMBEDDING_API_CONTRACT.md` states it.

## Schema Versioning

The systemverilog_preprocessor parser carries two version axes:

1. **Parser release version** (`1.0.30`). Tracks the parser library's release identity.
2. **AST-dump schema version** (`15`). Tracks the AST output shape. Schema `15` (first release `1.0.26`) reads a define in a conditional's group that does not parse to the end of its logical line, and a 1364-2005 `` `\`"... `` as one escaped name (see the schema-`15` row). Schema `14` (first release `1.0.25`) reads a string literal between two `` `""" `` as one text fragment (see the schema-`14` row). Schema `13` (first release `1.0.23`) ends an escaped name before a backslash-newline (see the schema-`13` row). Schema `12` (first release `1.0.22`) reads a string literal continued over a line in macro text as one lexeme, and a backslash before a line end as a continuation wherever it stands (see the schema-`12` row). Schema `11` (first release `1.0.21`) reads a macro string as the string it builds and adds the fragment kind `triple_stringize` (see the schema-`11` row). Release `1.0.20` kept schema `10`: it changes which texts are accepted under the 1800-2023 profiles and the tree of none that was accepted before. Schema `10` (first release `1.0.19`) nests a parenthesis inside brackets or braces in a default value (see the schema-`10` row). Schema `9` (first release `1.0.17`) holds every byte of an accepted file in a field, by added fields only (see the schema-`9` row). Schema `8` (first release `1.0.11`) carries what the tree dropped and adds the default groups (see the schema-`8` row). Schema `7` (first release `1.0.9`) adds the per-edition profiles and corrects five trees (see the schema-`7` row). Schema `6` (first release `1.0.8`) derives every clause-22 directive and corrects three trees (see the schema-`6` row). Schema `5` (first release `1.0.7`) is the `SVPP-0004` macro-default balanced-parentheses correction. Schema `4` (first release `1.0.5`) annotated `condition_text -> $text`; release `1.0.6` kept schema `4`. Schema `3` spanned releases `1.0.3`–`1.0.4`.

| Schema version | First parser release | Notable changes |
|---|---|---|
| 15 | 1.0.26 | **A define in a conditional's group is read as it would extend compiled (`SV-CORPUS-GRAD.13c.2v.68`); 1364-2005 has no `` `\`" `` (ledger `SVPP-0067`).** Breaking for two shapes. (1) In a conditional's group a define that `pp_define` does not derive is `group_define_line`, one `malformed_directive` to the end of its logical line: a backslash immediately before the line end carries it onto the next line and is no character of an escaped name, and its text reads the edition's macro-text tokens. `` `define 9 \ `` and `y` on the next line are one `malformed_directive` whose `text` holds both lines; schema `14` held a `malformed_directive` `` `define 9 \ `` and a `non_directive_line` `y`. (2) Under `verilog_2005` a grave accent, a backslash, a grave accent and a quotation mark begin an escaped name that runs to white space (1364-2005 §3.7.1): `` `define M `\`"abc" `` holds one `macro_reference` `` `\`"abc" ``, where schema `14` held `` `\` `` and a `text` `"abc"`. Verdicts move with them (the release's highlights). No corpus tree moves: every accepted file's tree is byte-identical to release `1.0.25`'s under the four profiles (the release's census of the parser over the corpus). |
| 14 | 1.0.25 | **A string literal between two `` `""" `` is a string literal (`SV-CORPUS-GRAD.13c.2v.65`; ledger `SVPP-0064`).** Breaking for one shape, under the 1800-2023 profiles: between two `` `""" `` a string literal is one `text` fragment, as it is between two `` `" `` since `1.0.21`: `` `define T `"""a "(b)" c`""" `` holds `triple_stringize`, one text `a "(b)" c`, `triple_stringize`, where schema `13` held the texts `a "` and `b` and `" c` with an `lparen` and an `rparen` between them. 1800-2023 §22.5.1: "the use of \" or \"\"\" always starts a string literal and shall have a corresponding terminating delimiter". Verdicts that move: a define whose text is split across a string literal is refused (`SVPP-0063`, every profile; `SVPP-0064`, a quotation mark between two `` `""" `` that nothing closes). Under `sv_2017` two corpus files move to refused, under `sv_2023` one; no corpus tree moves. 185 annotations on 95 rules. |
| 13 | 1.0.23 | **An escaped name ends before a continuation (`SV-CORPUS-GRAD.13c.2v.58`; ledger `SVPP-0055`).** Breaking for one shape: an escaped name in a define that a backslash-newline follows directly. `` `define M `\a\ `` and a line after it hold a `macro_reference` with the text `` `\a ``, a `line_continuation` and the next line's fragments, where schema `12` held one `macro_reference` with the text `` `\a\ `` and ended the define at that line. The macro's own name reads the same way: for `` `define \a\ `` the `name` is `\a` and the body opens with a `line_continuation`, where schema `12` had the name `\a\` and no body. A backslash inside the name, and one that white space other than a line end follows, is a character of the name as it was. Every other tree is the one schema `12` built. No corpus define writes an escaped name directly before a backslash-newline (0 of 16,336 files), so no corpus tree moves. |
| 12 | 1.0.22 | **A backslash in macro text (`SV-CORPUS-GRAD.13c.2v.54`; ledger `SVPP-0049`, `SVPP-0050`).** Breaking for two shapes. (1) A string literal of macro text that a backslash-newline continues is one lexeme of its `text` fragment: `` `define S "FOO \ `` and, on the next line, `BAR (a, b) "` hold one `text` fragment, where schema `11` held the text `"FOO `, a `line_continuation` and, for the later line, texts, an `lparen`, a `comma` and an `rparen`. (2) A backslash immediately before a line end is a `line_continuation` wherever it stands: after `` `define M a \\ `` the define continues on the next line and its text holds one backslash, where schema `11` ended the define at that line with a text of two. Not breaking, and new: a backslash before anything else begins an escaped name, to white space or to a backtick that begins a token, and a quotation mark, `//` and `/*` inside it are characters of the `text` fragment. Verdicts that move: `` `define C \a/* `` is accepted (it was refused as left inside a comment); a define whose continued string literal holds a lone backtick on a later line is accepted; a define that ends in two backslashes and is followed by an `` `else `` line is accepted (the line is macro text); `` `define T \a` t `` is accepted (a backtick that begins no token is a character of the name). No corpus tree moves and no corpus verdict: the corpus's one define that continues a string literal over a line (Verilator's `t_preproc.v`, the define `MULQUOTE`) stands in a file the parser refuses earlier, for a macro string outside macro text. 181 annotations on 92 rules, unchanged. |
| 11 | 1.0.21 | **Macro text is read by its tokens (`SV-CORPUS-GRAD.13c.2v.50`, `.13c.2v.52`; ledger `SVPP-0040`, `SVPP-0044`).** Breaking for two shapes. (1) Under every 1800 profile a macro string is read as the string it builds: between a `` `" `` and the `` `" `` that closes it, `//` and `/*` are text of the fragments there and open no comment, and the layout before a fragment there is white space alone: `` `define URL(x) `"http://x/y`" `` holds `stringize`, text, `colon`, text, `stringize`, where schema `10` held one `stringize` and a text fragment `` //x/y`" ``, a comment that took the closing token. A `` `" `` that nothing closes is read as before. (2) Under the 1800-2023 profiles `` `""" `` is one fragment of the new kind `"triple_stringize"` (schema `10`: a `stringize` and two quotation marks in a text fragment), and a triple-quoted string in macro text is one lexeme of its text fragment, across lines. A walker that switches on a fragment's `kind` adds the new kind. Verdicts that move: `` `define G(x) `"x/*.sv`" `` is accepted (was refused: an open block comment); under the 1800-2023 profiles the standard's `` `define TEST """ `` example of §22.5.1 is accepted, and `` `define X """3" `` is refused (three quotation marks that nothing closes). No corpus tree and no corpus verdict moves (the 1,765 files that hold a define, and the bank). 181 annotations on 92 rules. |
| 10 | 1.0.19 | **A list closes where the preprocessing service closes it (`SV-CORPUS-GRAD.13c.2v.45`, `.13c.2v.46`, `.13c.2v.47`; ledger `SVPP-0035` – `SVPP-0037`).** Breaking for one shape: in a macro's default value, a parenthesis inside brackets or braces opens a nested group, as it does outside every pair: `x[f(1)]` holds a `square_group` whose atoms are the text `f` and a `paren_group`, where schema `9` held the text atoms `f`, `(`, `1`, `)`. A walker that handles `paren_group` wherever it meets one reads the new tree; one that expects only text inside a `square_group` or a `curly_group` does not. No corpus default holds the shape (0 of 1,519). Corrected trees, on texts the service refuses or reads otherwise: under `verilog_2005` and `sv_2017` a parameter usage whose bracket is closed on a later line and whose list never closes has no `arguments` (was the text up to the `)` inside the pair); an opening bracket, brace or quote that nothing closes, and a comment opener, keep a list or a default open, so `` `define T(a = [) a `` is refused (was one formal); under those two profiles a string continued by a backslash-newline is one string inside a list that may cross lines. One new annotation, on `macro_usage_arguments_line`. |
| 9 | 1.0.17 | **The tree holds every byte of an accepted file (`SV-CORPUS-GRAD.13c.2v.35`; ledger `SVPP-0032`).** Additive only: no field that existed changed, so a walker that reads fields by name reads what it read. New fields: `keyword` and `end` on every directive and on every conditional branch; `endif` on a conditional (`{keyword, tail, end}`); `token` on `if_branch.keyword` and on an `` `unconnected_drive `` value; `slash` on `` `timescale ``; `assign` on a pragma `keyword_value`, `comma` on a pragma expression or a formal after the first, `open` / `close` on a pragma list value; `open` / `close` / `operator_token` in an 1800-2023 condition; `formals_open` / `formals_close` on a `` `define `` with a formal list, `name_end` on its escaped-name form; `lead` on a macro usage that is a `` `line `` parameter. A consumer that compares whole objects, or counts an object's keys, re-pins. Held by a round trip that rebuilds each corpus file's text from its tree. |
| 8 | 1.0.11 | **The carrier holds the bytes it dropped, the file's end belongs to the grammar, and a macro default closes where §22.5.1 says (`SV-CORPUS-GRAD.13c.2v.22`; ledger `SVPP-0017` – `SVPP-0021`).** Additive: `end` on a text run, a `malformed_directive` and a `define` (the terminator as a string); `body` on `blank_line`, `celldefine`, `endcelldefine` and on the nine fragment kinds and four default-atom kinds that had none (`[trivia, spelling]`); `text` on `blank`; `open` / `close` on `paren_group`; the default-atom kinds `square_group` and `curly_group`. Changed without losing a byte: an `inline_trivia` slot holds one string where it held several (`[" ", "/* c */", " "]` is now `[" /* c */ "]`; join it, as the list always promised); a file whose last bytes are layout with no newline gains a final `blank_line`. Verdicts: `` `undef `` and the `` `ifdef `` family accept an escaped name; a default may hold a comma or `)` inside a matched pair or an escaped identifier; `` `define W(a = x[1) ] `` is refused, its `)` the pair's. |
| 7 | 1.0.9 (also spans 1.0.10) | **Per-edition profiles, lexed passthrough text, directives anywhere on a line, and five corrected trees (`SV-CORPUS-GRAD.13c.2v.8` – `.14`; ledger `SVPP-0010` – `SVPP-0014`).** Breaking for conditionals and macro text: an `` `elsif `` branch is `{macro, tail, items}` (was `{condition: {atoms}}`); a conditional's `tail` holds only a trailing comment; a group line that does not parse is a `malformed_directive` item; a condition may be a `macro_usage` or (under `sv_2023`) an `expression`; a directive in macro text is a `directive` fragment; a formal list never falls back to an object-like define; a `non_directive_line` may end before a mid-line directive. See [Editions and Profiles](#editions-and-profiles-release-109) and [Resolved Defects — SVPP-0010 … SVPP-0014](#resolved-defects--svpp-0010--svpp-0015-and-the-ordered-gaps-fixed-in-release-109-schema-6--7). |
| 6 | 1.0.8 | **Every IEEE 1800 clause-22 directive, a line that opens with a macro usage, and three corrected trees (`SV-CORPUS-GRAD.13c.2v.1` – `.7`; ledger `SVPP-0005` – `SVPP-0009`).** Found by the first corpus reading of this parser (`docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/`): the generated parser refused **4,477 of 16,336** SystemVerilog corpus files at `1.0.7`, 4,182 of them at a line that OPENS with a text macro usage. **Additive:** `pp_item` kinds `resetall`, `undefineall`, `unconnected_drive` (`{drive: {kind: "pull0"\|"pull1"}, comment}`), `nounconnected_drive`, `pragma` (`{name, expressions, comment}`, Syntax 22-8's `keyword_value` / `keyword` / `value` forms and nested lists), `line` (`{number, filename, level}`), `begin_keywords` (`{version, comment}`), `end_keywords`; `include_path` kind `macro` (`{name, arguments}`); a `non_directive_line` may open with a macro usage. **Breaking (the bump):** a backslash-continued define body is ONE define with `{kind: "line_continuation"}` fragments (was cut at its first line, the rest stray passthrough items — `SVPP-0006`); `` `define M (x) y `` is object-like (was function-like — `SVPP-0008`); a plain string literal and a `//` comment are each one `text` fragment of macro text, and `` `\`" `` is `{kind: "escaped_quote"}` (`SVPP-0009`); `` `include "a.sv" x `` is REFUSED (was accepted — `SVPP-0007`); the branch indices of `pp_item` and `macro_body_fragment` shift. Measured with `census.py --before` the `1.0.7` probe: rejections `4,477 → 64` (every one adjudicated), zero `pass → fail`, 11,790 of the 11,859 previously accepted trees byte-identical and the 69 that moved each explained (38 continuation, 31 string atom). Inventory `68 → 100`, distinct rules `31 → 46`. |
| 5 | 1.0.7 | **`SVPP-0004` macro-default balanced-parentheses correction (breaking for the buggy shapes, `GRAMMAR-WELLFORMED.H.9`; found by the `H.7.2` plannable-rule reach pass).** Per IEEE 1800 §22.5.1, macro default text may contain a comma or right parenthesis only *inside a balanced pair of parentheses* — but `macro_default_atom` modeled parens as bare `{kind:"lparen"}`/`{kind:"rparen"}` atoms, and the possessive `macro_default_atom+` swallowed the FORMALS' closing `)`. Consequence: a default on the **last** formal (`` `define M(a=x) y`` — legal SV; the LRM's own examples use it) made `macro_formals` fail, the `macro_formals?` optional backtracked to empty, and the directive mis-parsed to `formals: []` with the whole `(a=x) y` as macro-*body* fragments. Fixed by the LRM-faithful balanced group: `macro_default_paren_group := lparen macro_default_group_atom* rparen -> {kind: "paren_group", atoms: $2}` with `macro_default_group_atom := macro_default_atom -> $1 \| comma -> {kind: "comma"}` replacing the bare paren alternatives — an unbalanced `)` now correctly terminates the default, and commas are legal inside the group (and only there), both exactly per the LRM sentence. **Two consumer-visible shape changes (hence the schema bump):** (1) default-on-last-formal inputs now produce structured `formals` (e.g. `` `define M(a=x) y`` → `formals: [{name:"a", default:[…text "x"]}]`, body `"y"`) instead of the buggy empty-formals/body-text shape; (2) paren-bearing defaults that DID parse before (e.g. `a=(x),b`) now surface one `{kind:"paren_group", atoms:[…]}` atom instead of flat `lparen`/`rparen`/text atoms, and commas inside the group surface as `{kind:"comma"}` atoms (e.g. `a=(x,y)` → `paren_group{text "x", comma, text "y"}` — previously REJECTED-as-formals entirely). Annotation inventory `67 → 68` (adds `macro_default_paren_group` + the two `macro_default_group_atom` branches; removes the two bare paren branch annotations); distinct rules `29 → 31`. Verified by the decisive repro pair (`a=x` last-formal vs `a=x,b`), the svpp certificate-coverage sweep **`fully_certified=true` + `sample_parse_failures=0` at ALL 32 seeds 0–31** (this fix closed the 7 residual seeds), `sv_preprocessor_zero_plausible_gap_proof_gate` GREEN, and the new `macro_default_on_last_formal` sample in `systemverilog_preprocessor_v1.json`. Tracked `SVPP-0004` (`docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`). |
| 4 | 1.0.5 (also spans 1.0.6) | **`1.0.6` addendum — `SVPP-0003` `condition_text` comment-awareness fix (schema-neutral, non-breaking, `GRAMMAR-WELLFORMED.H.5.5`).** `` condition_text := inline_trivia /[^`(),?:!\|&\r\n]+/ `` was **not comment-aware**: its content regex ate a comment's `/*` (both `/` and `*` are in its class) then halted at an operator char (`(`,`)`,`?`,`:`,`!`,`\|`,`&`) or backtick *inside* the `block_comment`, so `condition_expr` could not span the comment and a valid `` `ifdef``/`` `elsif`` condition containing such a comment (e.g. `` `elsif x /* a \|\| b */``) was wrongly rejected at `1.0.5` — the outer `pp_conditional` then could not close. Fixed in `1.0.6` by making the rule comment-aware with the proven `macro_body_text`/`macro_default_text` idiom (`` /(?:\/\*([^*]\|\*+[^*\/])*\*+\/\|[^`(),?:!\|&\r\n])+/ `` — the `/*…*/` alt tried FIRST so a `/*` opener is consumed atomically; the unchanged char-branch still excludes the operators/backtick so they still split as their own atoms) AND **dropping the rule's now-redundant leading `inline_trivia`** (the comment-alt + char-class already admit comments/whitespace; keeping it would re-consume, as trivia, a comment the generator emits as content, breaking round-trip on a comment-only condition). **No schema bump**: `condition_text` stays `-> $text`, the annotation inventory is unchanged (67/29), and every input that parsed at `1.0.5` yields a byte-identical AST at `1.0.6` (the `$text` matched-SPAN is identical whether `inline_trivia` or the regex consumes a leading space — empirically `` `elsif abc`` → `body:" abc"` unchanged) — only previously-*erroring* comment-bearing conditions now succeed with the standard `{kind:"text", body}` shape (strictly more permissive). Tracked `SVPP-0003` (`docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`); locked by the `condition_comment_special_char` sample in `systemverilog_preprocessor_v1.json`. **`1.0.5` (original schema-`4` change) — `condition_text` annotated `-> $text` (consumer-visible, `GRAMMAR-WELLFORMED.H.5.1.3.2`).** `` condition_text := inline_trivia /[^`(),?:!\|&\r\n]+/ `` previously had **no** return annotation, so it produced the raw `inline_trivia`+content envelope; a `condition_atom` text atom `{kind:"text", body:$1}` therefore surfaced `body` as that envelope (e.g. for `` `elsif abc`` → `body` was `[[" "], "abc"]`). It now declares `-> $text`, so `body` is the **flat matched-text string** (`" abc"`). This realizes the long-anticipated "annotate the literal-text runs" schema milestone for `condition_text` specifically — `condition_text` is a flexible **same-line** `condition_atom+` list element (its grammatical successors are excluded-delimiter atoms that self-delimit, or another text run that merges harmlessly), so it needs no line terminator; the line-oriented runs `directive_tail` / `non_directive_text` (which DO need a terminating newline) deliberately remain raw-envelope. **Why now:** the un-annotated rule made PGEN's stimuli generator inject a spurious trailing `\n` after a generated `condition_text` (its `\n`-excluding content class drove the word-boundary trailing guard to emit a newline), which prematurely ended a `` `elsif`` line and stranded a following `` `"`` stringize at a `pp_item` boundary — the lone svpp certificate-coverage `sample_parse_failures` residual. The `$text` annotation marks the rule one atomic lexical span (LEXICAL-ANNOTATIONS.6), which suppresses that trailing guard. Generator-faithfulness fix expressed declaratively at fix-hierarchy Level 1 (no engine change). **Result:** svpp `--report-certificate-coverage` `sample_parse_failures` `1 → 0` (deterministic, seeds 0 and 7); annotation count `66 → 67` (the new `return_scalar`); distinct annotated rules `28 → 29`. Same accept set (no grammar acceptance change — only `condition_text`'s emitted shape). Gate-locked by the `condition_text` `return_scalar` entry in `systemverilog_preprocessor_v1.json`. |
| 3 | 1.0.3 (also spans 1.0.4) | **`1.0.4` addendum — `SVPP-0002` macro-comment correctness fix (schema-neutral, non-breaking).** `macro_default_text` / `macro_body_text` were `` := inline_trivia /[^`(),?:\r\n]+/ `` — the content regex was **not comment-aware**, greedily eating a `/*` then halting at a backtick *inside* the `block_comment`, so valid SystemVerilog with a backtick inside a comment in a macro body / function-macro default (e.g. `` `define X a /*`*/ ``) was wrongly rejected at `1.0.3`. Fixed in `1.0.4` by making both rules comment-aware (`` /(?:\/\*([^*]\|\*+[^*\/])*\*+\/\|[^`(),?:\r\n])+/ `` — the proven `systemverilog.ebnf` `timeunit_separator_trivia`/`block_comment` idiom): a `/* … */` comment is matched atomically (its internal backtick no longer splits the run); the unchanged `` [^`(),?:\r\n] `` branch still excludes a bare backtick. **No schema bump**: the rules are un-annotated, the annotation inventory is unchanged (66/28), and every input that parsed at `1.0.3` yields a byte-identical AST at `1.0.4` — only previously-*erroring* inputs now succeed with the standard `{kind:"text", body:$1}` shape (strictly more permissive). Tracked `SVPP-0002` (`docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`); locked by the `macro_body_comment_backtick` sample in `systemverilog_preprocessor_v1.json`. **`1.0.3` (original schema-`3` change — `macro_formals` Category-A AST-shape correction, POST-SV-AUDIT, consumer-visible):** `macro_formals` no longer exposes the raw `{first, rest}` iteration envelope — the POST-SV-AUDIT.2.1 audit (`PGEN-POST-SV-AUDIT-0002`) found `macro_formals := lparen macro_formal (comma macro_formal)* rparen -> {first: $2, rest: $3}` was a static-conclusive Category-A raw-envelope misuse: `rest` surfaced the raw `[[comma, macro_formal], …]` separator envelope, forcing every consumer to walk past the `comma` separator. Corrected to the canonical extraction-spread `macro_formals := lparen macro_formal (comma macro_formal)* rparen -> [$2, $3::2*]` (drop the semantically-irrelevant `comma`; emit a clean flat `macro_formal` list — the `object_properties` reference idiom). For input `` `define M(a, b, c) a+b+c `` `pp_define.formals` was the raw `{"first": {"default": [], "name": [[], "a"]}, "rest": [[[[], ","], {"default": [], "name": [[" "], "b"]}], [[[], ","], {"default": [], "name": [[" "], "c"]}]]}` envelope; it is now the clean list `[{"default": [], "name": [[], "a"]}, {"default": [], "name": [[" "], "b"]}, {"default": [], "name": [[" "], "c"]}]` of `macro_formal` `{name, default}` objects. No `<invalid_sequence_access>` (this is a clean Category-A shape improvement, **not** the inline-alternation-`$N` corruption class of `SVPP-0001`). Surface counts **unchanged** (66 annotations / 28 distinct rules): `macro_formals` is still one rule / one annotation — only its `annotation_type` changed `return_object` → `return_array` and `normalized_text` `{first: $2, rest: $3}` → `[$2, $3::2*]`, so the surface is now **65 `return_object` + 1 `return_array`** (was all 66 `return_object`). Same accept set (no grammar acceptance change — only the annotation form). Gate-locked. |
| 2 | 1.0.2 | **SVPP-0001 correctness fix (breaking).** `pp_if_branch.keyword` no longer emits the malformed `"<invalid_sequence_access>"` object for `` `ifdef`` / `` `ifndef`` conditional input. The inline alternation `(kw_ifdef \| kw_ifndef)` that was the lead element of `pp_if_branch` (and corrupted the positional model so the bare `keyword: $1` mis-recursed) is lifted into a **named** rule `pp_if_keyword := kw_ifdef -> {kind: "ifdef"} \| kw_ifndef -> {kind: "ifndef"}`, mirroring the proven `systemverilog.ebnf` op-chain / `rtl_const_expr` RTL-CE-Slice-2 idiom. `pp_if_branch`'s annotation is **unchanged** (`{keyword: $1, macro: $2, tail: $3, items: $5}`); only `$1` now binds the clean named rule, so `if_branch.keyword` is now `{kind: "ifdef"}` (or `{kind: "ifndef"}`) — a real typed polarity discriminator. Annotation count `64 → 66` (the 2 new `pp_if_keyword` `return_object` branches); distinct rules `27 → 28` (the new `pp_if_keyword`). All annotations remain `return_object`. Same accept set (no grammar acceptance change — purely the alternation lift + its 2 branch annotations). Gate-locked. |
| 1.0.0 | 1.0.1 | **SVPP-Slice-1** — initial 64-annotation baseline. pp_item dispatch (10 kinds), 7 directive shapes (define/undef/include/timescale/default_nettype/celldefine/endcelldefine), include_path/nettype_value/time_literal, conditional-compilation tree (5 nodes), condition_expr/condition_atom (12 kinds), macro_formals/formal/default_value/default_atom (8 kinds) / body/body_fragment (9 kinds), passthrough lines. **NOTE:** the `pp_if_branch.keyword` shape in this baseline was defective (`SVPP-0001`, the inline-alternation-`$N` `"<invalid_sequence_access>"` malformation) — see schema `2` for the correction. |
| 0.1.0 | 1.0.0 | Foundation baseline. Grammar (`grammars/systemverilog_preprocessor.ebnf`) with the `systemverilog_preprocessor_file -> {type, items}` root only. AST dump is the recursive-envelope shape across all other rules. |

## Resolved Defects — `SVPP-0001` (fixed in release 1.0.2, schema 2)

- **`SVPP-0001` — `pp_if_branch.keyword` `<invalid_sequence_access>`
  (`Released`, fixed in parser release `1.0.2` / schema `2`).**
  *Historical (release `1.0.1`, schema `1`):* for `` `ifdef`` /
  `` `ifndef`` conditional input, `items[].body.if_branch.keyword`
  surfaced a malformed nested object containing three
  `"<invalid_sequence_access>"` strings instead of the keyword token.
  Root cause: `pp_if_branch := (kw_ifdef | kw_ifndef) macro_name … ->
  {keyword: $1, …}` bound `$1` to an **inline alternation group**, the
  same emit-time defect class fixed for `rtl_const_expr` in
  RTL-CE-Slice-2 (and tracked for `rtl_frontend` / `vhdl`
  `binop_chain`). The `` `define`` / non-conditional surface was
  unaffected. **Fix (proven RTL-CE-Slice-2 / `systemverilog.ebnf`
  idiom):** the inline alternation is lifted into a **named** rule
  `pp_if_keyword := kw_ifdef -> {kind: "ifdef"} | kw_ifndef -> {kind:
  "ifndef"}`; `pp_if_branch`'s annotation is unchanged
  (`{keyword: $1, …}`) but `$1` now binds the clean named rule. The
  parser is regenerated and the corrected shape is machine-locked. For
  input `` `ifdef X\n`define A 1\n`else\n`define B 2\n`endif\n`` the
  fixed `if_branch.keyword` is now `{kind: "ifdef"}` (would be
  `{kind: "ifndef"}` for an `` `ifndef`` guard) — a real typed polarity
  discriminator with **no** `<invalid_sequence_access>` anywhere.
  Consumers read the conditional polarity directly from
  `if_branch.keyword.kind`; the guard macro stays at the outer
  `if_branch.macro`. The honest pre-fix history is kept in the
  [Schema Versioning](#schema-versioning) table (schema `1.0.0` row) and
  the conditional worked example's schema-`2` transition note; tracked
  (status `Released`) in `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`
  (`SVPP-0001`). Documented in
  [the conditional worked example](https://github.com/rdje/pgen/blob/main/docs/systemverilog_preprocessor_parser_book/src/examples-conditional.md).

## Resolved Defects — `SVPP-0002` (fixed in release 1.0.4, schema unchanged 3)

- **`SVPP-0002` — macro body / default-value content rules were not
  comment-aware; valid SystemVerilog with a backtick inside a block
  comment in a macro body or function-macro default was wrongly
  rejected (`Released`, fixed in parser release `1.0.4`, AST-dump
  schema **unchanged** `3`).**
  *Historical (releases `1.0.1`–`1.0.3`):* `macro_default_text` and
  `macro_body_text` were `` := inline_trivia /[^`(),?:\r\n]+/ ``. That
  content regex excludes a backtick **and is not comment-aware**, so
  it greedily consumed a comment's opening `/*` then halted at a
  backtick *inside* the `block_comment`, splitting it; nothing could
  resume at the dangling `` `*/ ``, so `macro_body+` /
  `macro_default_value+` ended short and `pp_define` could not reach
  `newline`. Repro (against `1.0.3`):
  `printf '`define X a /*`*/\n' | parseability_probe --parse
  systemverilog_preprocessor /dev/stdin` → "Parser did not consume
  full input". The byte-identical input without the backtick parsed;
  the defect did not reproduce outside the macro body/default region.
  A comment is lexically transparent, so this was **valid SV wrongly
  rejected**. Pre-existing (the rules predate `SVPP-0001` /
  POST-SV-AUDIT.2.1; not campaign-caused — proven generatively inert
  by `PGEN-SV-EXH-PROOF-0005`/`-0006`); surfaced by the SV-EXH-PROOF.2.3
  preprocessor closed-loop.
  *Fixed (`1.0.4`):* both rules made comment-aware —
  `/(?:\/\*([^*]|\*+[^*\/])*\*+\/|[^`(),?:\r\n])+/` (the proven
  `systemverilog.ebnf` `timeunit_separator_trivia` / `block_comment`
  idiom, no lookahead). A `/* … */` comment is matched **atomically**
  by the leading alternative; the unchanged `[^`(),?:\r\n]` branch
  still excludes a bare backtick (so `macro_token_paste` /
  `macro_stringize` / `macro_reference` still split real
  `` ` ``-tokens). Accepts strictly more, narrows nothing; the rules
  are un-annotated so the annotation inventory is unchanged (`66`/`28`)
  and every previously-parseable input yields a byte-identical AST —
  hence **no schema bump** (schema `3` spans `1.0.3`–`1.0.4`). Tracked
  (status `Released`) in
  `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` (`SVPP-0002`);
  locked by the `macro_body_comment_backtick` sample in
  `rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json`
  and `make -C rust SHELL=/opt/homebrew/bin/bash
  systemverilog_preprocessor_parser_book_gate`.

## Resolved Defects — `SVPP-0003` (fixed in release 1.0.6, schema unchanged 4)

- **`SVPP-0003` — the `` `ifdef``/`` `elsif`` condition content rule
  `condition_text` was not comment-aware; a valid SystemVerilog
  condition containing a block comment with an operator char or
  backtick inside it was wrongly rejected, and the enclosing
  `pp_conditional` then could not close (`Released`, fixed in parser
  release `1.0.6`, AST-dump schema **unchanged** `4`).** This is the
  direct sibling of `SVPP-0002`: `condition_text` was simply missed by
  the SV-EXH-PROOF.2.3.1 comment-awareness slice that fixed
  `macro_body_text` / `macro_default_text`.
  *Historical (releases `1.0.1`–`1.0.5`):* `condition_text` was
  `:= inline_trivia /[^`(),?:!|&\r\n]+/`. That content regex admits
  `/` and `*` but is **not comment-aware**, so it greedily consumed a
  comment's opening `/*` then halted at an operator char
  (`(`,`)`,`?`,`:`,`!`,`|`,`&`) or backtick *inside* the
  `block_comment`. `condition_expr := condition_atom+` could not span
  the comment (no atom matches a bare operator char mid-run), so the
  `` `elsif`` failed and the outer `pp_conditional` never reached its
  `` `endif`` closer. Repro (against `1.0.5`):
  `printf '`ifdef A\n`elsif x /*|*/\n`endif\n' | parseability_probe
  --parse systemverilog_preprocessor /dev/stdin` → "Parser did not
  consume full input". The byte-identical input with a comment that has
  **no** operator char (`/*z*/`) parsed. A comment is lexically
  transparent, so this was **valid SV wrongly rejected**. Surfaced by
  the `GRAMMAR-WELLFORMED.H.5.5` certificate-coverage multi-seed sweep
  (the stimuli generator as a bug-finding oracle): `sample_parse_failures`
  was `1` at seeds 3/6/10/12/14/15 of the 0–15 sweep, the canonical
  seed 0 being clean (so the project gates passed).
  *Fixed (`1.0.6`):* `condition_text` made comment-aware with the
  proven `SVPP-0002` idiom —
  `/(?:\/\*([^*]|\*+[^*\/])*\*+\/|[^`(),?:!|&\r\n])+/` (the `/*…*/` alt
  tried FIRST so a `/*` opener is consumed atomically; the unchanged
  `[^`(),?:!|&\r\n]` branch still excludes the operator/backtick chars
  so they still split as their own `condition_atom`s) — **and dropping
  the rule's now-redundant leading `inline_trivia`**. The drop is the
  decisive second half: with the comment-aware regex alone, the
  generator could emit a comment-only `condition_text`, but the rule's
  own leading `inline_trivia` re-consumed it as trivia on reparse,
  stranding a comment-only condition the parser could not re-derive
  (`condition_expr` needs ≥1 atom). The comment-alt + char-class
  already admit comments/whitespace, so dropping `inline_trivia` makes
  generation round-trip self-consistent without changing the `$text`
  matched-SPAN of any previously-parseable input (`` `elsif abc`` →
  `body:" abc"`, leading space preserved). Accepts strictly more,
  narrows nothing; `condition_text` stays `-> $text`, the annotation
  inventory is unchanged (`67`/`29`), and every previously-parseable
  input yields a byte-identical AST — hence **no schema bump** (schema
  `4` spans `1.0.5`–`1.0.6`). Tracked (status `Released`) in
  `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` (`SVPP-0003`);
  locked by the `condition_comment_special_char` sample in
  `rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json`,
  the svpp certificate-coverage `sample_parse_failures=0` across seeds
  0–31, and `make -C rust SHELL=/opt/homebrew/bin/bash
  systemverilog_preprocessor_parser_book_gate`.

## Resolved Defects — `SVPP-0004` (fixed in release 1.0.7, schema 4 → 5)

- **Defect:** a macro default argument on the **last** formal mis-parsed. `` `define M(a=x) y`` — legal
  IEEE 1800 §22.5.1 (the LRM's own examples place defaults on the last formal) — produced
  `formals: []` with the entire `(a=x) y` routed into the macro *body* as fragments
  (`lparen` / text `"a=x"` / `rparen` / text `"y"`), i.e. a wrong-but-accepted AST. A default on a
  NON-last formal (`` `define M(a=x,b) y``) parsed correctly, which is why the defect hid.
- **Root cause:** `macro_default_value := macro_default_atom+` is possessive (PEG), and
  `macro_default_atom` carried bare `lparen`/`rparen` alternatives (meant for nested parens inside
  default text). The atom run therefore swallowed the FORMALS' closing `)`;
  `macro_formals := lparen … rparen` could not close; the `macro_formals?` optional backtracked to
  empty; the parenthesized text re-parsed as macro body. Per the LRM, default text may contain a `,`
  or `)` only "inside a balanced pair of parentheses" — the grammar lacked the balanced-pair model.
- **Fix (grammar-only):** `macro_default_paren_group := lparen macro_default_group_atom* rparen ->
  {kind: "paren_group", atoms: $2}` with `macro_default_group_atom := macro_default_atom -> $1 |
  comma -> {kind: "comma"}` replaces the bare paren alternatives. An unbalanced `)` now correctly
  terminates the default; commas are legal inside the group (and only there); nesting balances
  recursively.
- **How it was found:** the `GRAMMAR-WELLFORMED.H.7.2` plannable-rule reach pass (the stimuli
  generator as a bug-finding oracle) — its probes for the never-witnessed `macro_default_text` rule
  kept re-parsing with the bytes routed elsewhere (`parsed-but-routed-elsewhere`), and chasing that
  verdict produced the decisive AST repro pair.
- **Verification:** repro pair correct (`a=x` last-formal now structured formals; `a=x,b` byte-stable);
  `` `define M(a=(x,y)) z`` → `paren_group{text "x", comma, text "y"}` (the LRM balanced-pair model,
  exactly); svpp certificate-coverage sweep `fully_certified=true` + `sample_parse_failures=0` at ALL
  32 seeds 0–31; `sv_preprocessor_zero_plausible_gap_proof_gate` GREEN; svpp AST shape-contract GREEN
  with the new `macro_default_on_last_formal` sample; full dual-feature lib green; cross-grammar
  cert-coverage untouched (svpp-only edit).
- **Consumer impact:** breaking ONLY for consumers that relied on the two buggy shapes (empty-formals
  body-text for default-on-last-formal; flat `lparen`/`rparen` atoms in paren-bearing defaults) —
  hence schema `4 → 5`. All other inputs are byte-identical.

## Release 1.0.30 / Contract 1.0.30 Highlights — nested conditionals in memory in line with the depth, and a deep text refused (`ENGINE-UNIVERSAL-SERVICES.163`, `.164`, `.178`, `.179`)

- **Memory** (`.163`). Peak footprint of `` `ifdef A0 `` … `` `ifdef A<n-1> ``, `x`, then `n` times `` `endif ``, one parse at a time:

  | Nested conditionals | 100 | 200 | 400 | 800 | 1,600 |
  | --- | --- | --- | --- | --- | --- |
  | `1.0.29` | 16.8 MB | 36.1 MB | 101.6 MB | 308 MB | 1,134 MB |
  | `1.0.30` | 7.3 MB | 10.2 MB | 15.9 MB | 26.2 MB | 48.2 MB |

- **Depth** (`.164`, `.178`). With the parse stack of a 24 GiB host (384 MiB), 105,301 nested conditionals parse in 1.51 s. A deeper
  text is refused with `The text nests deeper than this parse can follow at position …`, exit code `1`, in 0.8 to 1.0 s, through
  `--parse` and `--parse-dump-ast` alike, and never ends the process. The parser's two item loops, which call rule methods
  themselves, ask the parser whether the stack is spent, as each rule entry does.
- **The dump entry's diagnostic** (`.179`): a refusal through `--parse-dump-ast` names the furthest position, as `--parse` does.
- **What did not change.** No annotation and no shape: 189 annotations, schema `15`. The preprocessing service stays `1.1.13`.
- **What a consumer does.** Pin release `1.0.30`; nothing else.

## Release 1.0.29 / Contract 1.0.29 Highlights — a directive is read wherever it stands, and an escaped name holds printable characters (`SV-CORPUS-GRAD.13c.2v.72`, `.73`)

AST-dump schema `15`, unchanged. Preprocessing service `1.1.13`. Five ledger entries are closed: `SVPP-0074` in this parser, and
`SVPP-0073`, `SVPP-0075`, `SVPP-0077`, `SVPP-0078` in the service. None is open.

- **This parser: an escaped name.** An escaped identifier holds "any of the printable ASCII characters … (the decimal values 33
  through 126)" (1800 §5.6.1, 1364-2005 §3.7.1). Every class of the grammar that reads one now names those characters; through
  `1.0.28` it took every character that is no white space. In a block the compiler ignores, `` `\ `` before a vertical tab, the byte
  0x01 or a letter such as `é` is refused, as the standard's own reading has it. Elsewhere the name ends where its characters end.
- **The service: a directive after a comment, in both readers.** `` /* x */ `define W 7 `` defines `W`, and so do `` `undef ``,
  `` `include ``, `` `pragma protect `` and every conditional after a comment. The comment is passed on as text. Through `1.1.12` the whole
  line was passed on and the directive was lost.
- **The service: `` `undefineall ``, in both readers.** It undefines the macros that a `` `define `` of the source defined (1800 §22.5.3: "all
  text macros previously defined" by that directive). A macro given to the service from outside stays.
- **The service's older reader.** It reads a directive after other text on its line, refuses a condition that is no name, and
  evaluates an expression of 1800-2023 §22.6. On all of these it now gives the default reader's text and code.
- **Refused, as the standard says.** `` `include `` after other text ("Only white space or a comment may appear on the same line", §22.4)
  and `` `line `` after a comment or text ("Comments are not allowed on the same line", §22.12), in a group that is compiled.
- **What did not change.** No annotation and no shape: 189 annotations, schema `15`.
- **What keeps it true.** The library test `a_directive_is_read_wherever_it_stands_and_undefineall_undefines`: each text with its
  expansion or code written by hand, under three editions, in both readers. `docs/tasks/artifacts/sv_corpus_grad/what_the_readers_read_apart/` (`run.sh`): 72 of 72
  readings as the standard reads. Six cases more in the bank (273). The bank reads `cases=273 accept=160 reject=113 failures=0` on the release probe.
- **What moves in the corpus.** Over the 16,336 corpus files the parser alone moves nothing: no verdict and no tree under three editions. Through the whole pipeline one file moves, in all three lanes, from refused to accepted: Verilator's own test of `` `undefineall ``, `t_preproc_undefineall.v` (12,707, 12,741 and 12,763 files are accepted now under `sv_2017`, `sv_2023` and `sv_2023_tolerant`).
- **What a consumer does.** Pin release `1.0.29`; schema `15` is unchanged. A source with a directive behind a comment is expanded
  now: if you had moved such comments to a line of their own, you need not.

## Release 1.0.28 / Contract 1.0.28 Highlights — white space is the standard's list, and a form feed is in it (`SV-CORPUS-GRAD.13c.2v.71`)

AST-dump schema `15`, unchanged. Preprocessing service `1.1.12`. One ledger entry is closed, `SVPP-0072` (this parser and both
readers of the service). Three are open, found by the release's own test and none of them about white space: `SVPP-0073` and
`SVPP-0075` (the service's older reader) and `SVPP-0074` (this parser).

- **The standard.** IEEE 1800-2017 §5.3 and IEEE 1364-2005 §3.2: "White space shall contain the characters for spaces, tabs, newlines, and formfeeds"; 1800-2023 §5.3 adds the end
  of file. §5.6.1: an escaped identifier shall "end with white space".
- **What changed.** Every class of the grammar that names the white space inside a line holds the form feed: the layout
  between a directive's tokens and before a directive (`space_or_tab`, `inline_trivia_run`, `directive_ahead`,
  `macro_string_ahead`, `pp_unterminated_layout`, `pragma_number`), and the escaped names, which end at it. So
  `` `define ``, `` `ifdef ``, `` `undef ``, `` `timescale `` and `` `line `` followed by a form feed are read, a formal list and
  an actual list may hold one, and a directive that a form feed precedes on its line is a directive. In a block the compiler
  ignores, `` `\ `` before a form feed is a grave accent that begins nothing, as before a space; through `1.0.27` it was an
  escaped usage.
- **What did not change.** A vertical tab and a no-break space are no white space: §5.3 does not name them, and
  `` `define `` followed by one is refused, as before. No annotation and no shape moved: 189 annotations, schema `15`.
- **The parser after this one.** A form feed between two tokens of the expanded text is read by SystemVerilog `1.0.254`,
  released with this release (`SV-0139`): through `1.0.253` it refused one, so a source that held a form feed did not pass
  the pipeline whatever this parser read.
- **What keeps it true.** `docs/tasks/artifacts/sv_corpus_grad/a_form_feed_is_white_space/` (`run.sh` writes each text with `printf`): 108 readings of this family, the parser alone and
  both readers under three editions, all as the standard reads. The readers' test
  `a_form_feed_reads_as_a_space_and_the_readers_agree_on_every_other_character` over 22 places where white space may stand.
  Ten bank cases added (267 in all, 88 read under a named profile): a form feed after `` `define `` under two editions, after `` `ifdef ``, inside `` `timescale ``, before a directive, in a formal and an actual list, after `` `undef `` and `` `line ``; the three refused: `` `\ `` before a form feed in an ignored block, and `` `define `` followed by a vertical tab or by a no-break space; 157 accepted, 110 refused.
- **What moves in the corpus.** Nothing. The parser alone over the SystemVerilog corpus, against release `1.0.27`: the same 90 / 96 files are refused under `sv_2017` / `sv_2023` (91 under `sv_2023_tolerant`) and the same 57 of 2,943 under `verilog_2005`, and every file both releases accept has a byte-identical tree (16,246 / 16,240 / 2,886; 16,245). Through the preprocessing service, under the pipeline's three profiles, no verdict, refusal position or refusal message moves over 16,336 files (the chain's re-key: every row of its twenty tables identical), and no expanded text or source map (the pre-flight's comparison of the two service builds). No file of that corpus holds a form feed, a vertical tab or a no-break space.
- **What a consumer does.** Pin release `1.0.28`; schema `15` is unchanged. Texts `1.0.27` refused are accepted (a form feed
  where white space may stand); one shape it accepted is refused (`` `\ `` before a form feed in an ignored block).

## Release 1.0.27 / Contract 1.0.27 Highlights — where a string literal and the escaped quote end, by the edition (`SV-CORPUS-GRAD.13c.2v.70`, `.13c.2v.69`)

AST-dump schema `15`, unchanged. Preprocessing service `1.1.11`. Five ledger entries are closed: `SVPP-0067` (the service
under 1364-2005), `SVPP-0068`, `SVPP-0069` and `SVPP-0070` (this parser and both readers of the service), and `SVPP-0071` (the
service's older reader, found while this release was prepared). None is open.

- **The sentences.** 1800-2023 §5.9.1: "If a newline character is immediately preceded by \\ (double backslash), the double
  backslash is interpreted as an escape sequence ... Therefore, a line continuation sequence requires a third backslash."
  1364-2005 §3.6: "A string is a sequence of characters enclosed by double quotes ("") and contained on a single line."
  1800-2017 / 1800-2023 §22.5.1: "The `` `define `` macro text can also include `` `" ``, `` `\`" ``, and ```` `` ````."
- **What moves in this parser.** (a) A string literal in a define's text continues over an odd run of backslashes only, under
  both 1800 editions: `` `define M "a\\ `` with `b"` on the next line is refused (the macro text is split across the literal),
  and three backslashes continue it. 1800-2017 has no such sentence; its escape `\\` (Table 5-1) reads the same, and so does this
  parser's literal of a line of text. (b) Under `verilog_2005` no string literal crosses a line end: a define whose literal a
  backslash would carry is split across it (`macro_text_split_across_string`), and a line of text whose literal does so is
  `string_unterminated` (`text_string_2005`, `open_string_text_2005`). (c) In a conditional's group, under the 1800 profiles,
  `` `\`" `` is the escaped quote wherever it stands, as outside a group: an ignored `` `define M `\`"/* `` is refused (the
  comment after the token takes the `` `endif ``), and so is ```` `define M ```\`"`" ```` in a group; `1.0.26` accepted both.
  Under `verilog_2005` an ignored `` `define M `\`"/* `` is an escaped name that holds the comment opener, accepted. One
  annotation is new.
- **Why the schema stays `15`.** No accepted text's tree changes shape: the new annotation gives the 1364-2005 escaped name in
  a group the `-> $text` its other alternatives give. No corpus tree moves: every file both releases accept has a tree byte-identical to release `1.0.26`'s under the four profiles (16,246 / 16,240 / 16,245 files under `sv_2017` / `sv_2023` / `sv_2023_tolerant`, 2,886 under `verilog_2005`; the chain's tree comparison), and the one file whose verdict moves, `string12.v` under `verilog_2005`, is refused and has no tree.
- **The service** (`1.1.11`): both readers read the three the same way, by the edition. The scanners of macro text read IEEE
  1800's tokens under IEEE 1800 only, so under `verilog_2005` `` `define M `\`"abc" `` is accepted (`SVPP-0067`). The older reader
  refuses a grave accent that begins no token at the define, as this parser does, where it refused one only at a usage, and,
  under 1800-2023, a define whose block comment reaches the end of the file (`SVPP-0071`).
- **What keeps it true.** The bundle `how_a_string_crosses_a_line_end` (fifteen texts, the parser alone and both readers,
  three editions). `how_an_ignored_define_is_read`, whose w03 and w07 are refused under the 1800 editions. The readers' test of
  an ignored block, 0 in every class under the three editions. Ten bank cases added (257 in all, 87 read under a named profile): the define whose literal ends its line in two backslashes, under two editions; the literal three backslashes continue; the 1364-2005 define and line of text whose literal a backslash would carry; the escaped quote and a comment or a literal after it in an ignored group under IEEE 1800, and the same text, an escaped name, under 1364-2005; the macro string whose line ends in two backslashes; the 1800-2023 define whose block comment never closes. Two cases of 1.0.26 re-keyed from accepted to refused, the readings `SVPP-0070` reverses under IEEE 1800 (each renamed from `acc_` to `rej_`): in an ignored group, the escaped quote and a block comment after it under 1800-2023, and the paste token, the escaped quote and a macro string nothing closes on the line; 150 accepted, 107 refused.
- **What moves in the corpus.** One verdict and no tree. The parser alone over the SystemVerilog corpus, against release `1.0.26`: under `verilog_2005` iverilog ivtest `string12.v` moves from accepted to refused, its string literal carried over a line end by a backslash (1364-2005 §3.6, `SVPP-0069`), 57 files refused there where 56 were; the same 90 / 96 files are refused under `sv_2017` / `sv_2023` (91 under `sv_2023_tolerant`), and every file both releases accept has a byte-identical tree (16,246 / 16,240 / 2,886; 16,245). Through the preprocessing service, under the pipeline's three profiles, no verdict, refusal position or refusal message moves over 16,336 files (the chain's re-key: every row of its twenty tables identical), and no expanded text or source map (the pre-flight's comparison of the two service builds).
- **What a consumer does.** Pin release `1.0.27`; schema `15` is unchanged. Texts `1.0.26` accepted are refused: a define
  whose string literal ends its line in two backslashes; under `verilog_2005`, a string literal continued over a line; in a
  conditional's group under the 1800 profiles, `` `\`" `` and what it leaves open after it.

## Release 1.0.26 / Contract 1.0.26 Highlights — a define in a block the compiler ignores is read as it would extend compiled (`SV-CORPUS-GRAD.13c.2v.68`)

AST-dump schema `15`. Preprocessing service `1.1.10`. One ledger entry found and closed while this release was prepared
(`SVPP-0066`, the service's older reader), one found and left open (`SVPP-0067`, the service under the 1364-2005 profile;
leaf `SV-CORPUS-GRAD.13c.2v.69`).

- **The question, and the decision.** A block whose condition is false "shall still follow the ... lexical conventions"
  (1800-2017 / 1800-2023 §22.6, 1364-2005 §19.4). Whether a define's own reading holds there (its continuation, its
  macro-text tokens) the standard does not say. Decided from its sentences: an item's extent does not depend on whether its
  block is compiled. A define in an ignored block extends as it would compiled (1800-2017 §22.5.1: "The first newline
  character not preceded by a backslash shall end the macro text"; 1800-2023 adds a newline in a triple-quoted string or a
  block comment), and its text is read by the lexical conventions and the edition's macro-text tokens. What makes a compiled
  define malformed and is no lexical convention is not refused there.
- **What moves in this parser.** In a conditional's group a define `pp_define` does not derive is `group_define_line`, read
  to the end of its logical line (the conditional tree's section). `` `ifdef X `` / `` `define M `\\ `` / `` `endif ``
  is refused: the backslash carries the define onto the `` `endif `` line and the grave accent before it begins nothing.
  In a group ```` `define M ```\`"`" ```` is accepted under the 1800 profiles (a paste and a usage). Under `verilog_2005` a
  grave accent, a backslash, a grave accent and a quotation mark begin an escaped name to white space, so
  `` `define M `\`" " `` in a group is refused (an open string literal) and `` `define M `\`"abc" `` holds one
  `macro_reference`. Two refusals are new, each named only inside a conditional and true whether the group is compiled or
  ignored: `macro_text_split_across_string_in_a_conditional` (both readings named) and
  `backtick_outside_macro_in_a_conditional`.
- **Why the schema moves to `15`.** Two shapes of accepted texts change: a malformed define continued in a group is one
  `malformed_directive` (`` `define 9 \ `` and the next line), and the 1364-2005 `` `\`"abc" `` is one `macro_reference`.
  No corpus tree moves: every accepted file's tree is byte-identical to release `1.0.25`'s under the four profiles (the release's census of the parser over the corpus).
- **The service** (`1.1.10`): both readers read an ignored define alike. The older reader's two misreadings are closed
  (`SVPP-0066`: an escaped name inside a macro string, a continuation's backslash read as a name's character); it no longer
  refuses a block comment a 1364-2005 or 1800-2017 define leaves open in an ignored block, and under 1800-2023 it joins an
  ignored define's next line only where a comment opens outside an escaped name. The default reader names a stray grave
  accent in a group as such, where it named an undefined macro of the same line.
- **What keeps it true.** The readers' test of an ignored block, two forms more (29,524 short texts and 4,444 token texts per
  edition), every text judged alike by both readers but eleven under each 1800 profile (a macro string whose line ends in
  two backslashes, read apart in compiled text too: `SV-CORPUS-GRAD.13c.2v.70`). The bundles `what_an_ignored_block_holds`
  (12 of 12 verdicts, 10 of 10 clauses per edition) and `how_an_ignored_define_is_read` (eleven texts; the parser alone and
  both readers). Ten bank cases added (247 in all, 81 read under a named profile): the define a backslash carries over the `` `endif `` under three editions, a malformed define continued, the 1800-2023 escaped name that holds a comment opener, the comment that crosses the `` `endif `` under two editions, the paste and escaped usage, the 1364-2005 open string after the escaped name, and the 1364-2005 escaped name `` `\`"abc" `` at top level.
- **What moves in the corpus.** No verdict and no tree. The parser alone over the SystemVerilog corpus, against release `1.0.25`: the same 90 / 96 / 56 files refused under `sv_2017` / `sv_2023` / `verilog_2005` (91 under `sv_2023_tolerant`), and every accepted file's tree byte-identical (16,246 / 16,240 / 2,887; 16,245). Through the preprocessing service, under the pipeline's three profiles, no expanded text, verdict, refusal position or source map moves over 16,336 files; one refusal message moves, the same file under each profile: ispras `test_19_03_01_2.v`, the standard's own example of a define split across a string literal, inside an `` `ifdef `` the corpus leaves undefined, now names both readings of the block.
- **What a consumer does.** Pin release `1.0.26` and schema `15`. A `malformed_directive` may hold several lines. If you read
  refusals, two codes are new inside conditionals.

## Release 1.0.25 / Contract 1.0.25 Highlights — a define whose text is split across a string literal is refused by the parser (`SV-CORPUS-GRAD.13c.2v.65`)

AST-dump schema `14`. Preprocessing service `1.1.8`. Two ledger entries are closed, both in this parser and the second in the service too: `SVPP-0063` (open since 2026-11-18) and `SVPP-0064` (found while this release was prepared, by reading 1800-2023's sentence on the token `` `""" `` before the candidate was frozen). None is open (*Known Gaps*).

- **The sentence, and its verdict.** IEEE 1364-2005 §19.3.1 and 1800-2017 / 1800-2023 §22.5.1: "The text specified for macro text shall not be split across the following lexical tokens: ... String literals", with the standard's own example "The following is illegal syntax because it is split across a string": `` `define first_half "start of string ``. 1800-2023 §22.5.1: "the use of \" or \"\"\" always starts a string literal and shall have a corresponding terminating delimiter. ... Thus, if \" is followed by `` `" ``, the \" starts a string literal whose last character is `` ` `` and is terminated by the \" of `` `" ``". A define whose text opens a string literal that nothing closes on its logical line is illegal syntax, at the define.
- **What moves in this parser.** A define is refused where its text holds a quotation mark that no string literal closes on the define's logical line (every profile), a `` `" `` or a `` `""" `` that no token of its kind closes (the 1800 profiles), or such a quotation mark inside a macro string. Through `1.0.24` the grammar read the quotation mark as a character and the token as one fragment, and left the clause to the preprocessing service, which refused both forms at the define. The parser's refusal names the clause: `--read-refusal` answers `macro_text_split_across_string` at the define's first byte, inside a conditional's block too. Under the 1800-2023 profiles a triple-quoted literal that a define's text opens and nothing closes before the end of the file is named by the literal's own clause, `triple_string_unterminated` (§5.9; it was `define_malformed`).
- **Between two `` `""" ``** (`SVPP-0064`, the 1800-2023 profiles). A quotation mark there starts a string literal, as it does between two `` `" ``. Through `1.0.24`, and through service `1.1.7`, it was a character: `` `define T `"""5" disk`""" `` was one macro string, and the service expanded `` `T `` to `"""5" disk"""`. The literal ends at the first quotation mark of the last token, two quotation marks are an empty literal, and nothing closes the macro string: the define is refused, by this parser and by both readers of the service. Verilator 5.054 refuses the text; Icarus 13.0 accepts it.
- **Why the schema moves to `14`.** One shape of an accepted text changes, under the 1800-2023 profiles: between two `` `""" `` a string literal is one `text` fragment, as it is between two `` `" `` since `1.0.21`: `` `define T `"""a "(b)" c`""" `` holds `triple_stringize`, one text `a "(b)" c`, `triple_stringize`, where schema `13` held the texts `a "` and `b` and `" c` with an `lparen` and an `rparen` between them. No corpus file holds `` `""" ``, so no corpus tree moves. Every other accepted text has the tree it had. The declared inventory is `185` (137 `return_object` + 42 `return_scalar` + 6 `return_array`; 95 distinct rules).
- **Generation.** The release's first screen refused generated samples under every profile (109 of 48,109 under `verilog_2005`): two shapes, each a `//` comment followed on its line by a construct that crosses a line, whose tail the parser then read as macro text. Through `1.0.24` a lone quotation mark was a character and a lone token a fragment, and both shapes were accepted. The continued string's one sample and the backslash-newline inside a macro string (now the rule `macro_string_continuation`, whose fragments are the ones they were) read the same after a `//` comment as alone. The parser's language is not changed by either.
- **What moves in the corpus.** Under `sv_2017` two files move from accepted to refused, both sv2v tests (`test/core/no_default_param.sv`, `test/lex/macro.sv`); under `sv_2023` the first of them; under `verilog_2005` none. The preprocessing service refused both already, at the same define. sv-tests `chapter-22/22.5.1--define-expansion_21.sv`, whose header says `should_fail_because: text specified for macro text shall not be split across string literals`, and three more files that hold the standard's example are refused at the define now, where they were refused at the later line whose quotation mark closes nothing.
- **What keeps it true.** Eight bank cases added and three turned (237). The texts of `docs/tasks/artifacts/sv_corpus_grad/what_a_macro_string_means/`, seventeen now, read by the parser alone at the define. Tests of the refusal's clause under the four profiles.
- **What a consumer does.** Pin release `1.0.25` and schema `14`. A define of yours that leaves a string literal open is refused by the parser now, as the service refused it: close the literal on the define's line. If you walk the fragments of a `` `""" `` macro string, a string literal there is one `text` fragment. If you use the preprocessing service, its release is `1.1.8`.

## Release 1.0.24 / Contract 1.0.24 Highlights — a define ends at its line under the older editions, and a macro string closes on its logical line (`SV-CORPUS-GRAD.13c.2v.62`, `.13c.2v.56`, `.13c.2v.63`)

AST-dump schema `13`, kept. Preprocessing service `1.1.6`. Three ledger entries are closed: `SVPP-0058` in this parser and in the service's default reader, `SVPP-0052` in the service, `SVPP-0059` in this grammar's generation side. Two are open, both in the preprocessing service and both about what a macro string means (`SVPP-0060`, `SVPP-0061`; *Known Gaps*). The first was found by an instrument this release widened, the second by reading the service against the clause. A third question, raised the same day, was rejected by the clause's own sentence (`SVPP-0062`). Since the release a third entry was found, in this parser (`SVPP-0063`, *Known Gaps*), and the two of the service were closed by preprocessing service `1.1.7`.

- **What moves in this parser.** Under `verilog_2005` and `sv_2017`, a `` `define `` whose line ends inside a block comment is refused, also where the comment closes on a later line with nothing after it. 1364-2005 §19.3.1 and 1800-2017 §22.5.1 end the macro text at "the first newline character not preceded by a backslash", and the text "shall not be split across" a comment. Through `1.0.23` such a comment was read as the define's end: `` `define M 1 /* a comment `` and `that goes on */` on the next line was accepted, with the comment over two lines in the define's `end`. With text after the comment's close the define was refused all along. Under the 1800-2023 profiles nothing moves: there a block comment carries the line (§22.5.1).
- **Why the schema stays `13`.** No tree of an accepted text changes. Three shapes are refused under two profiles, and every other text reads as it did. One lexeme of a macro's text has a name of its own (`macro_text_escaped_name`; 342 rules), with no annotation: the declared inventory is the 184 annotations of `1.0.23`.
- **How it was found.** By a control text. The service's open entry (`SVPP-0052`) had a shape that its two readers read otherwise under `sv_2017`. Written without its macro-string tokens, the shape was still accepted by the default reader. The tree showed why: the define's `end` held the comment.
- **The cause.** A define ended with `define_end := newline`, and `newline` reads the layout before the line end with a block comment that may cross lines. Other directives need that after their last token. After a macro's text it let a comment run on under the two older profiles. The define's end now reads its layout as macro text does (`macro_trivia`): a comment on one line under those profiles, any block comment under 1800-2023.
- **The preprocessing service, `1.1.6`** (`SVPP-0052`). A macro string closes on its *logical line*: the physical lines of a define that a backslash joined. A line end that a block comment or a triple-quoted string carried is no part of it, and a `` `" `` that nothing closes on its logical line stands alone. This parser's tree read it so since `1.0.21`; the service looked for the closing token in text it had already joined, cut or substituted. It reads the macro strings of a define once now, with what the joiner of the lines knows, and each `` `" `` carries what it is.
- **Generation** (`SVPP-0059`). The first candidate's stress refused 2 of 48,002 generated samples under `verilog_2005`. The released grammar refuses the same two. Generation could write an escaped name directly before a string literal; the parser reads that quotation mark as a character of the name (a name runs to white space). The edit above had moved the random stream onto the two samples. The name is a rule with a follow restriction now, which generation reads: it writes white space after the name. The parser's language is what it was.
- **What moves in the corpus.** Nothing in this parser. One corpus define has the refused shape (Verilator `t_preproc.v:358`), in a file this parser refuses at an earlier line under every profile. The trees of the corpus's 1,765 define-holding files (183 under `verilog_2005`) are the trees of `1.0.23`.
- **What keeps it true.** Five bank cases (229). A test of both readers on the four texts of `docs/tasks/artifacts/sv_corpus_grad/define_left_inside_a_block_comment/`. The readers' differential (`TOOLBOX.md` §1.5m) runs its line-end population under `sv_2017` too: on the released source it read 56 texts that the default reader accepted and the older reader refused, and it reads 0.
- **What a consumer does.** Pin release `1.0.24`; the schema stays `13`. If a define of yours ends its line inside a block comment under the 2005 or 2017 edition, close the comment on that line, end the line with a backslash, or select `sv_2023`. If you use the preprocessing service, its release is `1.1.6`.

## Release 1.0.23 / Contract 1.0.23 Highlights — an escaped name before a continuation (`SV-CORPUS-GRAD.13c.2v.58`)

AST-dump schema `13`. Preprocessing service `1.1.5`. Four ledger entries are closed: `SVPP-0055` in this parser, and three in the preprocessing service (`SVPP-0051`, and `SVPP-0056` and `SVPP-0057`, found while this release was prepared). Two were open after it (`SVPP-0052`, and `SVPP-0058`, found on 2026-11-18 in this parser); release `1.0.24` closed both.

- **Why.** Release `1.0.22` decided that a backslash immediately before a line end continues a macro's text wherever it stands. One place of this parser did not read it so: an escaped name. Its lexemes ran to white space and took that backslash.
- **What was wrong.** For `` `define M `\a\ `` and a line after it, the tree named the usage `\a\` and ended the define at its line. The service's default reader then read the next line as source text, and refused a use of the macro (its text named a macro nobody defined). The macro's own name read the same way: `` `define \a\ `` and `1` on the next line defined `\a\` as nothing.
- **How many texts.** The ledger entry counted three texts per edition of the readers' differential. Reading every row of the class beside it found sixteen more per edition: legal texts that the default reader refused, counted until then as texts the older reader passes and the standard refuses.
- **What moves in the tree (schema `13`).** An escaped name that a backslash-newline follows directly is without that backslash, and the define continues: a `line_continuation` fragment follows the name. A backslash inside the name, and one that a space or a tab follows, is a character of the name as before.
- **Verdicts that move.** `` `define M `\\ `` at a line's end is refused: the second backslash continues the line, and a backtick and a backslash before white space name no macro. `` `define M `"`\a\ `` and, on the next line, a text that closes the macro string is accepted (the define ended at its first line with the string open).
- **What does not move.** A usage in source text, and the name after `` `undef ``, `` `ifdef `` and `` `include ``: no line is continued there, and a backslash before the line end is a character of the name. A default value: a formal list is read to its closing parenthesis, and a backslash before a line end of the list is a character (the service's default reader dropped it: `SVPP-0057`, closed with this release).
- **What moves in the corpus.** Nothing in this parser: no corpus define writes an escaped name directly before a backslash-newline (0 of 16,336 files).
- **What keeps it true.** The readers' differential (`TOOLBOX.md` §1.5m) runs at every build of the family. After a backslash it reads 0 in every class but the two that the older reader owns. A new closed class counts a text that the default reader refuses as a usage of an undefined macro while the older reader expands it: the code that would have shown the sixteen. Five bank cases, four of which release `1.0.22` reads the other way.
- **What a consumer does.** Pin release `1.0.23` and schema `13`. If you use the preprocessing service, its release is `1.1.5`: a usage with an escaped name inside a macro string is expanded, a backslash that ends a line inside a formal list is kept, and a position after a cut line maps to the column it stands at.

## Release 1.0.22 / Contract 1.0.22 Highlights — a backslash in macro text, and an escaped identifier wherever it stands (`SV-CORPUS-GRAD.13c.2v.54`)

AST-dump schema `12`. Preprocessing service `1.1.4`. Four ledger entries are closed (`SVPP-0049`, `SVPP-0050`, `SVPP-0053`, `SVPP-0054`). One was found on the way and is open (`SVPP-0055`), beside `SVPP-0051` and `SVPP-0052` (*Known Gaps*).

- **Why.** Two differences were left open by `1.0.21`: this parser's tree read the later lines of a string literal continued in macro text as macro text, and after a backslash outside a string literal the tree and the service's older reader parted. Reading the service's scanners for the second found two released defects: no scanner of a source line or of an actual knew an escaped identifier.
- **What was decided.** A backslash immediately before a line end continues the line wherever it stands. A backslash before anything else begins an escaped name, to white space or to a backtick that begins a token; nothing inside the name opens a string literal or a comment, and a formal named in it is replaced (*Known Gaps* has the sentences).
- **What moves in the tree (schema `12`).**
  - A string literal of macro text that a backslash-newline continues is one lexeme of its `text` fragment. Its later lines were fragments of their own.
  - After two backslashes at a line's end the define continues: one backslash is text, the other a `line_continuation`. The define ended there.
  - Inside an escaped name a quotation mark, `//` and `/*` are characters of the `text` fragment. Every macro text with no backslash outside a string literal reads as before.
- **Verdicts that move.** `` `define C \a/* `` is accepted (it was refused as left inside a comment). A define whose continued string literal holds a lone backtick on a later line is accepted. A define that ends in two backslashes and is followed by an `` `else `` line is accepted: the line is macro text.
- **What moves in the corpus.** No tree and no verdict; the expanded text of one file. Surelog's `tests/TestMacros/macros.v` holds a define whose `//` comment ends in a backslash followed by white space: the service wrote that backslash into the expansion after cutting the comment, and writes nothing there now (the expansion contract has the sentence). The SystemVerilog parser refuses the file at its line 6, before the usage, by both releases, so no lane row moves. The comparison of the service's text over the 16,336 corpus files under three profiles reads the same text or the same refusal on every other file. The corpus holds one define that continues a string literal over a line (Verilator's `t_preproc.v`, the define `MULQUOTE`), in a file the parser refuses earlier, for a macro string outside macro text. The bank holds the shape: the tree of `acc_macro_string_triple_quoted_string_continued_by_a_backslash.sv` moves under `sv_2017`, and `acc_macro_text_string_continued_over_a_line_holds_a_backtick.sv` is new.
- **What keeps it true.** The readers' differential runs at every build of the family. The classes this release closed read 0: 112 and 114 texts where the tree held other tokens than the kept text, and after a backslash 108 and 134 texts that the two readers expanded two ways. Three texts per edition are left and pinned (`SVPP-0055`).
- **What a consumer does.** Pin release `1.0.22` and schema `12`. A walker of a define's fragments finds a continued string literal in one `text` fragment. If you use the preprocessing service, its release is `1.1.4`: a source line or an actual with an escaped identifier that holds a quotation mark, `//` or `/*` is read as the standard reads it.

## Release 1.0.21 / Contract 1.0.21 Highlights — macro text is read by its tokens: a triple-quoted string, a macro string, a paste (`SV-CORPUS-GRAD.13c.2v.50`, `.13c.2v.52`, `.13c.2v.53`)

AST-dump schema `11`. Preprocessing service `1.1.3`. Eight ledger entries are closed (`SVPP-0040`, `SVPP-0041`, `SVPP-0043` to `SVPP-0048`). Two were found by the release's own instrument and are open (`SVPP-0049`, `SVPP-0050`; *Known Gaps*).

- **Why.** The standard's own example of a triple-quoted string in a macro was refused under the 1800-2023 profiles. A comment after a macro string that ran over two lines stayed in the macro. The tree and the service read `//` inside a macro string two ways. After a usage that ran over several lines the older reader took the following lines for comment text.
- **What was built to find the rest.** A test that gives every short text to the service's two readers and to this parser's tree, and compares the three (`TOOLBOX.md` §1.5m). It found three more defects of release `1.0.20`, which this release closes: a paste before a quotation mark was read as a `` `" ``; a formal named in a block comment was replaced; after the string `` "`" `` no formal was.
- **What moves in the tree (schema `11`).**
  - Under every 1800 profile, between a `` `" `` and the `` `" `` that closes it, `//` and `/*` are text. `` `define URL(x) `"http://x/y`" `` holds `stringize`, text, `colon`, text, `stringize`; it held one `stringize` and a comment that took the closing token. The layout before a fragment there is white space alone.
  - Under the 1800-2023 profiles `` `""" `` is one fragment of the new kind `"triple_stringize"`, and a triple-quoted string in macro text is one lexeme of its text fragment, across lines.
  - A `` `" `` that nothing closes, and every macro text with no macro string, read as before.
- **Verdicts that move.** `` `define G(x) `"x/*.sv`" `` is accepted (it was refused as an open block comment). Under the 1800-2023 profiles the standard's `` `define TEST """ `` example is accepted, and `` `define X """3" `` is refused.
- **What does not move.** No tree and no verdict of this parser over the corpus: the 1,765 corpus files that hold a define and the bank's 201 cases of before this release were read by the released grammar and by this one, under three and four profiles, `shape_changed=0 verdict_moved=0`.
- **What keeps it true.** The differential runs at every build of the family: two alphabets, strings of up to four symbols, 1800-2017 and 1800-2023. The classes this release closed must read 0; the two that are open are pinned at their counts.
- **What a consumer does.** Pin release `1.0.21` and schema `11`. A walker that switches on a fragment's `kind` adds `"triple_stringize"`. One that pairs `stringize` fragments now finds the pairs the service expands. If you use the preprocessing service, its release is `1.1.3`.

## Release 1.0.20 / Contract 1.0.20 Highlights — a quotation mark is read by the edition (`SV-CORPUS-GRAD.13c.2v.48`, `.13c.2v.49`)

AST-dump schema `10`, unchanged. Two defects are closed. Two more were found while the release was prepared and are open: under the 1800-2023 profiles a triple-quoted string is still read one quotation mark at a time in macro text and around macro usages (*Known Gaps*, ledger `SVPP-0040` and `SVPP-0041`, release `1.0.21`). No corpus verdict and no corpus tree moves.

- **Why.** A string literal stays on its line unless a backslash precedes the line end (1800-2017 and 1800-2023 §5.9; 1364-2005 §3.6 holds a string to a single line with no such exception, which this parser does not read yet: ledger `SVPP-0069`). 1800-2023 adds the *triple-quoted string*: it opens with three quotation marks, runs to the next three, and may hold a newline and a quotation mark of its own. So what three quotation marks mean depends on the edition: a triple-quoted string's opening under 1800-2023, an empty string followed by a quotation mark under the older ones.
- **What was wrong in the preprocessing service** (`SVPP-0038`). Its scanner, the code that finds where a macro's argument list ends, knew no edition. Its string ran from one quotation mark to the next, whatever lay between, a line end included. Under the older reader (`expander=stage`) a usage whose string crossed a bare line end was expanded. The scanner now takes the edition. The service's release is `1.1.1`.
- **What was wrong in this parser** (`SVPP-0039`). Under the 1800-2023 profiles, `x = """3";` was accepted as an empty string and a string. It is refused now: three quotation marks open a triple-quoted string, and nothing closes this one.
- **What else moves under the 1800-2023 profiles.** In a directive's parameter and in a default value, three quotation marks open a triple-quoted string too. `` `define M(a = """") a `` and `` `timescale `T("""") `` are refused (they read as two empty strings). `` `define M(a = """x `` followed by `` y""") a `` is accepted (it was refused): 1800-2023 §22.5.1 says a newline inside a triple-quoted string does not end a macro definition.
- **What does not move.** Any text under `verilog_2005` or `sv_2017`. Any tree of a text that was accepted. Any file of the corpus.
- **What keeps it true.** The family's standing test reads the grammar's rules and the service's scanner on every short string over its alphabets, in process: 686,801 strings in twenty-two runs, with a quotation mark and a line end together under each edition. A second test runs the service's two readers on the same written texts and holds their verdicts together.
- **What a consumer does.** Pin release `1.0.20`; schema `10` stays. If you use the preprocessing service, its release is `1.1.1`.
- **What is not done.** The edition's reading of three quotation marks is in passthrough text, in an argument list and in a default value. It is not yet in macro text, nor in the service's scanners outside an argument list: there a triple-quoted string that holds a quotation mark, or crosses a line, is read wrongly. The standard's own example of one in a macro definition is refused. See *Known Gaps*.

## Release 1.0.19 / Contract 1.0.19 Highlights — a list closes where the preprocessing service closes it (`SV-CORPUS-GRAD.13c.2v.45`, `.13c.2v.46`, `.13c.2v.47`)

AST-dump schema `10`. Three defects of the tree are closed. No corpus verdict and no corpus tree moves.

- **Why.** 1800 §22.5.1 says an actual argument or a default shall not contain a comma or a right parenthesis "outside matched pairs of left and right parentheses (), square brackets [], braces {}, double quotes "", or an escaped identifier". This family reads that sentence in two places: this grammar, and the scanner of the preprocessing service. They had been compared on matched pairs only.
- **What was wrong in the tree.** An opener that nothing closes was read as a character, so the list closed at the next `)`, where the service keeps the list open and refuses the text (`SVPP-0036`). Under the two older editions the list of a parameter usage was read by the 1800-2023 form when the edition's own form had failed (`SVPP-0035`). And a string continued by a backslash-newline was no string inside a list that may cross lines (`SVPP-0037`).
- **How far the two readings were apart.** Every string of up to five characters over `( ) [ ] { } , a` was read by both: the released parser closed 3,978 of 37,448 lists and 318 of 4,501 defaults that the service leaves open, and never the reverse.
- **What moves for a consumer of the tree.** (1) `` `define T(a = [) a ``, with `{`, a lone `"`, `/*` or `//` in place of the `[`, and `` `define S(a = f(x[1,(]), b = 2) a b `` are refused. (2) A parameter usage whose list the edition does not close has no `arguments`. (3) In a default value, a parenthesis inside brackets or braces is a nested `paren_group`. No corpus file holds any of the three.
- **What does not move.** Any verdict of the pipeline. The service's scanner is not changed by this release.
- **What keeps it true.** A test of the family reads the grammar's list and default rules and the service's scanner, in process, on every short string over two alphabets, and stops on the first string they close at different bytes.
- **What a consumer does.** Pin release `1.0.19` and schema `10`. If your walker reads a default value's groups, let it handle a `paren_group` inside a `square_group` or a `curly_group`.

## Release 1.0.18 / Contract 1.0.18 Highlights — a comment that ends with a backslash, and what generation writes in a default value (`SV-CORPUS-GRAD.13c.2v.41`, `.13c.2v.42`)

AST-dump schema `9`, unchanged. Two defects are closed, both found by running the release's generation stress at a depth where it completes what it picks. No corpus verdict and no corpus tree moves.

- **The parser's defect** (`SVPP-0034`). Under `verilog_2005` and `sv_2017`, a block comment in a macro's text or its layout whose text ends with a backslash was not ended by its `*/`. `` `define M /*x\*/ y `` was refused; `` `define M /*x\*/ y /*z*/ w `` was accepted with `/*x\*/ y /*z*/` as layout and `w` as its text, so the macro expanded to `w`. The patterns took a backslash with the character after it, to leave a backslash before a newline to the continuation, and in `\*/` that took the `*`. A backslash in a comment is a character now. 1800-2017 §5.4, 1364-2005 §3.3: "A block comment shall start with /* and end with */."
- **What moves for a consumer of the parser.** Under those two profiles, a define that holds a comment ending `\*/`: one that was refused is accepted, and one whose text was shortened holds its whole text. Nothing else: `sv_2023` and `sv_2023_tolerant` read as before, and no file of the corpus held such a comment.
- **Generation's defect** (`SVPP-0033`). In a macro's default value the generator wrote an escaped identifier with no white space after it (`` `define M(a=[\b]) x ``, where `\b])` is the identifier), and a lone `"` that paired with a later quote. The parser rightly refused both. A default value's text was one pattern with four alternatives, and the generator draws from a pattern without re-reading what it wrote.
- **What changed for generation.** The text is a sequence of pieces, each a rule of its own: a run (comments, strings, and the characters that open nothing), an escaped identifier (with the follow restriction this grammar's other escaped identifiers carry), and a quote or slash that no string or comment took (generation writes none). The two rules that were patterns return `$text`: the string they matched before, in the same place, so no tree moves.
- **Why no release met either.** The release's stress test generated at a depth budget where a default value's text was picked and never completed. It now runs at a budget of 48, counts such alternatives, and stops on one. (An ordered rule's later alternative, tried only where the first had failed, is counted apart and does not stop it; the book's glossary defines both.)
- **Cost.** On seven corpus files named before the reading (the four of the previous release's clock and the three with the most default values) the parse and dump move by at most 0.51 % in instructions, inside the parser's own run-to-run spread. A file made only of defines with default values reads 6.33 % more.
- **What a consumer does.** Pin release `1.0.18`; the schema stays `9`. Nothing else, unless you relied on the shortened text.

## Release 1.0.17 / Contract 1.0.17 Highlights — the tree holds every byte of the file (`SV-CORPUS-GRAD.13c.2v.35`)

AST-dump schema `9`. No verdict moves and the accepted language is what it was. Every tree with a directive gains fields; no field that existed changes.

- **What was missing.** A directive's object held its parameters and its `//` comment. Its own word, the layout before it, its line end, the `` `endif `` line and several separators were read and kept nowhere (`SVPP-0032`). A consumer that rebuilt source from the tree, or wanted the comment of `` `endif // GUARD ``, could not.
- **What is added.** A named field at each such position ([Per-directive shapes](#per-directive-shapes), [the conditional tree](#the-conditional-compilation-tree), the schema-`9` row above). Fourteen names: `keyword`, `end`, `endif`, `token`, `slash`, `assign`, `comma`, `open`, `close`, `operator_token`, `formals_open`, `formals_close`, `lead`, `name_end`.
- **Three rules were restructured so that a list keeps its flat shape.** `macro_formals` is `macro_formal_list` with `macro_formal_next`; a pragma's list takes `pragma_expression_next` and `pragma_value_list` is folded into `pragma_value`; `implication_op` is `implication_iff` and `implication_if`. A consumer that names internal rules re-reads these.
- **How it is held.** Two instruments run at every release. The comment census puts a numbered comment in every gap of 19 to 22 directive texts and looks for each in the tree. The round trip (`docs/tasks/artifacts/sv_corpus_grad/svpp_round_trip/roundtrip.py`) derives each object's field order from this grammar's annotations and rebuilds the text of the bank's cases, of every corpus file and of generated samples. A third check holds each new tree to the previous release's tree plus added fields.
- **What a consumer does.** Read the fields you read before: they are where they were. Pin schema `9`. If you compare whole objects or count keys, re-pin those comparisons.

## Release 1.0.16 / Contract 1.0.16 Highlights — the generator writes what the parser reads, screened under four profiles (`SV-CORPUS-GRAD.13c.2v.32`, `.33`)

Landed 2026-11-11. No schema change (AST-dump schema `8`), no verdict moved and no tree moved, and the accepted language is what it was. Two defects of the grammar's sample generator are closed; in both the parser was right. One rule is new (`macro_escaped_formals_name_text`) and one rule has a second alternative (`macro_block_comment_line`).

- **A block comment in a macro body's layout, in two forms** (`.13c.2v.32`, `SVPP-0030`). Under `verilog_2005` and `sv_2017` a block comment in macro text may cross a line where the newline follows a backslash. The generator wrote such a comment, with any text after the newline, in the white space before a fragment, and sometimes after a `//` comment on the same line. The parser takes a `//` comment to the end of the line, so the block comment's tail was read as macro text, and a backtick in it was refused (3 of 48,003 samples under `verilog_2005` at `1.0.15`). `macro_block_comment_line` now has two alternatives: the comment on one line, which keeps any text, and the comment that crosses a line, which the generator writes as one fixed sample. The two alternatives together accept exactly what the rule accepted.
- **The fixed sample of a line-crossing comment ends in a `//` comment** (`.13c.2v.32`). It is `/* c \`⏎`// d */` for the three rules that have one (`macro_block_comment_line`'s second alternative, `macro_text_comment_continued`, `macro_text_comment_multiline`). The sample of `1.0.12`, `/* c \`⏎` d */`, was refused when a `*` followed it after a `//` comment: `*/` and `*` read as the opening of a comment. No generated sample had met that; a hand-written input showed it.
- **An escaped macro name before a formal list is one token** (`.13c.2v.33`, `SVPP-0031`). IEEE 1800-2023 lets a function-like macro have an escaped name: the name, one white-space character, then `(`. With two white-space characters the macro is object-like and its text opens with `(`. The generator wrote two after a name ending in a character that is not a letter, digit, `_` or `$` (such as `\@`), because it adds a separating space after a pattern that could absorb more characters and the grammar's next element is itself the white space. Under `sv_2023_tolerant`, where a formal list may cross a line, the parser then read the list's later lines as top-level text and refused a paste token there: 41 of 8,041 samples at `1.0.15`. No stress step had ever run that profile. The name's text is now the rule `macro_escaped_formals_name_text`, which returns `$text`; that declares it one lexical token, and the generator adds nothing after it. Its value in the tree is the same string.
- **What a consumer sees.** No tree and no verdict changes. A consumer that names internal rules has one more rule. A consumer that feeds the generator's samples to the parser no longer meets either class of refused sample.
- **Measured before the release.** In two test binaries of one source tree, this release's parser against `1.0.15`'s: every item's kind and body are equal under four profiles over a 42,192-line file, the UVM macro headers, the UVM library's sources and a 12,308-file corpus sample (16 of 16 digests), the expander's five output tables are byte-identical, and the work per pass differs by −0.22 % to +0.20 % (instructions retired), which is inside the measurement's own spread of 0.33 %.
- **The release's stress test** reads twelve seeds under four profiles, `sv_2023_tolerant` included, 48,000 samples each.

## Release 1.0.15 / Contract 1.0.15 Highlights — the same trees for about half the work (`SV-CORPUS-GRAD.13c.2v.30`, `ENGINE-UNIVERSAL-SERVICES.121` L6)

Landed 2026-11-10. No schema change (AST-dump schema `8`), no verdict moved and no tree moved. The rule inventory changed: seven rules are new and eleven are gone, so a consumer that names an internal rule of this grammar (`--entry-rule`, `parse_from`) should read the list below.

- **A line with no directive enters no directive rule** (finding 1, `SVPP-0028`). `pp_item` held eighteen alternatives, and every alternative of a rule is evaluated, so a line of plain text entered sixteen directive rules, each reading the line's leading white space before failing on the missing backtick. The sixteen are now the alternatives of `pp_directive`, which `pp_item` reads behind one lookahead, `directive_ahead` (white space and block comments, then a backtick). `pp_item` returns the same `{kind, body}` object for every kind.
- **The layout before a macro body's fragment is read once** (finding 2, `SVPP-0028`). Each of the twelve fragment alternatives was a rule of its own that opened with `macro_trivia`. `macro_body_fragment` is now `macro_trivia macro_fragment_text`, and a fragment's `body` is the same two-element list of its layout and its text.
- **The rules that changed.** New: `pp_directive`, `directive_ahead`, `macro_fragment_text`, `macro_token_paste_text`, `macro_stringize_text`, `macro_escaped_quote_text`, `macro_reference_escaped_text`. Gone: `macro_line_continuation`, `macro_escaped_quote`, `macro_directive_word`, `macro_body_text`, `macro_body_text_line`, `macro_body_text_2023`, `macro_lparen`, `macro_rparen`, `macro_comma`, `macro_question`, `macro_colon`. `macro_reference`, `macro_token_paste` and `macro_stringize` remain; a macro's default value and an `` `include `` of a macro usage read them.
- **A generation-side restriction no longer costs the parse** (`ENGINE-UNIVERSAL-SERVICES.121` L6). This grammar declares 37 follow restrictions (`[>! … ]`). Only the stimuli generator reads one; the engine nevertheless kept every rule that carried one off its fast path. It no longer does, for this grammar and for any other that declares one. No other shipped parser changed by a byte.
- **Generation no longer writes an empty string against a quotation mark** (finding 3, `SVPP-0029`). Under `sv_2023` and `sv_2023_tolerant`, `""` followed by `"3"` is `"""3"`, the opening of a triple-quoted string (IEEE 1800-2023 §5.9), and the parser refused that sample as unterminated. The parser was right; the generated text was not this grammar's. (Corrected with release `1.0.20`: the standard does not state the longest-token rule in words, and the parser refused such a text only where a later `"""` closed the string. `x = """3";` on its own was accepted until `1.0.20`, ledger `SVPP-0039`.) `text_string` now declares that no quotation mark follows it. No accepted input changed.
- **Measured before the release, in test binaries of one source tree** (instructions retired per pass, this release's parser against `1.0.14`'s): the parse of a 42,192-line file with no directive does 58.6 % less work, the UVM library's sources 55.8 % less, the UVM macro headers 53.1 % less. Every item's kind and body are equal under both parsers, under all four profiles, over those files and a 12,308-file sample of the corpus.
- **This contract's reference sections for `pp_item` and for the macro body's fragments are corrected.** They still described the carrier of `1.0.10`: three item kinds and nine fragment kinds with no `body`, and a `` `define `` without its `end`. Since `1.0.11` (schema `8`) every item and every fragment carries a `body`. The rest of this document's reference sections have not been re-read against schema `8`; that audit is owned by `SV-CORPUS-GRAD.13c.2v.31`.

## Release 1.0.14 / Contract 1.0.14 Highlights — a message cites the standard the reader asked for, and a string continued past a backslash is named as what it is (`SV-CORPUS-GRAD.13c.2v.26`, `.27`, ledger `SVPP-0026`, `SVPP-0027`)

Landed 2026-11-07. No schema change, no verdict moved. The text of some refusals changed, so match a refusal's `kind` and `code`, not its words.

- **The grammar: `string_unterminated` now follows a continuation.** A string that continues past a backslash and never closes (`x "a\` then `b`) read the catch-all `line_not_derived`. It now reads `string_unterminated`. The corpus's one such row is `t_display_qqq.v` under `sv_2017`, a triple-quoted string that 1800-2017 reads as an open plain string. No row of the corpus's four profiles reads the catch-all any more.
- **The grammar: `conditional_orphan` and `conditional_unterminated` cite the conditional boxes** (IEEE 1800-2017 / 1800-2023 §22.6 Syntax 22-5; IEEE 1364-2005 §19.4 Syntax 19-5).
- **The expansion stage's own messages read the profile's standard.** They cited IEEE 1800-2017 under every profile. They now go through one table of 39 rules with a cell per standard (`standard_citations`), so `verilog_2005` reads 1364-2005 and `sv_2023` reads 1800-2023.
- **Citations corrected:** the protected envelope is §34.2 in both 1800 editions and §28.1 in 1364-2005, not §34.3. The text-macro box is Syntax 19-2, not Syntax 19-1. A sentence IEEE 1800-2023 no longer holds ("predefined macro names") is no longer quoted under it.
- **Under `verilog_2005` a macro-string or paste token is no longer said to be "outside macro text".** IEEE 1364-2005 has those tokens nowhere, so the message says that.
- **What holds this.** `refusal_citations` reads each cell against the standards' text in this repository, and it refuses a production message of this family that cites a standard from outside the table.

## Release 1.0.13 / Contract 1.0.13 Highlights — a refusal's clause cites every standard it is live under, and what it says is checked against those standards (`SV-CORPUS-GRAD.13c.2v.25`, ledger `SVPP-0025`)

Landed 2026-11-07 (PGEN-SV-CORPUS-GRAD-0480). No schema change, no verdict moved, no tree moved. Only the text of a clause changed: a code is what it was, and a rule fires where it did.

- **Under `verilog_2005` a clause names IEEE 1364-2005.** 23 clauses named only IEEE 1800, which is not the standard that profile reads. Each now names both: `` `timescale frump `` reads `IEEE 1800-2017 / 1800-2023 §22.7 Syntax 22-6, IEEE 1364-2005 §19.8 Syntax 19-8: …`. A consumer that matches a clause's text moves with it; match the `code`.
- **Five citations were wrong, and are corrected.** `undef_malformed` named Syntax 22-3, which is the macro usage box; the undef box is Syntax 22-4 in both 1800 editions. `parenthesized_condition` named 1364-2005's Syntax 19-4, the undef box; the conditional box is Syntax 19-5. `string_unterminated` quoted a sentence 1800-2023 does not hold ("A string literal …" is 1800-2017's, "A quoted string …" is 1800-2023's); it now quotes what both hold. `begin_keywords_edition` named a syntax box with no standard before it. `condition_malformed` named `ifdef_condition`, a production only 1800-2023 has.
- **What holds this.** `families::systemverilog::expander::refusal_citations` reads the grammar's clauses and the standards' text in this repository: a cited section is a heading of that standard, a cited syntax box belongs to that section, a quoted sentence is in the standard it is attributed to, and a clause live under `verilog_2005` that cites IEEE 1800 also cites 1364-2005. On the `1.0.12` grammar it reports the 23 clauses and five breaches, which are the first four corrections above (`undef_malformed` breaches in each 1800 edition). The fifth, a production's name, was found by reading and is not something the check reads.

## Release 1.0.12 / Contract 1.0.12 Highlights — a refused input names the clause it breaks, a usage's actuals continue where the edition lets a directive cross lines, and the generator stops writing a text its own parser refuses (`SV-CORPUS-GRAD.13c.2v.23`, `.17`, `.18`; ledger `SVPP-0022` – `SVPP-0024`); schema unchanged

Landed 2026-11-06 (PGEN-SV-CORPUS-GRAD-0479). No schema change: no key moved, and a tree that changes at all is a usage's `arguments` holding its newline.

- **A refusal names its clause (`SVPP-0022`).** The grammar declares 29 `@refusal` rules, one per clause: a top-level directive its production does not derive, a conditional that does not close, a string or block comment left open, a directive or a `` `define ``'s formal list crossing a line under 1800-2023 (§22.2), a directive that owns its line written after text (§22.4, §22.12). They are live only in a second pass a consumer asks for, so they accept nothing and move no verdict, and a parse that nobody asks about pays nothing. Ask with `parser_registry::read_grammar_refusal`, `embedding_api::read_grammar_refusal_named` (API `2.3.0`), or `parseability_probe --read-refusal`; the answer is a `code`, the `clause`, the `rule` and a byte span. The expander's `expander=tree` reader now takes its directive and lexical clauses from this answer, and its own line-reading of them is gone. It keeps a `` `define ``'s reader, whose refusals name what no grammar rule can, and the expansion of a macro path in `` `include ``, which only the macro table can say. The first form of this finding, a top-level `malformed_directive` alternative, would have accepted what the parser refuses: that is over-acceptance, so the directive was built instead (`ENGINE-UNIVERSAL-SERVICES.123`).
- **A usage's actuals may continue (`SVPP-0023`).** 1364-2005 and 1800-2017 have no one-line rule for a directive, and white space includes the newline (§5.3), so `` `timescale `T(1ns,⏎1ps) `` is the usage `` `T `` with the actuals `(1ns,⏎1ps)` under `sv_2017` and `verilog_2005`, in a parameter of `` `timescale ``, `` `default_nettype ``, `` `unconnected_drive ``, `` `undef ``, the `` `ifdef `` family and `` `begin_keywords ``. Through `1.0.11` it read as a usage with no actuals followed by two lines of text. Under 1800-2023 (§22.2) the directive is one line, so the reading stands: the usage ends at its name, the text follows, and the definition decides. `` `include `` and `` `line `` own their line in every edition. Both expansion readers follow: a function-like usage continued this way expands under `sv_2017` and `verilog_2005`, and is still refused under 1800-2023.
- **The generator (`SVPP-0024`; no parse change).** A block comment that crosses a line is its own rule in macro text, with a sample that reads the same on either side of a `//` comment. Generation could write a `//` comment and then such a comment holding any text; the parser takes the `//` to the line's end, so the block comment's tail re-read as text and a backtick there refused the generator's own sample. `macro_text_comment_continued` and `macro_text_comment_multiline` are new, and the run's `$text` is unchanged. A run's first lexeme is never a block comment, because `macro_trivia` takes it first, in every parse.
- **What the corpus says.** No file changed verdict in any reading, against `1.0.11`: 16,248 accepted and 88 refused of 16,336 (`sv_2017`), 16,241 accepted and 95 refused of 16,336 (`sv_2023`), 2,887 accepted and 56 refused of 2,943 (`verilog_2005`). No AST moved in any reading. The bank holds 160 cases (100 accept, 60 reject), 0 failures, and all 60 rejects name a clause. The certificate reads fully certified at each of 32 seeds; the closed loop refused 0 of 48,000 samples.

## Release 1.0.11 / Contract 1.0.11 Highlights — the carrier holds the bytes it dropped, the file's end belongs to the grammar, a macro default closes where §22.5.1 says, and an escaped macro name is read everywhere a name is (`SV-CORPUS-GRAD.13c.2v.22`; ledger `SVPP-0017` – `SVPP-0021`); schema 7 → 8

Landed 2026-11-05 (PGEN-SV-CORPUS-GRAD-0478). Five of the six findings the expander over this parser's AST made reading the corpus through the grammar (`SVPP-EXPANSION.9.3`). The sixth, a top-level malformed directive naming its clause, is `SV-CORPUS-GRAD.13c.2v.23`: read as written it would make the parser ACCEPT what it refuses today, so it does not ride this release.

- **An escaped macro name (finding 1, `SVPP-0017`).** `` `undef `` and `` `ifdef `` / `` `ifndef `` / `` `elsif `` take a `text_macro_identifier` (1800-2017 and 1800-2023 §22.5.2, §22.6; 1364-2005 §19.3.2, §19.4), and A.9.3 lets that be escaped. Through `1.0.10` `` `define \esc*ape 1 `` parsed and `` `undef \esc*ape `` refused, in every profile. New rule `p_escaped_identifier`; 1800-2023's `` `ifdef ( … ) `` takes it too. White space ends the name, so `` `ifdef (\esc) `` stays refused: the `)` is in the identifier.
- **The file's end (finding 3, `SVPP-0018`).** `@whitespace_sensitive: { regex_tokens: true, trailing: true }`: the engine's end-of-input skipper is off for this grammar, and the new `pp_unterminated_layout` tiles white space and comments after the last item as a `blank_line`. The accept set is unchanged (the census below), and what the entry rule accepts is now by construction what `pp_item` tiles, so the expander's mirror of the skipper is gone.
- **The carrier (finding 4, `SVPP-0019`).** A text run's terminator, a blank line's layout, the trivia before each of the nine bodiless fragments, a `define`'s trailing layout and the comment on `` `celldefine `` / `` `endcelldefine `` are all in the tree now. Over the corpus (`sv_2017`): 2,044,028 of 2,044,028 text runs re-emit their bytes exactly (through `1.0.10` the terminator was missing from 99.36 %), and 5,381 of 5,385 defines render as the scanner reads them (3,371 before). The other four are readings of the bytes, not lost bytes, each on file at `SVPP-EXPANSION.9.3`(a).
- **A macro default (finding 5, `SVPP-0020`).** §22.5.1: *"Actual arguments and defaults shall not contain comma or right parenthesis characters outside matched pairs of left and right parentheses (), square brackets [], braces {}, double quotes "", or an escaped identifier"*. Release `1.0.9` lexed the actuals to that sentence; the defaults kept parentheses, strings and comments only, so `` `define P(p, a = x[)], b = \y) ) p a b `` read as `formals: [p, a = "x["]` and the macro text `], b = \y) ) p a b`. New atoms `square_group` and `curly_group`; a bracket no pair closes stays a character. The corpus holds 7 files with such a default: their 2,101 defines keep every formal, every default's bytes and every fragment kind.
- **The cost (finding 6, `SVPP-0021`).** `inline_trivia` is one regex for its loop and `directive_keyword` one regex per edition. On `uvm_component.svh` rule entries fall from 1,245,191 to 590,769 (the instrumented graph). The clock on the shipped parser: `uvm_pkg_all_v2020_3_1_dpi.svh` (1.9 MB) 0.63 s → 0.37 s of CPU (median of 7, −41 %); `uvm_component.svh` 0.03 s → 0.01 s, at the timer's 10 ms; the control path, the SystemVerilog parser whose bytes did not move, 4.17 s → 4.14 s; load about 3.7, the two probes alternating.
- **What generation writes (no parse change).** The parser reads a bracket or brace as a character only after its pair rule failed, which takes the rest of the line to know. The stimuli generator writes left to right, so it could draw a stray `{` and later a stray `}`, and the parser rightly read those two as a pair with whatever parenthesis lay between them inside it: `` `include `M({ ([{}{}} ) ) `` was the generator's own text, refused. This release's pinned closure run met it (the stream moved onto it), and `closed_loop_stress.py` measured 3 refused of 16,000 samples, 2 of them this class. `@sample` on six rules (`macro_argument_stray`, `macro_argument_square_char`, `macro_argument_curly_char`, and their three `macro_default_*` twins) now declares what generation writes there: a closer or a parenthesis, the same character on every reading. Every generated opener is one a pair rule opened. The accept set and every tree stay as they were: the two new rules sit under `macro_usage_arguments`' `$text`, and the parser ignores `@sample`.
- **What the corpus says.** No file changed verdict in any reading, against `1.0.10`: 16,248 accepted and 88 refused of 16,336 (`sv_2017`), 16,241 accepted and 95 refused of 16,336 (`sv_2023`), 2,887 accepted and 56 refused of 2,943 (`verilog_2005`). Every tree is compared with the declared shape changes removed (`declared_deltas.py`, `census.py --declared-deltas`): what remains is 16 files that gain the final `blank_line` and 7 with a default group, none under `verilog_2005`, whose lane holds neither.
- **Bank:** 157 cases (98 accept, 59 reject, 31 under a named profile), 0 failures. New: `acc_undef_escaped.sv`, `acc_undef_escaped_2005.sv`, `acc_ifdef_escaped.sv`, `acc_ifdef_escaped_2005.sv`, `acc_ifdef_paren_escaped_2023.sv`, `rej_ifdef_paren_escaped_unended_2023.sv`, `acc_end_layout_comment.sv`, `acc_end_layout_mixed.sv`, `acc_end_layout_cr.sv`, `rej_cr_inside_the_file.sv`, `acc_default_square_paren.sv`, `acc_default_curly_paren.sv`, `acc_default_escaped_paren.sv`, `acc_default_pair_comma.sv`, `acc_default_stray_bracket.sv`, `rej_default_pair_takes_the_close.sv`.
- **Migrating:** a walker that joins strings is unaffected by the coalesced trivia. A walker that treats `celldefine`, `endcelldefine` or `blank_line` as having no `body` keeps working: it never read one. One that matches a `macro_default_atom`'s kind must add `square_group` and `curly_group`, or fall through to its unknown-shape branch.

## Release 1.0.10 / Contract 1.0.10 Highlights — the SystemVerilog family's SIXTH tolerated spelling, under `sv_2023_tolerant` alone (`SV-CORPUS-GRAD.13c.2v.22`; ledger `SVPP-0016`); schema 7 unchanged

Landed 2026-11-04 (PGEN-SV-CORPUS-GRAD-0476); decided 2026-10-26 by a call the director delegated (the 2026-10-26 addendum of
`docs/decisions/project_sv_opt_in_tolerance_profile.md`, the ruling of the `.41` kind: IEEE 1800-2023 §22.2 refuses, IEEE
1800-2017 reads, Verilator 5.050 and Icarus 13.0 accept, the corpus writes it in 9 files with OpenTitan's CIP header among them).

- **What changed:** under `sv_2023_tolerant` a `` `define ``'s formal argument list may continue over physical lines with
  no backslash — ONE gated rule, `tolerated_formal_newline := /\r?\n/` under `@profiles: ["sv_2023_tolerant"]`, an alternative
  of `formal_ws` beside the 2005 / 2017 `formal_newline` (named for the closed list; `SV-TOLERANT-PROFILE-SUPERSET` now runs
  on both of the family's grammars). No AST shape moves: schema `7` and the 112 annotations are unchanged.
- **What did not change — the strict profiles:** the corpus census of this parser against `1.0.9` moved no `sv_2017`,
  `sv_2023` or `verilog_2005` row (0 transitions and 0 moved trees in each reading, read like for like: 16,248, 16,241 and 2,887 accepted files byte-identical, every rejection table byte-identical); the bank reads 141 cases — 85 accept, 56 reject, 27 under a named profile, 0 failures — the three new cases among them. `sv_2023` keeps refusing the form by §22.2, and
  the expander's `define` arm names this profile as the reading that admits it.
- **The expander's reading:** the tree reading of the corpus under `sv_2023_tolerant` returns the eight rows the spelling
  had refused under `1.0.9` — 4 pass (`cip_base_pkg.sv`, `dimensions.v`, `t_array_pattern_concat.v`, `t_property_until.v`) and 4 fail at the stage's own positions (`cip_base_vseq.sv:21:47`, `cip_base_vseq__tl_errors.svh:32:64`, `cip_tl_seq_item.sv:6:42` reached from `cip_seq_list.sv`, `t_preproc_def09.v:12:1`), the stage and the tree agreeing on all eight, while under `sv_2023` the tree refuses all eight by §22.2; the stage's three pipeline readings re-derived on the rebuilt probe: moved=0 in all nine pipeline tables, the three readings 3,136 / 12,707 / 493, 3,095 / 12,748 / 493 and 3,077 / 12,766 / 493 (fail / pass / preprocess-fail) as before the build.
- **Not admitted** (refused under both 2023 profiles): a formal list continued by a backslash, a directive split over lines
  (`br_gh782*`), a comment inside the list — the tools disagree or the corpus is silent (the addendum's *What this does not do*).
- **Bank:** `acc_formals_multiline_tolerant.sv`, `rej_formals_backslash_tolerant.sv`, `rej_formals_comment_tolerant.sv`.

## Editions and Profiles (release 1.0.9)

From release `1.0.9` the parser reads compiler directives the way a named IEEE edition reads them
(`SV-CORPUS-GRAD.13c.2v.9`, by director ruling 2026-10-18: *"give the grammar per-edition profils"*). The profiles are
the SystemVerilog family's own names, so a consumer hands this parser the profile it hands the SystemVerilog parser:

| profile | edition | request spellings (`@profile_alias`) |
|---|---|---|
| `sv_2017` — **the default** (`@default_profile`) | IEEE 1800-2017 clause 22 | `2017`, `ieee1800-2017`, `ieee_1800_2017` |
| `sv_2023` | IEEE 1800-2023 clause 22 | `2023`, `ieee1800-2023`, `ieee_1800_2023` |
| `sv_2023_tolerant` | as `sv_2023` plus ONE tolerated spelling since `1.0.10`: a `` `define ``'s formal argument list continued over physical lines, no backslash — the SystemVerilog family's sixth tolerated spelling and its first in this grammar (`docs/decisions/project_sv_opt_in_tolerance_profile.md`; `tolerated_formal_newline`) | — |
| `verilog_2005` | IEEE 1364-2005 clause 19 | `1364-2005`, `ieee1364-2005`, `ieee_1364_2005` |

An unspecified profile reads IEEE 1800-2017, as the expansion stage's unprofiled reading does; the generated parser
carries `DEFAULT_GRAMMAR_PROFILE = "sv_2017"`, and `set_grammar_profile(None)` restores it.

**What differs** — every row a reproducer in the census bank (`docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/bank/`,
read under each profile it splits), every rule cited to the in-repo clause in `docs/tasks/SV-CORPUS-GRAD.md` leaf
`.13c.2v.13`:

| the form | `verilog_2005` | `sv_2017` | `sv_2023` |
|---|---|---|---|
| `` `ifdef ( expr ) `` / `` `elsif ( expr ) `` (`! && \|\| -> <->`) | refused | refused | derived |
| a triple-quoted string `"""…"""` | refused | refused | derived |
| `version_specifier` | the four `1364-*` | adds `1800-2005` … `1800-2017` | adds `1800-2023` |
| a directive's tokens over several lines (a formal list included; a block comment crossing a line inside the directive counts) | derived | derived | refused (§22.2 *"all on one line"*; since `1.0.10` `sv_2023_tolerant` admits ONE case — a `` `define ``'s formal list continued by newlines alone) |
| a block comment in macro text crossing a line without a backslash | refused (since `1.0.24` also where the comment closes on a later line with nothing after it; through `1.0.23` that one form was accepted, ledger `SVPP-0058`) | refused (the same) | derived |
| an escaped macro name's formals after its terminating white space | macro text | macro text | formals |
| `` `include <file> ``, formal defaults, `` `" `` / `` `\`" `` / ``` `` ``` | refused | derived | derived |
| `` `undefineall `` | a macro usage | the directive | the directive |
| a directive's name as a macro name | refused (its 19) | refused (its 22) | refused (its 22) |

Identical in every profile: `` `pragma ``, `` `default_nettype `` (Syntax 22-7's eleven values), `` `line ``, `` `undef ``,
`` `include ``'s line rule, and a macro usage in any directive parameter (a defined macro *"can be used anywhere"*).

## Resolved Defects — `SVPP-0010` … `SVPP-0015`, and the ordered gaps (fixed in release 1.0.9, schema 6 → 7)

| ledger | the `1.0.8` behaviour | `1.0.9` |
|---|---|---|
| `SVPP-0010` | a block comment opened after code on its line was not opaque — a directive word on a following line inside it was read as a directive (Surelog `tests/PPComment/dut.sv`) | passthrough text is lexed; the comment hides it |
| `SVPP-0011` | a passthrough line was not lexed — a string left open at its line end passed (seven suite error tests) | an unclosed string or comment is refused in every group |
| `SVPP-0012` | text after `` `ifdef X `` / `` `else `` / `` `endif `` on its line was the directive's `tail`, after `` `elsif X `` part of its condition | the group's first item; `tail` holds a trailing comment only |
| `SVPP-0013` | a formal list that did not parse fell back to an OBJECT-LIKE define (`(typ,` as text) — multi-line lists, an empty default (UVM's `uvm_declare_type_alias(TYPE,NAME,SFX=)`), a comment between formals | a `(` right after the name always opens the list; newlines and empty defaults per edition; a comment there is refused |
| `SVPP-0014` | the punctuation terminals were string terminals whose default skip crossed newlines and comments — a define body ran on into a next line opening with `(` | every punctuation terminal is a regex; a define ends at its line end |
| `SVPP-0015` | a macro usage's actual arguments inside a directive parameter were plain runs between balanced parentheses: `` `include `M(")") `` was refused, a `)` inside a comment closed the list, and `` `M("unclosed) `` passed | the actuals are lexed per §22.5.1: a string, a block comment and an escaped identifier are atoms, a parenthesis inside `[ ]` / `{ }` is a character; an open string is refused |

And the gaps release `1.0.8` listed as ordered fixed: a conditional written on one line is ACCEPTED (`.13c.2v.10`); a
line inside a conditional group that does not parse is RECORDED as a `malformed_directive` item, not refused — liveness
is the expansion stage's to decide (`.13c.2v.10`); the per-edition profiles above (`.13c.2v.9`); a macro name may be an
escaped identifier and may not be a directive's name (`.13c.2v.8`). A directive may begin anywhere on a line (1800-2023
§22.2), except `` `include `` and `` `line ``.

**Found before the release, fixed in it** (`SV-CORPUS-GRAD.13c.2v.16`: the certificate's generated samples, which reach
forms no corpus file holds, refused where the first `1.0.9` build did): a define with no macro text that ENDS THE FILE
after white space or a comment (`` `define A `` with a trailing space and no newline) is accepted, as `1.0.8` did; a
formal default that is ONLY a comment (`` `define M(a=/*c*/) x ``) is a function-like define's default — `1.0.8`
accepted it only through `SVPP-0013`'s object-like fallback, with `formals: []`; and under `sv_2023` a block comment
that crosses a line inside a directive — between its tokens, in a formal default, in a `` `pragma `` — is refused, as
the edition table above says (the first build let a comment carry the directive onto a second line).

**Measured on the generated parser** (`census.py`, the release probe, against the `1.0.8` probe): the default reading (IEEE 1800-2017) over the 16,336-file SystemVerilog corpus — `fail → pass 14`, `pass → fail 38` (the suites' own error tests, strings split between a macro and its usage, `` `" `` / ``` `` ``` outside macro text, comments between formals, an empty formal list, two 1800-2023 forms — none valid under its reading), 88 refusals each adjudicated in `residual_dispositions.tsv`, 82 previously accepted trees moved, each attributed; the `sv_2023` reading 95 refusals, the `verilog_2005` reading over its own 2,943-file lane 56, each adjudicated in its own table; the bank 119 / 119 (19 cases under a named profile); the error-test half: of the 82 preprocessor-themed suite error tests the default reading refuses 47, and each of the 35 it accepts carries a written reason (`error_test_dispositions.tsv`).

## Resolved Defects — `SVPP-0005` … `SVPP-0009` (fixed in release 1.0.8, schema 5 → 6)

- **How they were found:** the first corpus reading this parser has had (`SV-CORPUS-GRAD.13c.2v.2`,
  `docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/census.py`): the GENERATED parser inside the release
  `parseability_probe`, run over the 16,336 files the SystemVerilog lanes read — every one a preprocessor input
  whatever its SystemVerilog verdict. Release `1.0.7` refused **4,477** of them.
- **`SVPP-0005` — valid clause-22 text refused.** A passthrough line could not BEGIN with a backtick
  (`` non_directive_text := inline_trivia /[^`\r\n][^\r\n]*/ ``), so a line opening with a text macro usage
  (§22.5.1 Syntax 22-3; `` `__FILE__ `` / `` `__LINE__ `` are macros, §22.13) was refused — 4,182 files; seven
  directives had no production (§22.3 `` `resetall ``, §22.5.3 `` `undefineall ``, §22.9 `` `unconnected_drive `` /
  `` `nounconnected_drive ``, §22.11 `` `pragma ``, §22.12 `` `line ``, §22.14 `` `begin_keywords `` /
  `` `end_keywords ``) — 243 files; and `` `include `MACRO `` (§22.5.1, both editions: *"The `` `include ``
  directive can be followed by a macro, instead of a string literal"*) was refused. **Fix:** eight `pp_item` kinds,
  an `include_path` `macro` kind, and `pp_non_directive_line := !directive_keyword non_directive_text newline?` with
  a backtick-identifier alternative — the lookahead over the twenty §22.1 keywords is what keeps a MALFORMED
  directive (`` `timescale 1ns ``, a stray `` `else ``) refused.
- **`SVPP-0006` — a continued define body cut at its first line.** `` `define M(a) a + \ `` + `  b` gave the body
  `text "a + \\"` and a separate `non_directive_line` for `  b` (§22.5.1: the newline *"shall be preceded by a
  backslash"*). **Fix:** `{kind: "line_continuation"}` in `macro_body_fragment`; the text run consumes a backslash
  only with the character after it. 38 corpus trees.
- **`SVPP-0007` — `` `include "a.sv" x `` accepted.** §22.4 (both editions): *"Only white space or a comment may
  appear on the same line as the `` `include `` compiler directive"*. **Fix:** `pp_include` requires the end of the
  line (`line_end := /\r?\n|\z/`). No corpus file moved.
- **`SVPP-0008` — `` `define M (x) y `` read as function-like.** §22.5.1 (2017): *"The left parenthesis shall follow
  the text macro name immediately, with no space in between"* — the macro is object-like, with the text `(x) y`; the
  expansion stage always read it so. **Fix:** `formals_open := /\(/`, a regex token that skips nothing.
- **`SVPP-0009` — macro text refused or split wrongly.** No `` `\`" `` arm; a plain string literal was not an atom,
  so a backtick inside it ended the text run and `(` `)` `,` `?` `:` split it, though *"Macro substitution and
  argument substitution shall not occur within string literals"*; a backtick in a `//` comment ended the run; a
  quoted comma in a default broke the formals. **Fix:** `{kind: "escaped_quote"}`; block comments, `//` comments
  (up to a continuation backslash) and plain strings are atoms of `macro_body_text`; strings of `macro_default_text`.
  31 corpus trees moved, each at a string literal.
- **Verification:** `census.py --probe` (release `1.0.8`) `--before` (the `1.0.7` probe): rejections
  **4,477 → 64**, **zero `pass → fail`**, every residual adjudicated in `residual_dispositions.tsv` (34 suite error
  tests, 16 refused by a clause, 12 valid text routed to `SV-CORPUS-GRAD.13c.2v.8` / `.9` / `.10`, 2 malformed directives inside a skipped group —
  every one of the 14 a known gap ordered fixed, see [Known Gaps](#known-gaps)); 11,790 of the 11,859 previously accepted trees byte-identical and the 69 that moved
  each attributed (38 continuation, 31 string atom), the same sets the interpreter measured on the prototype before
  the build; the clause-22 bank `census.py --bank` 66/66 (42 ACCEPT, 24 REJECT); the certificate sweep
  `fully_certified=true UNKNOWN=0 sample_parse_failures=0` at all 32 seeds 0–31 (117 rules: 115 witnessed, 2 proven);
  the shape manifest's thirteen samples, seven of them JSON-pointer pins of the trees above.
- **Consumer impact:** additive for the new kinds; breaking for the four corrected classes and for any consumer that
  dispatched `pp_item` / `macro_body_fragment` by branch INDEX rather than `kind` — hence schema `5 → 6`.

## AST-Shape Corrections — 1.0.3 (POST-SV-AUDIT) — `macro_formals` Category-A raw-envelope → clean list; schema 2 → 3

Landed 2026-05-17. The POST-SV-AUDIT static classification pass
(`docs/POST_SV_AUDIT_LEDGER.md`, leaf POST-SV-AUDIT.2.1, tracked
`PGEN-POST-SV-AUDIT-0002`) found one static-conclusive Category-A
raw-envelope misuse in `grammars/systemverilog_preprocessor.ebnf`. It
is corrected, the parser is regenerated, and the manifest inventory is
re-locked. This is **not** a released-parser bug (no
`<invalid_sequence_access>`, no crash) — it is a deliberate
audit-driven AST-shape correction, so it carries a schema bump but is
**not** logged in `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`
(that ledger is reserved for the `<invalid_sequence_access>`
corruption/crash class — `SVPP-0001` et al.).

- **`macro_formals` raw `{first, rest}` envelope (Category-A,
  `PGEN-POST-SV-AUDIT-0002`).** For a parameterised `` `define``,
  `pp_define.formals` is the typed `macro_formals` object. The
  `1.0.1`/`1.0.2` grammar was

  ```ebnf
  macro_formals := lparen macro_formal (comma macro_formal)* rparen
                -> {first: $2, rest: $3}
  ```

  which bound `rest` to the **raw iteration envelope**
  `[[comma, macro_formal], …]` — every consumer had to index past the
  `comma` separator on each iteration to reach the next `macro_formal`.
  This is a static-conclusive Category-A pure-single-token-separator
  list misuse (the `comma` carries no payload a consumer needs). **Fix
  (the canonical `object_properties` extraction-spread idiom):** drop
  the separator and emit a clean flat list:

  ```ebnf
  macro_formals := lparen macro_formal (comma macro_formal)* rparen
                -> [$2, $3::2*]
  ```

  `macro_formals` is still one rule with one annotation — only its
  annotation form changed (`annotation_type` `return_object` →
  `return_array`; `normalized_text` `{first: $2, rest: $3}` →
  `[$2, $3::2*]`). Real captured before→after for input
  `` `define M(a, b, c) a+b+c `` (verified via `parseability_probe`), at
  `pp_define.formals`:

  - **Before (≤ schema 2 / release 1.0.2):**
    `{"first": {"default": [], "name": [[], "a"]}, "rest": [[[[], ","], {"default": [], "name": [[" "], "b"]}], [[[], ","], {"default": [], "name": [[" "], "c"]}]]}`
  - **After (schema 3 / release 1.0.3):**
    `[{"default": [], "name": [[], "a"]}, {"default": [], "name": [[" "], "b"]}, {"default": [], "name": [[" "], "c"]}]`
    — a clean flat list of `macro_formal` `{name, default}` objects, in
    source order. No `<invalid_sequence_access>` anywhere (this is a
    clean Category-A shape improvement, **not** the inline-alternation
    corruption class of `SVPP-0001`).

  Consumers now iterate `pp_define.formals` directly as the
  `macro_formal` array — no `.first` / `.rest` split, no separator to
  skip. A consumer written against `1.0.2` that walked
  `formals.first` + `formals.rest[][1]` must repin to schema `3` and
  treat `formals` as a flat `macro_formal[]`.

Annotation count: **66** (unchanged — `macro_formals` was, and remains,
one rule / one annotation; no count delta). **28** distinct rules
(unchanged). The annotation-type mix is now **65 `return_object` + 1
`return_array`** (the single `return_array` is `macro_formals`; it was
the only `return_object` → `return_array` change). Same accept set (no
grammar acceptance change — purely the annotation-form change). Schema
bumped `2 → 3` because `pp_define.formals` (`macro_formals`) changed
shape in a consumer-visible way. Gate-locked:
`cargo test --lib --features generated_parsers systemverilog_preprocessor_ast_shape_contract`
and
`make -C rust SHELL=/opt/homebrew/bin/bash systemverilog_preprocessor_parser_book_gate`.

> **Audit-campaign note:** POST-SV-AUDIT.2.1 is the first Category-A
> fix of the POST-SV-AUDIT.2 worklist
> (`docs/POST_SV_AUDIT_LEDGER.md`). The remaining Category-A
> raw-envelope list rules in `rtl_frontend.ebnf`, `vhdl.ebnf`, and
> `systemverilog.ebnf` are tracked separately as their own
> POST-SV-AUDIT.2.x slices; this release corrects
> systemverilog_preprocessor only. Distinct from the `SVPP-0001`
> inline-alternation-`$N` corruption class — that was a released-parser
> bug (`docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`); this
> Category-A correction is not.

## Release 1.0.2 / Contract 1.0.2 Highlights — SVPP-0001 correctness fix (pp_if_branch.keyword); schema 1 → 2

Landed 2026-05-16. A worked-example pass surfaced that the `1.0.1`
baseline shipped one return-annotation defect (`SVPP-0001`) that the
(root-keys-only) shape-contract regression lock did not catch. It is
fixed, the parser is regenerated, and the manifest inventory is
tightened to the full 66-entry surface so the corrected shape is now
machine-locked.

- **`pp_if_branch.keyword` `<invalid_sequence_access>` (SVPP-0001).**
  For any `` `ifdef`` / `` `ifndef`` conditional input,
  `items[].body.if_branch.keyword` emitted a malformed nested object
  containing three `"<invalid_sequence_access>"` strings instead of the
  keyword token. Root cause:
  `pp_if_branch := (kw_ifdef | kw_ifndef) macro_name directive_tail?
  newline pp_item* -> {keyword: $1, macro: $2, tail: $3, items: $5}`
  bound `$1` to an **inline alternation group**
  `(kw_ifdef | kw_ifndef)`, which corrupts the positional model so the
  rule's own annotation is mis-recursed. **Fix (proven RTL-CE-Slice-2 /
  `systemverilog.ebnf` op-chain idiom):** the inline alternation is
  lifted into a **named** rule:

  ```ebnf
  pp_if_keyword := kw_ifdef  -> {kind: "ifdef"}
                 | kw_ifndef -> {kind: "ifndef"}
  pp_if_branch  := pp_if_keyword macro_name directive_tail? newline pp_item*
                -> {keyword: $1, macro: $2, tail: $3, items: $5}
  ```

  `pp_if_branch`'s annotation is **unchanged** — only `$1` now binds
  the clean named `pp_if_keyword` rule instead of the inline group. The
  fixed shape for input
  `` `ifdef X\n`define A 1\n`else\n`define B 2\n`endif\n`` is
  `pp_conditional` = `{if_branch, elsif_branches, else_branch}`;
  `if_branch` = `{keyword: {kind: "ifdef"}, macro: [[" "], "X"],
  tail: [], items: [{kind: "define", …}]}`. `if_branch.keyword` is now
  the typed polarity object `{kind: "ifdef"}` (or `{kind: "ifndef"}`) —
  **no** `<invalid_sequence_access>` anywhere. Consumers read the
  `` `ifdef`` vs `` `ifndef`` polarity directly from
  `if_branch.keyword.kind`; the guard macro stays at the outer
  `if_branch.macro`.

Annotation count: **66** (was 64; +2 = the new `pp_if_keyword`
`return_object` branches `{kind: "ifdef"}` / `{kind: "ifndef"}`). **28**
distinct rules (was 27; +1 = `pp_if_keyword`). All 66 remain
`annotation_type: "return_object"`. Same accept set (no grammar
acceptance change — purely the alternation lift + its 2 branch
annotations). Schema bumped `1 → 2` because `pp_if_branch.keyword`
changed shape in a consumer-visible way (was the malformed
`<invalid_sequence_access>` object, now the typed `{kind}` polarity
discriminator). Gate-locked:
`cargo test --lib --features generated_parsers systemverilog_preprocessor_ast_shape_contract`
and
`make -C rust SHELL=/opt/homebrew/bin/bash systemverilog_preprocessor_parser_book_gate`.

> **Systemic note:** the inline-operator-alternation antipattern that
> caused `SVPP-0001` also exists in `grammars/rtl_frontend.ebnf` and
> `grammars/vhdl.ebnf` `binop_chain` levels (same
> `<invalid_sequence_access>` empirically confirmed for rtl_frontend
> `a + b`), and was the same root cause fixed for `rtl_const_expr` in
> RTL-CE-Slice-2 (`docs/contracts/PGEN_RTL_CONST_EXPR_PARSER_INTEGRATION_CONTRACT.md`
> Release 1.0.2 systemic note). Those families' corrections are tracked
> separately as their own slices + bug-ledger entries; this release
> fixes systemverilog_preprocessor only.

## Release 1.0.1 / Contract 1.0.1 Highlights — SVPP-Slice-1: full grammar typed (40+ rules / 63 annotations)

Single comprehensive slice landed on 2026-05-14 covering the entire grammar surface:

```ebnf
# File root (pre-existing)
systemverilog_preprocessor_file  -> {type: "systemverilog_preprocessor_file", items}

# Dispatch wrapper (10 kinds)
pp_item                          -> {kind: "define" | "undef" | "include" | "timescale"
                                          | "default_nettype" | "celldefine" | "endcelldefine"
                                          | "conditional" | "non_directive_line" | "blank_line",
                                     body?}

# Per-directive shapes (7)
pp_define                        -> {name, formals, body}
pp_undef                         -> {name, comment}
pp_include                       -> {path, comment}
pp_timescale                     -> {unit, precision, comment}
pp_default_nettype               -> {nettype, comment}
pp_celldefine                    -> {comment}
pp_endcelldefine                 -> {comment}

# Include path + nettype (2 kinds each)
include_path                     -> {kind: "quoted"|"angle", text}
nettype_value                    -> {kind: "identifier"|"none", body?}
time_literal                     -> {value, unit}

# Conditional compilation (5 nodes)
pp_conditional                   -> {if_branch, elsif_branches, else_branch}
pp_if_branch                     -> {keyword, macro, tail, items}
pp_elsif_branch                  -> {condition, items}
pp_else_branch                   -> {tail, items}
pp_endif                         -> {tail}

# Condition expression (12-kind atom)
condition_expr                   -> {atoms}
condition_atom                   -> {kind: "token_paste"|"stringize"|"macro_reference"|"text"
                                          |"lparen"|"rparen"|"comma"|"question"|"colon"
                                          |"logical_or"|"logical_and"|"bang", body?}

# Macro formals + default values (8-kind atom)
macro_formals                    -> {first, rest}   # 1.0.1/1.0.2 shape; corrected to [$2, $3::2*] (clean macro_formal list) in 1.0.3 / schema 3 — see "AST-Shape Corrections — 1.0.3"
macro_formal                     -> {name, default}
macro_default_value              -> {atoms}
macro_default_atom               -> {kind: "token_paste"|"stringize"|"macro_reference"|"text"
                                          |"lparen"|"rparen"|"question"|"colon", body?}

# Macro body fragment (9 kinds)
macro_body                       -> {fragments}
macro_body_fragment              -> {kind: "token_paste"|"stringize"|"macro_reference"|"text"
                                          |"lparen"|"rparen"|"comma"|"question"|"colon", body?}

# Passthrough lines
pp_non_directive_line            -> {text}
pp_blank_line                    -> {kind: "blank"}
```

Annotation count: **64** (was 1 / foundation baseline). Same accept set.

## AST Envelope and pp_item Dispatch

This section is the consumer-facing dispatch contract: how a downstream
integrator goes from the host AST-dump call to a typed
systemverilog_preprocessor tree, and how to branch on the top-level
discriminators.

Every grammar rule shown in this chapter and the next is a **derived block**: `scripts/svpp_contract_reference.py`
copies it from `grammars/systemverilog_preprocessor.ebnf`, comments dropped, and the doctrine `SVPP-CONTRACT-REFERENCE`
refuses a commit in which a block differs from the grammar, or in which the prose under a block was last read against
other rule text. In a rule, the annotation after `->` is the value a consumer reads, and `$N` is the value of the
rule's N-th element. A rule with no annotation returns the recursive envelope (see the [Glossary](#glossary)).
Through `1.0.16` these chapters quoted the rules by hand, and nine of the thirty-one quotes had drifted from the grammar.

<!-- BEGIN DERIVED svpp_contract_reference.py totals -->
<!-- END DERIVED svpp_contract_reference.py -->

The curated per-rule reference is `docs/systemverilog_preprocessor_parser_book/src/rules-top-level.md`; its grammar
rules are derived blocks too. The book's worked examples are replayed by no gate (`SV-CORPUS-GRAD.13c.2v.37`).

### The `AstDumpPayload` envelope

The AST-dump host entry points (the generic
`parse_grammar_profile_ast_dump*` family and the named-result form
`parse_grammar_profile_ast_dump_named`, used with grammar family
`systemverilog_preprocessor` and one of its profiles, see
[Editions and Profiles](#editions-and-profiles-release-109)) return — on success —
an `AstDumpPayload` (defined in `rust/src/embedding_api.rs`, contract in
`rust/docs/EMBEDDING_API_CONTRACT.md`). It is a canonical-JSON payload
string plus truncation metadata, with exactly four fields:

| Field | Type | Meaning |
|---|---|---|
| `dump_json` | string | The canonical (key-sorted) JSON encoding of the parser's node for the entry rule: `{content: {Json: <tree>}, rule_name, span}`. Parse the string; the `systemverilog_preprocessor_file` root object described below is its `content.Json`, `rule_name` names the entry rule and `span` is the byte range it read. Through `1.0.16` this row said the string parses to the root object itself. It does not: run as written, the book's examples read `Null` at the top-level `type` (`SV-CORPUS-GRAD.13c.2v.37`). |
| `truncated` | bool | `false` for a complete dump; `true` when `max_ast_bytes` was exceeded and `dump_json` instead carries the truncation diagnostic envelope. |
| `full_bytes` | int | Byte length of the full encoded AST payload (before any truncation). |
| `emitted_bytes` | int | Byte length actually placed in `dump_json`. Equals `full_bytes` when not truncated. |

When `truncated` is `true`, `dump_json` is replaced by a deterministic
truncation diagnostic envelope (not the AST). That envelope carries
`pgen_dump_contract_version` (currently `1`), `kind:
"pgen_ast_dump_truncation"`, `truncated: true`, `dump_kind:
"parser_return_ast"`, `max_bytes`, `full_bytes`, and `reason`. Consumers
must check `truncated` (or, equivalently, the presence of
`pgen_dump_contract_version` / `kind == "pgen_ast_dump_truncation"` in
the parsed `dump_json`) before treating `dump_json` as a
systemverilog_preprocessor AST. If `max_ast_bytes` is too small to fit
even the diagnostic envelope, the API returns `E_INVALID_LIMITS`
instead.

> Accuracy note: the live `AstDumpPayload` struct exposes precisely
> `dump_json` / `truncated` / `full_bytes` / `emitted_bytes`. The
> `pgen_dump_contract_version` / `schema_version` / `grammar` / `profile` /
> `root` keys are **not** members of `AstDumpPayload` itself —
> `pgen_dump_contract_version` appears only inside the truncation
> diagnostic envelope, the schema axis is the **AST-dump schema version**
> of [Contract Identity](#contract-identity), tracked in
> [Schema Versioning](#schema-versioning), the grammar family is the fixed
> `systemverilog_preprocessor` label, and the profile is the one the caller
> names (unnamed, the grammar's default, `sv_2017`). The "root" is the
> `systemverilog_preprocessor_file` object documented next, found at
> `content.Json` of the parsed `dump_json`. This contract
> documents the surface as it exists in `rust/src/embedding_api.rs`, not
> an idealized envelope. Where this prose and the inventory disagree, the
> inventory wins.

### The `systemverilog_preprocessor_file` root

The tree inside the parsed `dump_json`, its `content.Json`, is for a successful
systemverilog_preprocessor parse a single typed root object:

<!-- BEGIN DERIVED svpp_contract_reference.py rules: systemverilog_preprocessor_file | prose-read-at: 4dbe515584c2 -->
<!-- END DERIVED svpp_contract_reference.py -->

The rule's second element, `refused_top_level?`, puts nothing in the tree: the annotation reads `$1` alone. It is there
so that a line deriving no item is refused by name, with the clause it breaks (since `1.0.12`); an input it reads is
refused, never accepted.

```json
{
  "type": "systemverilog_preprocessor_file",
  "items": [ /* array of pp_item shapes, source order */ ]
}
```

Consumers dispatch on `obj["type"] == "systemverilog_preprocessor_file"`
at the root, then iterate `obj["items"]` — each element is one typed
`pp_item` object in source order. This is the only rule that carries a
`type` discriminator at the dispatch level; every other dispatcher uses
`kind`.

### The 18-branch `pp_item` dispatch

`pp_item` is the primary top-level dispatcher. It returns an 18-kind
`kind`-tagged object (10 kinds through `1.0.7`; `1.0.8` added the eight kinds of the seven
clause-22 directives the grammar had not derived). Consumers dispatch on `obj["kind"]`. Every kind
carries a `body` holding the underlying typed shape (since `1.0.11`, schema `8`; through `1.0.10`
`"celldefine"`, `"endcelldefine"` and `"blank_line"` had none).

Since `1.0.15` the sixteen directive kinds are the alternatives of `pp_directive`, which `pp_item` reads behind one
lookahead: a line whose first character after its white space and block comments is not a backtick enters none of
them. `pp_item` rebuilds the directive's object, so the value a consumer reads is the one it read before:

<!-- BEGIN DERIVED svpp_contract_reference.py rules: pp_item pp_directive directive_ahead | prose-read-at: b8e1eaef0e60 -->
<!-- END DERIVED svpp_contract_reference.py -->

| `kind` | `body` shape (fields) | Underlying rule (`grammars/systemverilog_preprocessor.ebnf`) |
|---|---|---|
| `"define"` | `{name, formals, body, end}` — `formals` is `[]` when there is no `(...)` formal list (and, since `1.0.8`, when white space separates the name from a parenthesis — `SVPP-0008`); `body` is `[]` for a `` `define`` with no text; `end` is the layout after the last fragment and the newline (`1.0.11`) | `pp_define` (an alternative of `pp_directive`) |
| `"undef"` | `{name, comment}` | `pp_undef` (an alternative of `pp_directive`) |
| `"include"` | `{path, comment}` — `path` is the typed `include_path`; the line must end after it (`SVPP-0007`) | `pp_include` (an alternative of `pp_directive`) |
| `"timescale"` | `{unit, precision, comment}` — `unit` / `precision` are time literals `{value, unit}`; `{macro, comment}` when the whole specification is one macro usage | `pp_timescale` (an alternative of `pp_directive`) |
| `"default_nettype"` | `{nettype, comment}` — `nettype` is `{kind: "identifier", body}` | `pp_default_nettype` (an alternative of `pp_directive`) |
| `"celldefine"` | `{comment}` (since `1.0.11`; no `body` through `1.0.10`) | `pp_celldefine` (an alternative of `pp_directive`) |
| `"endcelldefine"` | `{comment}` (since `1.0.11`; no `body` through `1.0.10`) | `pp_endcelldefine` (an alternative of `pp_directive`) |
| `"resetall"` | `{comment}` (§22.3; `1.0.8`) | `pp_resetall` (an alternative of `pp_directive`) |
| `"undefineall"` | `{comment}` (§22.5.3; `1.0.8`) | `pp_undefineall` (an alternative of `pp_directive`) |
| `"unconnected_drive"` | `{drive, comment}` — `drive` is `{kind: "pull0"}` or `{kind: "pull1"}` (§22.9; `1.0.8`) | `pp_unconnected_drive` (an alternative of `pp_directive`) |
| `"nounconnected_drive"` | `{comment}` (§22.9; `1.0.8`) | `pp_nounconnected_drive` (an alternative of `pp_directive`) |
| `"pragma"` | `{name, expressions, comment}` — Syntax 22-8; nothing may follow on the line (§22.11; `1.0.8`) | `pp_pragma` (an alternative of `pp_directive`) |
| `"line"` | `{number, filename, level}` — Syntax 22-9; white space only on the line, no comment (§22.12; `1.0.8`) | `pp_line` (an alternative of `pp_directive`) |
| `"begin_keywords"` | `{version, comment}` — one of the nine Syntax 22-10 specifiers (§22.14; `1.0.8`) | `pp_begin_keywords` (an alternative of `pp_directive`) |
| `"end_keywords"` | `{comment}` (§22.14; `1.0.8`) | `pp_end_keywords` (an alternative of `pp_directive`) |
| `"conditional"` | `{if_branch, elsif_branches, else_branch}` — the conditional-compilation tree | `pp_conditional` (an alternative of `pp_directive`) |
| `"non_directive_line"` | `{text, end}` — a passthrough source line, including one that OPENS with a text macro usage since `1.0.8` (`SVPP-0005`); `end` is the run's terminator (`1.0.11`) | `pp_non_directive_line` |
| `"blank_line"` | `{kind: "blank", text}` — `text` is the line's bytes, its layout and terminator (since `1.0.11`; no `body` through `1.0.10`) | `pp_blank_line` |

There are exactly these **18** kinds: sixteen `return_object` annotations on `pp_directive` (its branch indices 0–15,
in the order of the table) and two on `pp_item` (the non-directive line and the blank line). `pp_item`'s first
alternative carries one more, which copies the directive's `kind` and `body`. Dispatch on `kind`, never on an index:
the indices shifted in `1.0.8`, and the directive kinds moved to `pp_directive` in `1.0.15`.

### Per-directive shapes

Below the dispatch stand `pp_conditional` (its own section, below) and fifteen directive rules: the seven of `1.0.1`
and the eight clause-22 directives of `1.0.8`. Each returns a named-field object, which is the `body` of its `pp_item`
kind.

<!-- BEGIN DERIVED svpp_contract_reference.py rules: pp_define pp_define_escaped_formals define_end pp_undef pp_include include_path pp_timescale timescale_value p_time_literal pp_default_nettype nettype_param nettype_value pp_celldefine pp_endcelldefine pp_resetall pp_undefineall pp_unconnected_drive drive_param p_pull_drive pp_nounconnected_drive pp_pragma pragma_expression_list pragma_expression pp_line pp_begin_keywords version_param pp_end_keywords directive_comment_tail p_macro_usage | prose-read-at: c36df9ea3687 -->
<!-- END DERIVED svpp_contract_reference.py -->

**Release `1.0.17`, schema `9` — every byte is in a field (`SVPP-0032`).** Through `1.0.16` a directive returned the fields
listed below and nothing else: its own word, the layout before it, its line end and some separators were in no field. They
are fields now, added beside the others; no field that existed changed.

- **`keyword`** (every directive): the directive's word as a token, with what stands before it on its line (white space and
  block comments) as its layout. `` ` `undef M` `` with a leading space reads `` keyword: [[" "], "`undef"] ``.
- **`end`** (every directive): the line end. For most it is `[[layout], "\n"]`, the layout being what follows the `comment`
  field, and `[]` when the file ends at the directive with no newline. `` `include `` and `` `pragma `` must end their line, and
  theirs is the newline as a string, `"\n"`. `` `define `` has had `end` as a string since `1.0.11`.
- **`pp_timescale.slash`**: the `/` as a token; a comment before it is in its layout.
- **`pp_unconnected_drive.drive.token`**: the word `pull0` or `pull1` as a token, beside its `kind`.
- **`pp_define.formals_open`** and **`formals_close`**: the list's parentheses, `"("` as a string (nothing may stand before
  it) and `)` as a token. Both are absent on a macro with no formal list. `pp_define_escaped_formals` also returns
  `name_end`, the one white-space character that ends the escaped name.
- **`lead`** on a macro usage that stands as a `` `line `` parameter: the white space before it.

A file's text is its tree's strings, read in the order the annotations give the fields. That is checked, not asserted:
`docs/tasks/artifacts/sv_corpus_grad/svpp_round_trip/roundtrip.py` derives the order from this grammar and rebuilds every
corpus file at each release.

What the fields hold, read on the shipped parser with `--parse-dump-ast`, one fixture per directive:

- **A token** (`name`, `number`, `filename`, `level`, `version`, a `pragma` keyword) is the envelope `[[layout], "text"]`:
  the white space before the token as a list of runs (`[]` when there is none), then its text. `` `undef M `` reads
  `name: [[" "], "M"]`; `` `line 3 "f.sv" 1 `` reads `filename: [[" "], "\"f.sv\""]`.
- **`comment`** is the rest of the directive's line, its white space and an optional `//` comment: `[[], []]` when the
  line ends at the directive.
- **`pp_define`** returns `{keyword, name, formals, body, end}`, and `formals_open` and `formals_close` when it has a formal list. `formals` is `[]` for a macro without a formal list, and also
  when white space separates the name from a parenthesis (`SVPP-0008`); otherwise it is the list of `macro_formal`
  ([below](#the-macro_default_atom-kinds)). `body` is `[]` for a `` `define `` with no text, otherwise the `macro_body`
  object. `end` is a string (since `1.0.11`): the white space and the block comments left before the newline, and the
  newline, or what remains at the end of a file that has no last newline (`""` when nothing does). A block comment
  there stands on one line under `verilog_2005` and `sv_2017` (since `1.0.24`; a comment that is still open at the
  line's end is refused, `SVPP-0058`) and may cross lines under the two 2023 profiles. Under the two 2023 profiles a macro with an
  escaped name and a formal list is read by `pp_define_escaped_formals`, which returns the same fields and `name_end`.
- **`pp_include.path`** is `{kind: "quoted", text}`, `{kind: "angle", text}` or, since `1.0.8`, `{kind: "macro", body}`.
  The line must end after it (§22.4; `SVPP-0007`).
- **`pp_timescale`** returns `{keyword, unit, slash, precision, comment, end}`. Each of `unit` and `precision` is a time literal
  `{value, unit}` of two tokens: `` `timescale 1ns / 1ps `` reads `unit: {value: [[" "], "1"], unit: [[], "ns"]}`. When
  the whole specification is one macro usage the directive returns `{keyword, macro, comment, end}`.
- **`pp_default_nettype.nettype`** is `{kind: "identifier", body}`, `body` the word as a token: `` `default_nettype none ``
  reads `{kind: "identifier", body: [[" "], "none"]}`. The word is one of Syntax 22-7's eleven (through `1.0.8` any
  identifier passed).
- **`pp_unconnected_drive.drive`** is `{kind: "pull0", token}` or `{kind: "pull1", token}`.
- **`pp_pragma`** returns `{keyword, name, expressions, comment, end}`: `expressions` is `[]` or the list of `pragma_expression`
  (Syntax 22-8). The line must end after the expressions and a comment.
- **`pp_line`** returns `keyword`, three tokens and `end`, and no `comment`: only white space may follow on the line (Syntax 22-9).
- **`pp_celldefine`, `pp_endcelldefine`, `pp_resetall`, `pp_undefineall`, `pp_nounconnected_drive`, `pp_end_keywords`**
  return `{keyword, comment, end}`.

**Release `1.0.9` — parameters.** Any fixed-syntax directive's parameter may be a macro usage, since a defined macro
*"can be used anywhere"* (1364-2005 §19.3.1, 1800-2017 / 1800-2023 §22.5.1): its value is then
`` {kind: "macro_usage", name: [[trivia], "`M"], arguments: "(…)" | []} `` in place of the literal envelope — `` `line `N
"f.sv" 0 ``'s `number`, `` `timescale `U / `P ``'s `unit` and `precision`, `` `undef `X ``'s `name`,
`` `default_nettype `` / `` `unconnected_drive `` / `` `begin_keywords `` values. Under `sv_2017` / `verilog_2005` a
directive's tokens may be separated by newlines (the parameter envelopes' trivia then hold the newline pieces); under
`sv_2023` they may not.
A usage's `arguments` is its `( … )` span as one string, LEXED per §22.5.1 (*"Actual arguments and defaults shall not
contain comma or right parenthesis characters outside matched pairs of left and right parentheses (), square brackets
[], braces {}, double quotes "", or an escaped identifier"*): a string, a block comment and an escaped identifier are
atoms, so `` `include `M(")") `` and `` `M(\a) ) `` close at the last `)`; a string left open refuses the directive
(`SVPP-0015`, release `1.0.9`).

### Verified surface totals

The counts are the derived line at the head of this chapter and the *Annotation count* of
[Contract Identity](#contract-identity). `SVPP-CONTRACT-REFERENCE` holds both to the tracked inventory. The
machine-checkable enumeration of every `(rule, branch_index, annotation_type, normalized_text)` tuple is
`generated/systemverilog_preprocessor_return_annotations.json` and its tracked copy inside
`rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json`. If this document and either artifact
disagree, the artifact wins, and this integration contract wins over the per-family mdBook.

The history of the count, annotations / distinct rules: 64 / 27 at SVPP-Slice-1; 66 / 28 after `1.0.2`'s
`pp_if_keyword`; 67 / 29 at `1.0.5`; 68 / 31 at `1.0.7`; 100 / 46 at `1.0.8`; 126 / 69 from `1.0.12` through `1.0.14`;
134 / 75 at `1.0.15`; 135 / 76 at `1.0.16`. Through `1.0.16` this section still gave the totals of `1.0.8` as current.

### Resolved defect — `SVPP-0001` (fixed in 1.0.2)

The released `1.0.1` parser shipped one accepted shape defect,
`SVPP-0001`, **fixed in parser release `1.0.2` / schema `2`** and
tracked (status `Released`) in
`docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` (`SVPP-0001`) and at
the head of this contract under
[Resolved Defects — `SVPP-0001`](#resolved-defects--svpp-0001-fixed-in-release-102-schema-2).
*Historical (release `1.0.1`, schema `1`):* `pp_if_branch.keyword`
emitted `"<invalid_sequence_access>"` for `` `ifdef`` / `` `ifndef``
conditional input. Root cause:
`pp_if_branch := (kw_ifdef | kw_ifndef) macro_name … -> {keyword: $1,
…}` bound `$1` to an **inline alternation group** — the same
inline-alternation-`$N` emit-time defect class fixed for `rtl_const_expr`
in RTL-CE-Slice-2 (and tracked for `rtl_frontend` / `vhdl` `binop_chain`).
The `` `define`` / non-conditional surface was unaffected. **Fix
(proven RTL-CE-Slice-2 playbook):** the inline alternation is lifted into
the named rule `pp_if_keyword := kw_ifdef -> {kind: "ifdef"} | kw_ifndef
-> {kind: "ifndef"}`; `pp_if_branch`'s annotation is unchanged
(`{keyword: $1, …}`) but `$1` now binds the clean named rule. The
verified post-fix output is clean — for
`` `ifdef X\n`define A 1\n`else\n`define B 2\n`endif\n`` the
`if_branch.keyword` is now `{kind: "ifdef"}` (or `{kind: "ifndef"}` for
an `` `ifndef`` guard), with **no** `<invalid_sequence_access>`
anywhere. Consumers read the conditional polarity directly from
`if_branch.keyword.kind`; the guard macro stays at the outer
`if_branch.macro`. The honest pre-fix history is retained in the
[Schema Versioning](#schema-versioning) schema `1.0.0` row.

## Conditional Compilation and Macro Body Fragments

This section is the consumer-facing walk contract for the two deep
substructures the [`pp_item` dispatch](#the-18-branch-pp_item-dispatch)
hands back: the **conditional-compilation tree** (reached via the
`pp_item` `"conditional"` branch → `pp_conditional`) and the
**macro-body / macro-default fragment streams** (reached via the
`pp_item` `"define"` branch → `pp_define` → `macro_body` and, for
parameterised macros, `macro_formal` → `macro_default_value`). Every
grammar rule below is a derived block, as in the chapter above. The
inventory is the ground truth: where this prose and the inventory
disagree, the inventory wins.

### The conditional-compilation tree

The `pp_item` `"conditional"` branch carries a `body` that is the typed `pp_conditional` object, the root of the
`` `ifdef`` / `` `ifndef`` … `` `elsif`` … `` `else`` … `` `endif`` tree. Per `grammars/systemverilog_preprocessor.ebnf`
(the condition forms date from release `1.0.9`):

<!-- BEGIN DERIVED svpp_contract_reference.py rules: pp_conditional pp_if_keyword pp_if_branch pp_elsif_branch pp_else_branch pp_endif pp_group_item if_condition conditional_tail | prose-read-at: 166a566f4253 -->
<!-- END DERIVED svpp_contract_reference.py -->

**Release `1.0.17`, schema `9`.** The `` `endif `` line is in the tree: `pp_conditional.endif` is `{keyword, tail, end}`.
Each branch has `end`, the end of its keyword's line as `[[layout], "\n"]` (a block comment that closes the line with no
`//` comment after it is in this layout, where it was dropped), and the `elsif` and `else` branches have `keyword`, their
word as a token. `if_branch.keyword` keeps `kind` and gains `token`, the `` `ifdef `` or `` `ifndef `` word as a token.
`` `ifdef A`` then `` `endif`` at the end of a file reads `` endif: {keyword: [[], "`endif"], tail: [], end: []} ``.

`pp_conditional`'s fourth element, `refused_conditional_end?`, is read and is not a field: it is a refusal, so it
matches no text of an accepted file. Its fifth, `pp_endif`, is the field `endif` since `1.0.17`.

| field | holds |
|---|---|
| `if_branch.keyword` / `.macro` | the polarity (`{kind: "ifdef", token}` / `{kind: "ifndef", token}`; `token` is the word as a token, since `1.0.17`) and the CONDITION (below) |
| `elsif_branches[i].macro` | the `` `elsif `` condition — the same three forms (schema `7`: through schema `6` this was `condition: {atoms}`, a run to the line end) |
| `.tail` (if / elsif / else) | a trailing `//` comment on the directive's line (`[[" "], "// FOO"]`), or `[]`. A block comment that ends the line with no `//` comment after it is in the branch's `end` since `1.0.17` (it was in no field), and the `` `endif `` line is `pp_conditional.endif`. Any other text after the directive on its line is the group's FIRST ITEM — 1800-2023 §22.6: the block of text ends at the next `` `elsif `` / `` `else `` / `` `endif ``, and *"White space is not considered when determining termination"*. A conditional on one line (`` `ifdef A wire w; `endif ``) is one `conditional` whose `if_branch.items[0]` is the text. |
| `.end` (if / elsif / else), `.keyword` (elsif / else), `endif` | since `1.0.17`: the keyword line's end, `[[layout], "\n"]` or `[]` at the end of the file; the `` `elsif `` / `` `else `` word as a token; and the `` `endif `` line, `{keyword, tail, end}` |
| `.items` | the group: `pp_item` kinds, plus `{kind: "malformed_directive", body: {text}}` — a line inside the group that does not parse, recorded whole. An ignored group need only be lexically valid (§22.6), and whether a group is ignored is the expansion stage's to decide; the text is still lexed, so an unclosed string or comment refuses the file. At the top level the same line is refused. The conditional keywords are never recorded so. A define that does not parse is recorded to the end of its logical line (since `1.0.26`, schema `15`; below). |

**A define in a group that does not parse (release `1.0.26`, schema `15`, `SV-CORPUS-GRAD.13c.2v.68`).** It is
`group_define_line`, one `malformed_directive` whose `text` runs to the end of the define's logical line, as the define
would extend compiled (1800-2017 §22.5.1: "The first newline character not preceded by a backslash shall end the macro
text"; 1800-2023 adds a newline in a triple-quoted string or a block comment). A backslash immediately before the line end
carries it onto the next line and is no character of an escaped name or usage; a `//` comment ends before such a backslash.
Its text is read by the lexical conventions and the edition's macro-text tokens: under IEEE 1800 a paste ```` `` ```` and a
macro string, `` `" `` to `` `" `` or, under 1800-2023, `` `""" `` to `` `""" `` (the other kind is a token inside it, and so
is `` `\`" ``), which closes on the define's logical line; inside a macro string a comment opener is text and a backslash
takes the character after it. The escaped quote `` `\`" `` is a token wherever it stands in the text (§22.5.1: "The
`` `define `` macro text can also include `` `" ``, `` `\`" ``, and ```` `` ````."), as a define outside a conditional reads it;
release `1.0.26` read it, outside a macro string, as a grave accent and an escaped name (`SVPP-0070`, closed by `1.0.27`). IEEE
1364-2005 has none of those tokens: there `` `\`"abc" `` is a usage of an escaped name. Under 1364-2005 and 1800-2017 a block comment the define's text leaves open ends that
reading, and is then an ordinary comment that the lines below may close. The decision behind it: an item's extent does not
depend on whether its block is compiled (the leaf names the standard's sentences and the witnesses). Through `1.0.25` such
a define was one physical line, so `` `define M `\\ `` read the `` `endif `` below it as the group's end; it is refused
now (the grave accent before the continuation begins nothing, and the block has no end).

**The condition** (`macro`) takes one of three shapes:

| shape | when | example |
|---|---|---|
| `[[trivia], "NAME"]` — the identifier envelope | a `text_macro_identifier`, every profile | `` `ifdef DEBUG `` → `[[" "], "DEBUG"]` |
| `` {kind: "macro_usage", name: [[trivia], "`M"], arguments} `` | a macro usage, every profile (a defined macro *"can be used anywhere"*) | `` `ifdef `M `` |
| `{kind: "expression", expression: <node>}` | `( ifdef_macro_expression )`, `sv_2023` / `sv_2023_tolerant` only | `` `ifdef (A && !B) `` |

The expression `node` is `{kind: "identifier", name}`, `{kind: "not", operand, operator_token}`, `{kind: "binary", operator,
operator_token, left, right}` (`operator` one of `"&&"`, `"||"`, `"->"`, `"<->"`; `!` binds tightest, then `&&`, `||`, and `->` / `<->`
lowest, right-associative), `{kind: "group", open, expression, close}` for a parenthesized sub-expression, or a `macro_usage`.
The `expression` shape itself is `{kind: "expression", open, expression, close}`. `operator_token`, `open` and `close` are since
`1.0.17`: the operator and the parentheses as tokens.

**Consumer walk.** Dispatch a `pp_item` on `kind == "conditional"`; read `body.if_branch.keyword.kind` and its
`macro`, dispatching the condition on its shape (an array is the identifier envelope, an object has a `kind`); recurse
`items`, handling `malformed_directive` as an opaque line; iterate `body.elsif_branches`; then `body.else_branch` (`[]`
when absent). The tree records every group — this parser does not evaluate conditions.

### The `macro_body` fragment kinds

The `pp_item` `"define"` kind carries a `body` that is the typed
`pp_define` (`{name, formals, body, end}`). `pp_define.body` is, for
a macro with text, the typed `macro_body` object; for a `` `define`` with none
it is `[]` (the `macro_body?` optional). Per
`grammars/systemverilog_preprocessor.ebnf`:

<!-- BEGIN DERIVED svpp_contract_reference.py rules: macro_body macro_body_element macro_string_region macro_string_fragment macro_string_fragment_text macro_triple_string_region macro_body_fragment macro_fragment_text | prose-read-at: 469cd2ad771a -->
<!-- END DERIVED svpp_contract_reference.py -->

`macro_body` is a single-branch `return_object` (`{fragments: [$1**]}`): `fragments` is a non-empty flat array of
fragment objects in source order. An element of the macro's text is one fragment (`macro_body_fragment`) or a macro
string (`macro_string_region`, and `macro_triple_string_region` under the 1800-2023 profiles): its opening token, the
fragments between, and its closing token, each an object of the same form, laid into the same list (since `1.0.21`,
schema `11`; ledger `SVPP-0044`). Between the two tokens `//` and `/*` are text, a string literal is one lexeme of
its text fragment, and the layout before a fragment is white space alone. A backslash-newline between the two tokens
is read with the text after it by `macro_string_continuation`, which builds the fragments it always built, a
`"line_continuation"` and, where text follows, a `"text"`, spread into the list (since `1.0.25`, for generation). A
`` `" `` or a `` `""" `` that no token of its kind closes on the macro's text is no fragment: the define is refused,
its text split across a string literal, and so is a quotation mark that no string literal closes (since `1.0.25`,
ledger `SVPP-0063`; through `1.0.24` the token was one `"stringize"` or `"triple_stringize"` fragment read by
`macro_body_fragment`, the quotation mark a character of a text fragment, and what followed was ordinary macro text).
Between two `` `""" `` a string literal is one lexeme of its text fragment too (since `1.0.25`, schema `14`; ledger
`SVPP-0064`). A fragment is `{kind, body}`, and its
`body` is always the two-element list `[layout, text]`: `layout` is the list of white-space runs and block comments
before the fragment (`[]` when there are none), and `text` is the fragment's own text. Every kind has carried its
`body` since `1.0.11` (schema `8`); through `1.0.10` only `"macro_reference"`, `"text"` and `"directive"` did, and the
layout before the other nine was dropped.

Since `1.0.15` the layout is read once, by `macro_body_fragment`, and the thirteen alternatives of
`macro_fragment_text` are the fragments' own texts (two for `"macro_reference"` and two for `"text"`; fifteen from
`1.0.21` through `1.0.24`, when a lone `` `" `` and a lone `` `""" `` were fragments of their own, and fourteen
through `1.0.20`, before `"triple_stringize"`). Through `1.0.14` each of the twelve kinds was a rule that read the
layout for itself. The values are the same. There are thirteen kinds since `1.0.21`.

| `kind` | `text` (the second element of `body`) | Captured source text |
|---|---|---|
| `"line_continuation"` | the backslash and the newline | A backslash immediately before the newline: the macro text continues on the next line (§22.5.1; `1.0.8`, `SVPP-0006`). A backslash followed by white space is not a continuation. |
| `"token_paste"` | ``` `` ``` | The token-paste operator (not under `verilog_2005`) |
| `"stringize"` | `` `" `` | The stringize operator (not under `verilog_2005`). Two of them delimit a macro string: the fragments between them are the string the macro builds (since `1.0.21`). One that no `` `" `` closes on the macro's text is refused (since `1.0.25`). Between two `` `""" `` it is a token of the string |
| `"triple_stringize"` | `` `""" `` | 1800-2023 §22.5.1: "Similar to a `` `" ``, a `` `""" `` overrides the usual meaning of \"\"\"". One token under `sv_2023` and `sv_2023_tolerant` (since `1.0.21`, schema `11`); under the older editions the same bytes are a `"stringize"` and an empty string. One that no `` `""" `` closes is refused (since `1.0.25`) |
| `"escaped_quote"` | `` `\`" `` | The escaped quote (§22.5.1; `1.0.8`, `SVPP-0009`; not under `verilog_2005`) |
| `"directive"` | the directive word, with its backtick | A compiler directive inside macro text, processed where the macro is used (`1.0.9`; through `1.0.8` a `"macro_reference"`) |
| `"macro_reference"` | the name, with its backtick | A nested macro reference, simple or escaped |
| `"text"` | the run | A run of literal body text. Since `1.0.8` a block comment, a `//` comment (up to a continuation backslash) and a plain string literal are each consumed WHOLE inside the run (§22.5.1: *"Macro substitution and argument substitution shall not occur within string literals"*; a comment *"shall not become part of the substituted text"*). A block comment crosses a line only where its newline is backslash-preceded under `sv_2017` / `verilog_2005`, anywhere under `sv_2023`. A quotation mark that no string literal closes on the define's logical line is no character of the run: the define is refused (since `1.0.25`; through `1.0.24` it was a character) |
| `"lparen"` | `(` | A literal `(` outside a string or comment |
| `"rparen"` | `)` | A literal `)` outside a string or comment |
| `"comma"` | `,` | A literal `,` outside a string or comment |
| `"question"` | `?` | A literal `?` outside a string or comment |
| `"colon"` | `:` | A literal `:` outside a string or comment |

The structural punctuation kinds are emitted as discrete fragments rather than
folded into `"text"` so a consumer can reconstruct macro-argument
parentheses and `?:` ternary structure inside the un-expanded body
without re-lexing; since `1.0.8` that punctuation is never taken from inside a
string literal or a comment.

### The `macro_default_atom` kinds

For a macro with a formal list, `pp_define.formals` is the list of `macro_formal`, each `{name, default}` (and `comma`
on a formal after the first, since `1.0.17`):

<!-- BEGIN DERIVED svpp_contract_reference.py rules: macro_formal_list macro_formal macro_formal_next formal_default macro_default_value macro_default_atom macro_default_leaf macro_default_paren_group macro_default_group_atom macro_default_square_group macro_default_curly_group macro_default_in_square macro_default_in_curly macro_default_stray | prose-read-at: a45f93582c3e -->
<!-- END DERIVED svpp_contract_reference.py -->

**Release `1.0.17`, schema `9`.** The formal list's rule is `macro_formal_list`. It is the same flat list of
`{name, default}`; a formal after the first also has `comma`, the comma before it as a token: `` `define F( a , b=1 ) a+b ``
reads `formals: [{name: [[" "], "a"], default: []}, {comma: [[" "], ","], name: [[" "], "b"], default: […]}]`. The list's
parentheses are the `` `define ``'s `formals_open` and `formals_close`.

Read on the shipped parser, on `` `define M(a = (1, 2), b = {x}, c = [3], d = e ? f : g, h) a `` and
`` `define M(a =, b) x ``:

- **`macro_formal.name`** is a token. **`default`** is `[]` for a formal without one (`h`). Otherwise it is the
  two-element list of the `=` token and the value, `[[[" "], "="], {atoms: […]}]`; an explicitly empty default (`a =`)
  is `[[[" "], "="], []]`. A default value is `{atoms}`, its atoms in source order. Defaults exist under `sv_2017` and
  the two 2023 profiles, not under `verilog_2005`.
- **A leaf atom** is `{kind, body}` with `body` a token: `"text"` (a run of default text), `"macro_reference"`,
  `"token_paste"`, `"stringize"`, `"question"`, `"colon"`. `d = e ? f : g` reads five atoms: text, question, text,
  colon, text.
- **A group atom** is `{kind, open, atoms, close}` with `kind` one of `"paren_group"`, `"square_group"`,
  `"curly_group"`; `open` and `close` are the bracket tokens and `atoms` the atoms between them. `a = (1, 2)` reads one
  `paren_group` whose `atoms` are text, comma, text: inside parentheses a comma is the atom `{kind: "comma", body}`.
  Inside a square or curly group a comma and a closer of another kind are `"text"` atoms. A parenthesis there opens a
  nested `paren_group`, and a bracket or brace a nested group of its own (since `1.0.19`, schema `10`; through `1.0.18`
  the two parentheses were `"text"` atoms): `a = x[f(1)]` reads text, then a `square_group` holding text and a
  `paren_group`.
- **A closing bracket or brace with no partner** is a `"text"` atom (`macro_default_stray`). An opening one, a quote
  that no string closes and a comment opener keep the default open, and the define is refused (since `1.0.19`; through
  `1.0.18` each was a `"text"` atom and the list closed at the next `)`; ledger `SVPP-0036`).
- **Where a default ends** (since `1.0.11`): at a comma or right parenthesis outside matched pairs of `()`, `[]`,
  `{}`, a string or an escaped identifier, as §22.5.1 says. Through `1.0.10` a default was a flat list of eight atom
  kinds with no group, which this section described until `1.0.16`.
- **To rebuild a default's text**, concatenate each atom's token in order, descending into a group between its `open`
  and `close`.

### Consumer guidance — walking a `pp_define` body

To walk a `` `define `` end to end:

1. Dispatch the `pp_item` on `kind == "define"` and take `body`: `{name, formals, body, end}`.
2. `name` is a token; its second element is the macro's name.
3. Iterate `formals` (`[]` for a macro without a list). For each `{name, default}`, a non-empty `default` holds the `=`
   token and the value; walk a value's `atoms` as in the section above.
4. `body` is `[]` for a macro with no text. Otherwise iterate `body.fragments`: each is `{kind, body: [layout, text]}`
   with `kind` one of the thirteen of [the fragment table](#the-macro_body-fragment-kinds), `layout` the white space and
   block comments before the fragment, and `text` the fragment's own text.
5. `end` is the string that ends the directive.

The only `type`-tagged object on this path is the `systemverilog_preprocessor_file` root; `pp_item`,
`macro_body_fragment` and the default atoms dispatch on `kind`. The release, the schema and the annotation totals are
those of [Contract Identity](#contract-identity). Where this prose and the inventory disagree, the inventory wins.

## Source Of Truth
- Grammar source:
  - `grammars/systemverilog_preprocessor.ebnf`
- Runtime execution stage (`ENGINE-UNIVERSAL-SERVICES.113`, 2026-09-29: the SystemVerilog family's own component, behind the engine's neutral `rust/src/preprocessing_stage.rs`):
  - `rust/src/families/systemverilog/preprocessor.rs`
- Generated-parser build discovery:
  - `rust/build.rs`
  - `PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_PATH`
- Current operational guide:
  - `PGEN_USER_GUIDE.md`
- Live status surface:
  - `docs/book/src/roadmap-and-live-status.md`

## Stable Integration Surface
- **The directive AST: the general-purpose embedding API.** `systemverilog_preprocessor` is a registered family of the generic grammar-parser API of `pgen::embedding_api` (`rust/docs/EMBEDDING_API_CONTRACT.md`), and that API is this family's stable host surface:
  - by name: `parse_grammar_profile_named("systemverilog_preprocessor", profile, input)` and `parse_grammar_profile_ast_dump_named("systemverilog_preprocessor", profile, input, options)`, with their `_with_limits` and `_result` forms;
  - typed: `GrammarFamily::from_str("systemverilog_preprocessor")`, a profile through `family.profile(spelling)` or `family.default_profile()`, then `parse_grammar_profile` and `parse_grammar_profile_ast_dump`;
  - the clause of a refusal: `read_grammar_refusal_named` (API `2.3.0`).

  The four profiles are resolved within the family since API `2.2.0`. The family's tests make these calls as this family's book shows them (`rust/src/families/systemverilog/svpp_book_calls.rs`).
- **No convenience entry points.** The family has no `parse_systemverilog_preprocessor_*` function of its own. The generic entry points are the surface.
- **The identity of the linked parser, since API `2.4.0`** (`SV-CORPUS-GRAD.13c.2v.39`): `parser_embedding_api_contract().family_contracts["systemverilog_preprocessor"]` holds this document's contract version, parser release and AST-dump schema. A consumer keeps the schema its walker was written for as a constant and compares the two at start-up; the book's examples do (`docs/systemverilog_preprocessor_parser_book/src/walking-the-ast.md`). `generated_backends["systemverilog_preprocessor"]` says whether the build holds the parser.
- **The preprocessed text** (clause 22 applied) rather than the directive AST: the preprocessing SERVICE, contracted in the companion `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_EXPANSION_CONTRACT.md` (`1.0`, 2026-10-20) — reached in-process through the typed API (`pgen::families::systemverilog::preprocessing_service::{preprocess, preprocess_str}`, over a `FileProvider`: the disk or the consumer's memory) or the neutral socket `pgen::preprocessing_stage::stage_for("systemverilog")`, and as a tool through `ast_pipeline INPUT --preprocess systemverilog` or `parseability_probe … --preprocess --emit-preprocessed OUT [--emit-source-map MAP]`; the book chapter is `docs/systemverilog_preprocessor_parser_book/src/preprocessing-service.md`.
- **The gates** this document lists under [Validation / Release Gates](#validation--release-gates).
- **Internal, and held by no contract:** the generated parser's module (`pgen::generated_parsers::systemverilog_preprocessor`) and the stage's own module (`rust/src/families/systemverilog/preprocessor.rs`), apart from the names the preprocessing-service contract lists.

> **Decided 2026-11-11** (`SV-CORPUS-GRAD.13c.2v.37`, under the director's delegation of that day). Through contract
> `1.0.16` this section said the family published no general-purpose embedding API. That described the state before API
> `2.2.0`. Since then the embedding API contract has listed the family, and the API's own tests and this family's book
> tests parse through it. The embedding API contract is the higher-precedence document for the host API
> ([Companion Documentation](#companion-documentation--sv_preprocessor-parser-integration-mdbook)), so its statement
> stands and this section says the same.

## Build / Availability Requirements
- The generated backend is required: build with `--features generated_parsers`, with `generated/systemverilog_preprocessor_parser.rs` present. `make -C rust SHELL=/bin/bash regenerate_generated_parsers` writes it with the other families' parsers (the family is in that target's list), and `make -C rust SHELL=/bin/bash focus_systemverilog_preprocessor` writes this one alone. `generated/` is not tracked.
- `PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_PATH` names another file for the build to compile in its place.
- A build without the generated parser does not register the family: `GrammarFamily::from_str("systemverilog_preprocessor")` then returns a diagnostic, and so does every named entry point.

## Validation / Release Gates
- `python3 docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/census.py --bank --probe rust/target/release/parseability_probe` — the reproducer bank (273 cases, ACCEPT and REJECT, each with its clause and, for 88, the profile it is read under); needs no corpus.
- the same census under each edition: `--profile sv_2023`, and `--profile verilog_2005` over the v2005 lane's own population — each with its own disposition table, `--check-dispositions --profile P`; every reading prints `SVPP-CORPUS-CENSUS-ERROR-TESTS:` and refuses an accepted suite error test without a written reason.
- `python3 docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/census.py --probe rust/target/release/parseability_probe --before <the previous release's probe>` then `--check-dispositions` — the generated parser over the 16,336-file SystemVerilog corpus, transitions and AST identity against the previous release, every rejection adjudicated (run at every release of this family; it reads the SV raw lane's dump).
- `make -C rust SHELL=/bin/bash sv_preprocessor_quality_gate`
- `make -C rust SHELL=/bin/bash sv_preprocessor_curated_differential_gate`
- `make -C rust SHELL=/bin/bash sv_preprocessor_template_differential_gate`

## Runtime Execution Stage — the EXPANSION (`SVPP-EXPANSION`; a sibling deliverable, contracted elsewhere)
- The parser this contract describes reads DIRECTIVES into a tree. EXECUTING them on a file, so that the `systemverilog`
  parser reads text with clause 22 already applied (conditionals decided, macros substituted, includes read), is the
  preprocessing service: the family's own component under `rust/src/families/systemverilog/`.
- Its contract is `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_EXPANSION_CONTRACT.md`: the surfaces, the context, the
  five outputs, the option table, the event kinds, the diagnostic and refusal codes and the semantics a consumer may rely
  on, each with its clause. `SVPP-EXPANSION-CONTRACT-CURRENCY` re-derives those vocabularies from the code at every commit.
- The preprocess→parse pipeline's command and verdicts are in the SystemVerilog integration contract, section *Front End*
  (`docs/contracts/PGEN_SYSTEMVERILOG_PARSER_INTEGRATION_CONTRACT.md`). The command is
  `parseability_probe --parse systemverilog FILE --profile P --preprocess …`.
- The live measurement of the expansion is the SystemVerilog parser book's chapter
  `docs/systemverilog_parser_book/src/preprocess-parse-pipeline.md`, not this family's status page: this family's corpus
  leg stays NOT MEASURED because no corpus of directive files is wired, and the expansion's corpus is the SystemVerilog
  family's.
- Until 2026-11-11 this section listed the stage's behaviour as it landed between 2026-09-09 and 2026-09-15. Two of the
  diagnostic codes it named are no longer the code's: an unknown `` `begin_keywords `` version is the warning
  `W_SVPP_UNKNOWN_KEYWORDS_VERSION` (the section said `E_SVPP_UNKNOWN_KEYWORDS_VERSION`), and an unmatched
  `` `end_keywords `` is a refusal, `E_SVPP_KEYWORDS_REGION` (the section said the warning `W_SVPP_UNMATCHED_END_KEYWORDS`).
  The list is not kept here any more: the service's own contract holds it, under a gate.

## Known Gaps

**None is open.** Release `1.0.29` closed five (highlights above): a control character in an escaped name (`SVPP-0074`, this
parser); and in the service a condition that is no name (`SVPP-0073`), a directive after other text (`SVPP-0075`), a directive
after a block comment (`SVPP-0077`) and `` `undefineall `` (`SVPP-0078`).

Release `1.0.28` closed `SVPP-0072`: a form feed is white space (highlights above). Release `1.0.27` closed the four
entries open since release `1.0.26`, and one found while it was prepared
(highlights above): under 1364-2005 the service read IEEE 1800's macro-text tokens (`SVPP-0067`); a string literal in macro
text continued over a double backslash (`SVPP-0068`); under 1364-2005 a string literal continued over a line (`SVPP-0069`);
in a conditional's group under IEEE 1800 the escaped quote was a grave accent and an escaped name (`SVPP-0070`); and under
1800-2023 the older reader took a define whose block comment never closes as the rest of the file (`SVPP-0071`).

Release `1.0.26` closed one entry found while it was prepared (`SVPP-0066`, the service's older reader: inside a macro string
a backslash takes the character after it, and a backslash that ends a define's line continues the define and is no
character of a name), and settled how a define in a block the compiler ignores is read (the conditional tree's section).
Two questions it found are leaves of their own: a macro string whose line ends in two backslashes, which the two readers
read apart in compiled text too (`SV-CORPUS-GRAD.13c.2v.70`, which holds `SVPP-0068` beside it), and a form feed, which the
standard counts as white space and no reader of the family does (`SV-CORPUS-GRAD.13c.2v.71`, no ledger entry yet).

Before it, none was open. Preprocessing service `1.1.9` closed `SVPP-0065`, found while release `1.0.25` was prepared (`SV-CORPUS-GRAD.13c.2v.67`): the service's older reader (`expander=stage`) holds a block the compiler ignores to the lexical conventions it must still follow (1800 §22.6, 1364-2005 §19.4), as the default reader does; through service `1.1.8` it read no token there and passed a string literal that nothing closes on its line. Evidence: `docs/tasks/artifacts/sv_corpus_grad/what_an_ignored_block_holds/`. How an ignored define is read, and the clause a refusal there names, is `SV-CORPUS-GRAD.13c.2v.68` (no entry: the verdicts are pinned and the standard is silent on the question).

Release `1.0.25` closed `SVPP-0063` and one more found while it was prepared (`SVPP-0064`).

Closed by `1.0.25` (AST-dump schema `14`; preprocessing service `1.1.8`), two entries. The first was found on 2026-11-18 by the texts written for two entries of the preprocessing service; the second while this release was prepared, by reading 1800-2023's sentence on the token `` `""" `` before the release's grammar was frozen (`SV-CORPUS-GRAD.13c.2v.65`). The standard is the judge: where two tools or two readings differ, its sentence decides, and a tool is a witness, named at its latest release (Verilator 5.054, Icarus 13.0).

- **This parser refuses a define whose text opens a string literal and does not close it** (ledger `SVPP-0063`; every profile for a quotation mark, the 1800 profiles for a `` `" `` or a `` `""" ``). 1364-2005 §19.3.1 and 1800 §22.5.1: "The text specified for macro text shall not be split across the following lexical tokens: ... String literals", with the example "The following is illegal syntax because it is split across a string". Through `1.0.24` the grammar read a quotation mark that no string literal closed as a character of the macro's text, and a token that nothing closed as one fragment, and left the clause to the service. The define is refused at its line, and `--read-refusal` names `macro_text_split_across_string`. Two corpus files move to refused under `sv_2017` (one under `sv_2023`); the service refused both at the same define.
- **Between two `` `""" `` a quotation mark starts a string literal** (ledger `SVPP-0064`; this parser and the service; the 1800-2023 profiles). 1800-2023 §22.5.1: "the use of \" or \"\"\" always starts a string literal and shall have a corresponding terminating delimiter". Through `1.0.24` and service `1.1.7` it was a character, and `` `define T `"""5" disk`""" `` expanded `` `T `` to `"""5" disk"""`. The define is refused now. A literal that closes there is one `text` fragment of the tree (schema `14`). No corpus file holds the token.

Closed by preprocessing service `1.1.7` on 2026-11-18, with no release of this parser, two entries. This parser's tree was not affected by either.

- **A formal named in a string literal that stands inside a macro string is not replaced** (ledger `SVPP-0060`; every 1800 profile, both readers). §22.5.1: "the use of \" always starts a string literal", and "Macro substitution and argument substitution shall not occur within string literals". For `` `define F(p) `"a "p" b`" `` the service wrote `"a "1" b"` for `` `F(1) ``; it writes `"a "p" b"`, and reads the inner literal by its option for a plain string literal. Verilator keeps the formal; Icarus replaces it.
  - *Corrected.* Through `PGEN-SV-CORPUS-GRAD-0522` this entry also said that a macro in such a literal (`` `define S `"a "`G" b`" ``) must stay unexpanded "by the sentence". The standard does not decide that text: read on the macro's text the usage is inside a string literal, and "Such usages shall be substituted after the outer macro is substituted" reads it in the replaced text, where it stands outside one. Each tool takes one reading. The service reads replaced text again, as it did, and that is recorded as a decision (the expansion contract's entry).
- **A define whose text leaves a macro string open is refused where it is read** (ledger `SVPP-0061`; every 1800 profile, both readers). The sentence is the one quoted for `SVPP-0063` above. For `` `define F(p) `"p `` the service accepted the define and expanded `` `F(q) `` to `"q"`, with a quotation mark of its own; any other define that left a `` `" `` open was accepted and refused at its usage, or not at all where it was never used. The define is refused, with the sentence. This parser's tree still holds such a define: that is `SVPP-0063`.

**One question was raised and rejected the same day** (ledger `SVPP-0062`, `Rejected`). The service refuses any other `` `" `` that nothing closes on its logical line, and Icarus accepts such text: `` `define Q `" `` makes `` `Q hello `Q `` the string `" hello "` there. The clause's sentence on the token asks for no second one, so the refusal was logged as a report. The sentence on macro text split across a string literal settles it: a macro text that holds only the opening of a string literal is split across it, whether `"` or `` `" `` opens it. The refusal is the standard's. Verilator refuses the same texts; Icarus also accepts the standard's own example of that illegal syntax.

Closed by `1.0.24` (AST-dump schema `13`, kept; preprocessing service `1.1.6`), three entries. One was open since `1.0.21`; one was found on 2026-11-18 by a control text written for it; one by the generation screen of this release's first candidate.

- **A define whose line ends inside a block comment** (ledger `SVPP-0058`; this parser, and the service's default reader; `verilog_2005`, `sv_2017`). It is refused, also where the comment closes on a later line with nothing after it: the older editions end a macro's text at the first line end that no backslash precedes, and forbid a text split across a comment. Through `1.0.23` this parser read such a comment as the define's end, and the service's default reader expanded the macro with the comment in its text. Four texts, three readings each, before and after: `docs/tasks/artifacts/sv_corpus_grad/define_left_inside_a_block_comment/`.
- **A macro string closes on its logical line** (ledger `SVPP-0052`; the service). The service reads the macro strings of a define once, from the text as its joiner left it and with what that joiner knows: which line ends no backslash preceded, and where a continuation inside a string literal left nothing. Each `` `" `` then carries what it is: it opens a macro string, closes one, or stands alone. Through service `1.1.5` the closing token was looked for in the joined text, again once a block comment was dropped, and again in every expansion. `` `define M `"/* `` with `` `"*/ `` on the next line expanded as one macro string; `` `define M `"/*"""*///`" `` as the macro string `` `" //`" ``; `` `"" ``, a backslash-newline and a quotation mark were read as the token `` `""" ``. Eight texts, before and after: `docs/tasks/artifacts/sv_corpus_grad/macro_string_on_its_logical_line/`. This parser's tree was right and is unchanged.
- **Generation writes white space after an escaped name** (ledger `SVPP-0059`; this grammar's generation side). An escaped name in a macro's text is the rule `macro_text_escaped_name`, with a follow restriction that generation reads. Through `1.0.23` the lexeme had no name and no restriction, and a generated sample could write a string literal directly after it, which the parser reads as characters of the name: 2 of 48,002 samples under `verilog_2005`, once an edit had moved the stream onto them. No parsed text is read otherwise.

Closed by `1.0.23` (AST-dump schema `13`, preprocessing service `1.1.5`), four entries. One was open since `1.0.22` and one since `1.0.21`; two were found on 2026-11-17 by writing the first one's texts, and are released defects of the service alone. The texts and the readings before and after are in `docs/tasks/artifacts/sv_corpus_grad/escaped_names_before_a_continuation/`.

- **An escaped name before a continuation** (ledger `SVPP-0055`; this parser). A backslash that stands immediately before a line end continues the line and is no character of an escaped name: of a usage in a macro's text, inside a macro string too, and of the macro's own name. Through `1.0.22` the lexemes of those names ran to white space and took it; the define ended at its line, and the service's default reader refused a legal text. Nineteen texts per edition of the differential's population, where the entry had counted three.
- **The source map's column after a cut line** (ledger `SVPP-0051`; the service). The rest of a line that the service cuts in two is mapped to the columns it stands at. Through service `1.1.4` its source-map entry counted them from 1. This parser's tree was not affected, and no expanded text.
- **A usage with an escaped name inside a macro string** (ledger `SVPP-0056`; the service). It is expanded, as a usage with a simple name is and as the same usage is outside a macro string. Through service `1.1.4` both readers kept it as written, inside the string literal they built, and nothing reported it. This parser's tree held the usage as a `macro_reference` fragment before.
- **A backslash that ends a line inside a formal list** (ledger `SVPP-0057`; the service's default reader). It is a character of the list, as this parser's tree and the service's older reader read it. Through service `1.1.4` the default reader's joiner dropped it, so a default value that ended in an escaped name lost the name's last character.

Closed by `1.0.22` (AST-dump schema `12`, preprocessing service `1.1.4`), four entries. Two were open since `1.0.21`; two were found on 2026-11-17 by reading the service's scanners, and are released defects of the service alone. The texts and the readings before and after are in `docs/tasks/artifacts/sv_corpus_grad/escaped_names/`.

- **A string literal continued over a line in macro text** (ledger `SVPP-0049`). It is one lexeme of its `text` fragment in this parser's tree, as the service always read it. A backtick, a parenthesis or a comma on its later lines is a character of the string.
- **A backslash in macro text, outside a string literal** (ledger `SVPP-0050`). Immediately before a line end it continues the line, wherever it stands: after another backslash, at the end of an escaped name, after a `//` comment's text. Before anything else it begins an escaped name, to white space or to a backtick that begins a token; a quotation mark, `//` and `/*` inside the name open nothing, and a formal named in it is replaced. This parser's tree and both readers of the service read it so.
- **An escaped identifier in an actual and in a source line** (ledger `SVPP-0053`, `SVPP-0054`; the service). It runs to white space, and nothing inside it opens a string literal, a comment or a usage. Through service `1.1.3` `` `M(\p//q ) `` expanded with the identifier `\p`, and ``wire \a"b ; wire c = `M ;`` was refused as an internal expansion gap. This parser's tree read both right before.

**The decision behind `SVPP-0050`.** 1800-2023 §22.5.1: "If more than one line is necessary to specify the text, the newline character shall be immediately preceded by a backslash ( \ ). A newline character that is not contained in a triple-quoted string literal or in a block comment and is not preceded by a backslash shall end the macro text." The sentence speaks of two characters and names no exception: `a \\` at a line's end is a backslash and a continuation. §5.6.1: "Escaped identifiers shall start with the backslash character (\) and end with white space", and they hold "any of the printable ASCII characters": a quotation mark and a comment opener inside the name are characters of it. §22.5.1 exempts string literals alone from substitution ("Macro substitution and argument substitution shall not occur within string literals") and says of the paste that it "delimits lexical tokens without introducing white space, allowing identifiers to be constructed from arguments": so a formal named inside an escaped name is replaced, and the name ends at a backtick that begins a token. The corpus relies on both: six of its defines build an escaped name from a formal and a paste. The two reference tools part on these texts as the two readers did. Verilator 5.050 reads a backslash with the one character after it, so the define ends after `\\`; Icarus 13.0 reads the backslash as a character, so a `//` after it is a comment. Neither is the standard's sentence.

Closed by `1.0.21` (AST-dump schema `11`, preprocessing service `1.1.3`), eight entries. Five were open when the release was started; three were found by the differential on the way. The texts and the readings before and after are in `docs/tasks/artifacts/sv_corpus_grad/` (`triple_quoted_string_outside_lists/`, `macro_string_across_lines/`, `macro_text_tokens/`, `usage_opens_block_comment/`).

- **A triple-quoted string outside an argument list** (ledger `SVPP-0040`, `SVPP-0041`; `SV-CORPUS-GRAD.13c.2v.50`). Under the 1800-2023 profiles this parser's macro text reads a triple-quoted string as one lexeme, across lines, and `` `""" `` as one token; the service reads the literal as one piece wherever it stands. The standard's example of §22.5.1 (`` `define TEST """ `` and three more lines) is accepted and expands as the standard prints it.
- **A macro string** (ledger `SVPP-0043`, `SVPP-0044`, `SVPP-0046`; `SV-CORPUS-GRAD.13c.2v.52`). From its `` `" `` to the `` `" `` that closes it, across the lines of the macro's text, it is the string it builds: a `//` or a `/*` inside it is text, in this parser's tree and in the service, and a comment after it is cut. A `` `" `` that nothing closes is one token, and a comment after it is a comment. A paste is one token, so a quotation mark after it opens a string literal.
- **Two replacements of a formal** (ledger `SVPP-0047`, `SVPP-0048`; same leaf). A formal named in a block comment that the macro's text keeps is not replaced. A formal after a string literal whose last character is a backtick is.
- **The text after a usage that runs over several lines** (ledger `SVPP-0045`; `SV-CORPUS-GRAD.13c.2v.53`). Both readers ask the joined line what it leaves open.

**The decision behind `SVPP-0044`: what stands between two `` `" `` is the body of a string literal.** 1800-2017 §22.5.1: "A `` `" `` overrides the usual lexical meaning of `"` and indicates that the expansion shall include the quotation mark, substitution of actual arguments, and expansions of embedded macros. This allows string literals to be constructed from macro arguments." The token changes a quotation mark's meaning in those three respects and in no other. So the text between the two tokens is the body of a string literal, where `//` opens no comment (§5.9). 1800-2023 speaks of "the middle of a `` `""" `` expansion" and says how a line end there differs from one in a triple-quoted string; it names no other difference. Code in use relies on this reading: the corpus holds svunit's `` `"\"%s\" == \"%s\"`" ``, a backslash and a quotation mark between two `` `" `` for a quotation mark of the built string. Verilator 5.050 reads `` `"http://x/y`" `` as the string; Icarus 13.0 reads a comment. The service read the string since 2026-09-09; this parser's tree read the comment through `1.0.20` and reads the string now. A string literal inside a macro string stays a string literal ("the use of \" or \"\"\" always starts a string literal"), so in `` `"a "b`" `` nothing closes the macro string: the standard's own reading of that text.

Closed by preprocessing service `1.1.2` on 2026-11-16, with no release of this parser, one. It was found that day by running the examples the standard prints under clause 22 (`docs/tasks/artifacts/sv_corpus_grad/clause22_examples/`).

- **The service panicked on a character outside ASCII that stands outside a comment and a string** (ledger `SVPP-0042`, `SV-CORPUS-GRAD.13c.2v.51`). `module m; wire é; endmodule` through the preprocess-then-parse pipeline ended the process with exit code 101, under both readers and every profile, where the answer is a refusal by the parser; so did `` `define M é ``. Two functions of the service stepped through their text a byte at a time and cut it at every byte. They read bytes now, and a test of the family gives the service 190,256 short texts with such a character and requires every call to return. This parser's own tree was not affected. No file of the corpus reached the panic.

Closed by `1.0.20`, two. Both are about a quotation mark, and neither moved a tree of the corpus.

- **A string that crosses a line end inside an argument list, under `expander=stage`** (ledger `SVPP-0038`, `SV-CORPUS-GRAD.13c.2v.48`). It was in the preprocessing service's older reader, not in this parser's tree. The service's scanner of a usage's argument list let a string run across a line end that no backslash precedes, so under `sv_2017` `` `timescale `T("x `` followed by `` y", 1) `` was expanded. 1364-2005 §3.6 and 1800-2017 / 1800-2023 §5.9 keep a string literal on its line unless a backslash precedes the newline. The scanner now reads a quote by the edition: such a string closes no list, and under 1800-2023 three quotation marks open a triple-quoted string. The service's release is `1.1.1`. In this grammar, the list of a directive's parameter and a default value got the matching 1800-2023 reading: a triple-quoted string is one piece, a `)` or a quote inside it ends nothing, and in a default it may hold a newline (§22.5.1). In a directive's parameter it stays on the directive's line (§22.2).
- **Three quotation marks that open nothing, under the 1800-2023 profiles** (ledger `SVPP-0039`, `SV-CORPUS-GRAD.13c.2v.49`). `x = """3";` was accepted under `sv_2023` and `sv_2023_tolerant`: where the triple-quoted string did not close, the parser read the first two quotation marks as an empty string and went on. Under 1800-2023 three quotation marks open a triple-quoted string (§5.9), and Verilator 5.050 answers `EOF in unterminated """ string`. The text is refused now, with that clause. The older editions have no triple-quoted string and read an empty string and the string `"3"`, as before. The note of release `1.0.15` below said the parser already read it this way; it did so only where a later `"""` closed the string.

A consumer of this parser's tree: under the 1800-2023 profiles, a text that holds three quotation marks which no later three close is refused. No file of the corpus holds one (16,336 files read under each profile).

Closed by `1.0.19`, three defects of the tree, measured 2026-11-12 on `1.0.18`. None moved a verdict: the service refused each of these texts under both of its readers, or read them as the tree now does.

- **A list that an older edition does not close** (ledger `SVPP-0035`, `SV-CORPUS-GRAD.13c.2v.45`). Under `verilog_2005` and `sv_2017`, for a macro usage written as a directive's parameter: when a bracket or brace opened on the usage's line was closed on a later line and no `)` followed, the tree held a list that ended at the `)` inside that pair. `` `timescale `T([) `` followed by a line holding `]` read the list `([)`. Each edition now has one form of the list, and that usage has none.
- **An opener that nothing closes** (ledger `SVPP-0036`, `SV-CORPUS-GRAD.13c.2v.46`). The parser read an opening bracket or brace with no closer as a character, and in a default value also a quote that no string closes and a slash that opens a comment. `` `define T(a = [) a `` had one formal whose default was `[`. The preprocessing service keeps such a list open and refuses the text, as Verilator does. The parser reads as the service does, and a test of the family holds the two together on every short string of delimiters.
- **A string continued by a backslash where a list may cross lines** (ledger `SVPP-0037`, `SV-CORPUS-GRAD.13c.2v.47`). Under `verilog_2005` and `sv_2017`, `` `timescale `T("a\ `` followed by `` )", 1) `` read no list, because the list's string stopped at every line end. 1800-2017 §5.9 continues a string after a backslash-newline, and the service's scanner already did.

Closed by `1.0.18`, two defects found on 2026-11-12 by running the release's generation stress deeper than any release had:

- **The parser's** (`SV-CORPUS-GRAD.13c.2v.42`, ledger `SVPP-0034`). Under `verilog_2005` and `sv_2017`, from `1.0.12` through `1.0.17`, a block comment in a macro's text whose text ends with a backslash was not ended by its `*/`: `` `define M /*x\*/ y `` was refused, and `` `define M /*x\*/ y /*z*/ w `` read its text as `w`. Three patterns took a backslash with the character after it. A backslash in a comment is a character now, and a block comment ends at `*/` (1800-2017 §5.4, 1364-2005 §3.3). No file of the corpus held such a comment. `sv_2023` and `sv_2023_tolerant` were not affected.
- **Generation's** (`SV-CORPUS-GRAD.13c.2v.41`, ledger `SVPP-0033`). The stimuli generator could write an escaped identifier in a macro's default value with no white space after it, as in `` `define M(a=[\b]) x ``, and the parser rightly refused that text: 1800 §5.6.1 ends an escaped identifier at white space. It could also write a lone `"` there that paired with a later quote. Neither touched an accepted input or a verdict. A default value's text is now declared piece by piece, so the generator knows where an identifier ends and writes no quote that a string did not open.

Neither was met by a release's stress test, which ran at a depth budget where generation completed no default value's text.

Closed by `1.0.17` (`SV-CORPUS-GRAD.13c.2v.35`, ledger `SVPP-0032`): through `1.0.16` the tree did not hold the text at the positions its annotations did not name. That was every directive's own word and the layout before it, each directive's line end, the `` `endif `` line, the separators recorded only as a kind, and the punctuation of a formal list and of a pragma value list. A census of comments had counted 38 of 114 numbered comments in no string of the tree under `sv_2017`, 46 of 126 under the two 2023 profiles and 36 of 107 under `verilog_2005`; it reads 0 on `1.0.17`. The census could not see dropped punctuation. The round trip does: it rebuilds a file's text from its tree, and on `1.0.16` 93 of the 107 bank cases accepted under `sv_2023` did not rebuild. No verdict was affected, and the preprocessing service was not (it reads an item's bytes from its span).

What the release checks reach, corrected on 2026-11-12 after the release (`SV-CORPUS-GRAD.13c.2v.40`; gaps in the checks, and no parser byte moved).

- At the release three kinds of tree object, all of a 1800-2023 parenthesized condition, were in no tree the round trip rebuilt: the operators `->` and `<->`, and a parenthesis inside the expression. No generated sample, no corpus file and no bank case held one. A bank case now holds the five operators and inner parentheses (`acc_ifdef_all_operators_2023.sv`) and rebuilds exactly, and the release run counts what the rebuilt trees held, per kind of object, and stops on one that nothing held. All 87 are held.
- The generation stress ran at a depth budget where generation picked the parenthesized condition, and the text of a default value, and could finish neither; it wrote a simpler alternative and reported nothing. One seed completed 143 of 220 alternatives, and 25 were picked and never completed. The stress now counts them. Run at a budget of 40, it met the defect `1.0.18` closed (`SVPP-0033`, above). Since `1.0.18` the release run's stress uses a budget of 48 and stops on a refused sample or on an alternative it picked and never completed.

Closed before: the generator hazard that release `1.0.15` shipped with (a block comment crossing a line in a macro body's layout after a `//` comment) closed in `1.0.16` (`SV-CORPUS-GRAD.13c.2v.32`, ledger `SVPP-0030`), together with a second one found by screening `sv_2023_tolerant` for the first time (`SV-CORPUS-GRAD.13c.2v.33`, ledger `SVPP-0031`). Neither touched an accepted input. One question was open at the release and is answered (`SV-CORPUS-GRAD.13c.2v.34`): can the generator, under the two 2023 profiles, write the first hazard's shape with a raw newline where the older profiles need a backslash-newline? It cannot. It draws a pattern's characters from printable ASCII only, so that comment never holds a newline (7,691 written in 48,000 samples under `sv_2023`, none holding one). The parser refuses the hand-written form, rightly, and two bank cases pin that reading.

The clause gap of release `1.0.13`, a string continued past a backslash read by the catch-all, closed in `1.0.14` (`SV-CORPUS-GRAD.13c.2v.27`, ledger `SVPP-0027`). The corpus holds one such file.

The citation gap of release `1.0.12` closed in `1.0.13` (`SV-CORPUS-GRAD.13c.2v.25`, ledger `SVPP-0025`). The two of release `1.0.9`, a usage's actuals continued inside a directive parameter and a block comment crossing a line inside them, closed in `1.0.12` (`SV-CORPUS-GRAD.13c.2v.17`, ledger `SVPP-0023`).

## Scope / Non-Goals
- The EXPANSION stage is contracted in the SV integration contract (section above) for the preprocess→parse PIPELINE's command and verdicts, and — since 2026-10-19, as a SERVICE a downstream project integrates on its own (in-process, in-memory, or as a tool) — in the companion `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_EXPANSION_CONTRACT.md` (`1.0`, `SVPP-EXPANSION.9.2`); this document contracts the directive parser's AST.
- A directive with a defined end may be followed by text on its line, and since `1.0.9` a directive may be PRECEDED by text on its line (IEEE 1800-2023 §22.2: *"A language element is allowed on the same line before a directive"*); the tree records such text as a `non_directive_line` item that ends where the directive begins. `` `include `` and `` `line `` own their line (§22.4, §22.12); `` `pragma `` and a `` `define ``'s text run to the line end.
- This parser does not decide LIVENESS (which conditional groups a compilation compiles) — that needs the compilation's symbols and includes, and is the expansion stage's. It records every group's structure, and a line inside a group that does not parse as a `malformed_directive` item.
- The family has no convenience entry points of its own, as `systemverilog`, `vhdl` and `regex` have; it is reached through the generic entry points ([Stable Integration Surface](#stable-integration-surface)).
- Downstream consumers should not couple themselves to internal generated parser modules: no contract holds them.
- If a downstream integrator still reports a reproducible preprocessor/runtime bug, use `docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md` and log accepted released-parser issues in `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`.

## Companion Documentation — sv_preprocessor Parser Integration mdBook

This contract is the **downstream integration surface**: the host-API
envelope, the `pp_item` dispatch / conditional-compilation / macro-body
shapes a consumer compiles against, and the release/schema axes. It does
not duplicate the per-rule walkthroughs or worked examples — those live
in the companion artifacts below. Each surface is authoritative for a
different thing; consult the matching one and respect the precedence
order stated at the end of this section.

| Surface | Path | Authoritative for |
|---|---|---|
| **This contract** | `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md` | The downstream integration surface: AST-dump envelope, `systemverilog_preprocessor_file` root, the `pp_item` dispatch, the conditional-compilation tree, and the macro-body / macro-default fragment streams. See [AST Envelope and pp_item Dispatch](#ast-envelope-and-pp_item-dispatch) and [Conditional Compilation and Macro Body Fragments](#conditional-compilation-and-macro-body-fragments). |
| **Per-parser mdBook** | `docs/systemverilog_preprocessor_parser_book/` (source `src/*.md`; HTML built locally at `docs/systemverilog_preprocessor_parser_book-html/`, a build output that is not in Git) | The per-rule reference and teaching surface: build recipe, public API, AST-envelope walkthrough, every rule's shape, worked examples, the schema timeline, glossary, changelog index. The grammar rules, the Rust and the signatures it shows are copied from the grammar, from a test module the family's tests run and from the API's source (`SVPP-CONTRACT-REFERENCE`), and its example trees are replayed on the release probe (`PARSER-BOOK-LOCKSTEP`). Its prose is curated. |
| **Shape-contract manifest** | `rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json` | The machine-checkable shape lock embedded in the regression test. Content-identical to the live inventory on the `(rule, branch_index, annotation_type, normalized_text)` tuples (the embedded copy omits only the diagnostic `raw_text` field). Drift fails the AST-shape-contract test. |
| **Declared-annotation inventory** | `generated/systemverilog_preprocessor_return_annotations.json` | The enumeration of every typed-shape annotation the grammar emits, written by the pipeline when the parser is generated. `generated/` is not tracked; the tracked copy is the manifest's `declared_annotation_inventory`, and its counts are this document's Contract Identity block and *Verified surface totals*, both held to it. |
| **Embedding-API contract** | `rust/docs/EMBEDDING_API_CONTRACT.md` | The canonical host-API truth: the `AstDumpPayload` struct (`dump_json` / `truncated` / `full_bytes` / `emitted_bytes`), the entry-point signatures, the truncation diagnostic envelope, and the stable diagnostics. The struct shape this contract documents is transcribed from there. |
| **Preprocessing-service contract (`1.0`)** | `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_EXPANSION_CONTRACT.md` | The EXPANDER over this family's AST as a downstream service (`SVPP-EXPANSION.9`): its surfaces (in-process, in-memory file provider, tool), the context, the five outputs (`text`, `source_map`, `events`, `diagnostics`, `included_files`), the three consumption modes, and its own release / output-schema axes. Chapter: `docs/systemverilog_preprocessor_parser_book/src/preprocessing-service.md`. |
| **Released-parser bug ledger** | `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` | The accepted-bug log for the released systemverilog_preprocessor parser; the `SVPP-0001` defect lives there (status `Released`, fixed in parser release `1.0.2` / schema `2`). Consult before integrating around a suspected parser defect; file new accepted bugs here per `docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md`. |

Precedence when surfaces disagree (highest first): the **embedding-API
contract** (`rust/docs/EMBEDDING_API_CONTRACT.md`) wins for the host-API /
`AstDumpPayload` truth; the **declared-annotation inventory**
(`generated/systemverilog_preprocessor_return_annotations.json`) and its
embedded shape-contract manifest copy
(`rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json`)
win for the exact typed-shape enumeration; **this integration contract**
wins over the **per-parser mdBook** for downstream compliance. Report any
disagreement as a documentation bug rather than silently coding to the
lower-precedence surface.

### Gate Recipe

The commands a downstream integrator or a releaser runs.

**1. The parser.** `generated/systemverilog_preprocessor_parser.rs` is not tracked.
`make -C rust SHELL=/bin/bash regenerate_generated_parsers` writes it with every other family's parser; it is the step the
project's CI runs on a cold clone. `make -C rust SHELL=/bin/bash focus_systemverilog_preprocessor` writes this one alone.
A build with `--features generated_parsers` compiles it in, and `PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_PATH` names
another file in its place. The commands are on the book's page
`docs/systemverilog_preprocessor_parser_book/src/build-recipe.md`.

**2. The book gate.**

```bash
make -C rust SHELL=/opt/homebrew/bin/bash systemverilog_preprocessor_parser_book_gate
```

It runs `rust/scripts/systemverilog_preprocessor_parser_book_gate.sh`: the book's Grammar Reference is the grammar's, the
book builds, the built HTML is present.

**3. The AST-shape-contract lock.**

```bash
cargo test --lib --features generated_parsers systemverilog_preprocessor_ast_shape_contract
```

The filter selects `systemverilog_preprocessor_ast_shape_contract_holds_against_running_generated_parser`
(`rust/src/ast_shape_contract.rs`), which compares the shapes the running parser builds with
`rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json`. A shape that moves without the manifest fails it.

**4. The release gates.** [Validation / Release Gates](#validation--release-gates) lists them, and a release of this
family goes through `scripts/svpp_release_ceremony.sh`, which runs them in order and stops on each one's printed verdict.

## Glossary

Contract-scoped definitions of the terms a downstream integrator needs to
read this document. Where a term has a normative definition, this
contract is authoritative; the per-parser book's
[glossary](https://github.com/rdje/pgen/blob/main/docs/systemverilog_preprocessor_parser_book/src/glossary.md)
paraphrases the same terms for quick lookup. This glossary states no
release, schema or count of its own: the current ones are in
[Contract Identity](#contract-identity). Through `1.0.16` it still gave
those of `1.0.3`.

- **`AstDumpPayload`** — the success return of the
  systemverilog_preprocessor AST-dump host entry points (defined in
  `rust/src/embedding_api.rs`, contract in
  `rust/docs/EMBEDDING_API_CONTRACT.md`). A canonical-JSON payload string
  plus truncation metadata, with **exactly four fields**: `dump_json`,
  `truncated`, `full_bytes`, `emitted_bytes`. It does **not** carry
  `root` / `schema_version` / `grammar` / `profile` members — see
  [The `AstDumpPayload` envelope](#the-astdumppayload-envelope) for the
  precise accuracy note.
- **`dump_json`** — the `AstDumpPayload` field holding the canonical
  (key-sorted) JSON encoding of the parser's node for the entry rule,
  `{content: {Json: <tree>}, rule_name, span}`. Parse the string; the
  `systemverilog_preprocessor_file` root object is its `content.Json`.
  When `truncated` is `true` this string is replaced by the truncation
  diagnostic envelope, not the AST.
- **Truncation diagnostic envelope** — the deterministic JSON object
  that replaces the AST in `dump_json` when `max_ast_bytes` is exceeded.
  It carries `pgen_dump_contract_version` (currently `1`), `kind:
  "pgen_ast_dump_truncation"`, `truncated: true`, `dump_kind:
  "parser_return_ast"`, `max_bytes`, `full_bytes`, and `reason`.
  Consumers must check `truncated` (or detect `kind ==
  "pgen_ast_dump_truncation"`) before treating `dump_json` as a
  systemverilog_preprocessor AST. `pgen_dump_contract_version` is a
  member of **this envelope only**, never of `AstDumpPayload` itself.
- **AST-dump schema version** — the integer version axis tracking the
  AST output shape, pinned by this contract in
  [Contract Identity](#contract-identity), with its history in
  [Schema Versioning](#schema-versioning). It is **not** a field of
  `AstDumpPayload`. Bumped only when the emitted shape changes in a way
  consumers may need to adapt to (a new annotation on a previously
  un-annotated rule, a restructured annotation, a user-visible
  grammar-shape change).
- **Parser release version** — the parser library's release identity,
  in [Contract Identity](#contract-identity). Bumped on every functional
  change (bug fixes, performance work, grammar changes). It moves
  independently of the schema version.
- **`pp_item` dispatch** — the primary top-level dispatcher, a
  `kind`-tagged object with eighteen kinds. Every parse roots at
  `{type: "systemverilog_preprocessor_file", items: [...]}`; each element
  of `items` is one `pp_item` object in source order. The root is the
  only `type`-tagged object; `pp_item`, `macro_body_fragment` and the
  default atoms dispatch on `kind`. See
  [The 18-branch `pp_item` dispatch](#the-18-branch-pp_item-dispatch).
- **The 18 `pp_item` kinds** — `"define"`, `"undef"`, `"include"`,
  `"timescale"`, `"default_nettype"`, `"celldefine"`,
  `"endcelldefine"`, `"resetall"`, `"undefineall"`,
  `"unconnected_drive"`, `"nounconnected_drive"`, `"pragma"`, `"line"`,
  `"begin_keywords"`, `"end_keywords"`, `"conditional"`,
  `"non_directive_line"`, `"blank_line"` (the eight
  clause-22 kinds since `1.0.8`). Every kind carries a `body` holding the
  underlying typed shape (since `1.0.11`; through `1.0.10` `"celldefine"`,
  `"endcelldefine"` and `"blank_line"` had none).
- **The directive shapes** — the fifteen non-conditional directive
  rules below the dispatch, each returning a named-field object. See
  [Per-directive shapes](#per-directive-shapes).
- **Conditional-compilation tree** — the tree the `"conditional"` kind
  hands back: `pp_conditional` (`{if_branch, elsif_branches,
  else_branch}`) over `pp_if_branch` (`{keyword, macro, tail, items}`),
  `pp_elsif_branch` (`{macro, tail, items}`), `pp_else_branch`
  (`{tail, items}`) and `pp_endif` (`{tail}`). Each branch's `items` is a
  nested list of items; the closing `` `endif `` is read and is not a
  field of `pp_conditional`. See
  [The conditional-compilation tree](#the-conditional-compilation-tree).
- **`macro_body_fragment` / default atoms** — the two `kind`-tagged
  streams of a `` `define ``. `macro_body` is `{fragments}`, each
  fragment `{kind, body: [layout, text]}` over thirteen kinds. A formal's
  default value is `{atoms}`, each atom a leaf `{kind, body}` or a group
  `{kind, open, atoms, close}`. See
  [The `macro_body` fragment kinds](#the-macro_body-fragment-kinds) and
  [The `macro_default_atom` kinds](#the-macro_default_atom-kinds).
- **Token** — the envelope `[[layout], "text"]`: the value of a token
  rule that has no annotation, the white space before the token as a
  list of runs and then its text.
- **Recursive envelope** — the default JSON shape produced by
  un-annotated rules: a recursive composition of arrays (sequences,
  quantified iterations such as a branch's nested `pp_item*` `items`),
  strings (terminal/regex leaves — e.g. the `macro_name` / `identifier`
  envelope, the `directive_comment_tail` / `directive_tail` tail), and
  matched-branch passthroughs (for alternations). Un-matched optionals
  are the empty array `[]`, never `null`. It is what a consumer reaches
  when descending below the typed surface (the `name` / `comment` /
  `tail` envelopes; the malformed `pp_if_branch.keyword` nested object
  of `SVPP-0001`).
- **Shape-contract manifest** — the embedded machine-checkable shape
  lock `rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json`.
  Content-identical to the declared-annotation inventory on the
  `(rule, branch_index, annotation_type, normalized_text)` tuples (omits
  only the diagnostic `raw_text` field). Drift fails the
  `systemverilog_preprocessor_ast_shape_contract_holds_against_running_generated_parser`
  regression test (see [Gate Recipe](#gate-recipe)).
- **Declared-annotation inventory** — the machine-checkable
  enumeration of every typed-shape annotation the grammar emits:
  `generated/systemverilog_preprocessor_return_annotations.json`,
  written by the pipeline, and its tracked copy inside the
  shape-contract manifest. Its totals are the derived line at the head
  of [AST Envelope and pp_item Dispatch](#ast-envelope-and-pp_item-dispatch).
  (The file's `version: 1` is the inventory format's version, not the
  AST-dump schema version.)
- **Generic host AST-dump surface** — the
  `parse_grammar_profile_ast_dump*` family
  (`parse_grammar_profile_ast_dump`, the `*_result` and `*_named`
  forms): the grammar-agnostic entry points that return the
  `AstDumpPayload`. Signatures are in
  `rust/docs/EMBEDDING_API_CONTRACT.md`; what this family promises
  through them is in
  [Stable Integration Surface](#stable-integration-surface).
- **`SVPP-0001`** — the one accepted shape defect the `1.0.1` parser
  shipped, **fixed in parser release `1.0.2` / schema `2`**.
  *Historical:* `pp_if_branch.keyword` (the `$1` bound to the
  then-inline alternation `(kw_ifdef | kw_ifndef)`) surfaced, for any
  `` `ifdef``/`` `ifndef`` input, a malformed nested object containing
  three `"<invalid_sequence_access>"` strings instead of the keyword
  token — the inline-alternation-`$N` emit-time defect class also fixed
  for `rtl_const_expr` in RTL-CE-Slice-2 and tracked for
  `rtl_frontend` / `vhdl` `binop_chain`. **Fixed** by lifting
  `(kw_ifdef | kw_ifndef)` into the named rule `pp_if_keyword := kw_ifdef
  -> {kind: "ifdef"} | kw_ifndef -> {kind: "ifndef"}`; `pp_if_branch`'s
  bare `keyword: $1` now binds the clean named rule, so
  `if_branch.keyword` is the typed polarity object `{kind: "ifdef"}` /
  `{kind: "ifndef"}` with **no** `<invalid_sequence_access>` anywhere.
  Status `Released`; tracked in
  `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` and documented at
  [Resolved Defects — `SVPP-0001`](#resolved-defects--svpp-0001-fixed-in-release-102-schema-2)
  and in the
  [Resolved defect — `SVPP-0001`](#resolved-defect--svpp-0001-fixed-in-102)
  and
  [`SVPP-0001` in the conditional-tree context](#resolved-defect--svpp-0001-fixed-in-102)
  notes. Consumer guidance: read the conditional polarity from
  `if_branch.keyword.kind` and the guard macro from the outer
  `if_branch.macro`. The AST-dump schema version was bumped `1 → 2` by
  this fix; consumers written against `1.0.1` must repin to schema `2`.
