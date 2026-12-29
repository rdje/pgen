# PGEN Annotation Normative Specification (Living)

## Purpose
This document defines the normative contract for PGEN return and semantic annotations across bootstrap and generated pipelines.

The goal is to keep annotation behavior stable for embedding users and to make bootstrap behavior explicit (including known quirks used to break chicken-and-egg cycles).

## Normative Status
Decided 2026-12-22 (`ANNOTATION-CONTRACT.1`, `docs/tasks/ANNOTATION-CONTRACT.md`):

- This document is the normative contract for return and semantic annotations.
- These documents explain it and defer to it:
  - `docs/RETURN_ANNOTATIONS_REFERENCE.md`;
  - sections 7 and 8 of `PGEN_USER_GUIDE.md`;
  - the return_annotation and semantic_annotation parser books;
  - the EBNF book's chapters on return annotations, the return policy and semantic annotations;
  - the main book's `annotation-system.md`.
- Where one of those documents says something else, this document decides, and the difference is a defect of that
  document.
- An answer written here states what both backends do, the interpreter and the generated parser, measured on a
  minimal grammar. Where that behaviour is itself a defect, the defect is repaired first, in the task tree that owns
  the behaviour, and the answer follows.
- Open points. On 2026-12-22 GRAMORPH found 24 points where these documents disagree with each other or say nothing:
  12 block an automatic emitter, and 12 are minor. Leaves `ANNOTATION-CONTRACT.2` to `.14` answer them here. Until a
  point is answered here, no document's text on it is normative. The 12 blocking points are answered in *The Shape of
  a Rule's Result* (2026-12-22, `PGEN-ANNOTATION-CONTRACT-0019`), and the minor points in *The Notation's Edges*.

## Annotation Role Split
PGEN uses two distinct annotation languages and they are not interchangeable:

- Return annotations:
  - Source of truth: `grammars/return_annotation.ebnf`
  - Generated parser: `generated/return_annotation_parser.rs`
  - Normative role: shape, tailor, and control the AST returned by a generated parser.
- Semantic annotations:
  - Source of truth: `grammars/semantic_annotation.ebnf`
  - Generated parser: `generated/semantic_annotation_parser.rs`
  - Normative role: steer parser-generation behavior and related generation-time/runtime control surfaces.

Therefore:
- every generated parser is expected to return an AST,
- return annotations define what that returned AST should look like,
- semantic annotations define how parser generation should be directed,
- and they must not be conflated in roadmap, implementation, or grammar policy.

## Return Annotation Completeness Contract
`grammars/return_annotation.ebnf` is the complete source of truth for return-annotation syntax.

Non-negotiable requirement:
- every return-annotation construct captured in `grammars/return_annotation.ebnf` shall be supported by the Rust AST pipeline,
- this is a no-compromise contract,
- there are no exceptions and no "subset is good enough" escape hatch.

That contract covers:
- parsing through `generated/return_annotation_parser.rs`,
- typed AST conversion in `rust/src/ast_pipeline/unified_return_ast.rs`,
- validation/runtime handling in the Rust AST pipeline,
- and ongoing regression coverage so previously supported constructs cannot silently drop out.

Executable proof surface:
- focused aggregate support gate: `make -C rust SHELL=/bin/bash return_annotation_support_gate`
- auto-derived exhaustiveness gate inside that aggregate:
  - `make -C rust SHELL=/bin/bash return_annotation_exhaustiveness_gate`
  - requires grammar-driven stage-target closure from the return stimuli generator,
  - requires full reachable rule/branch closure,
  - requires parseability acceptance with zero parser rejections/generation errors/empty generations,
  - requires in-memory vs generated stimuli-module parity for `return_annotation`,
  - requires generated parse-tree to typed-AST audit over the closed-loop sample corpus.
- supplementary curated regression suite: `rust/test_data/return_annotation/full_construct_grammar_contract.json`
- focused generated-pipeline check: `generated_return_tree_to_typed_ast_matches_bootstrap_for_expected_pass_return_corpus`
- focused registry/grammar audit: `cargo test --manifest-path rust/Cargo.toml --features generated_parsers --lib parser_registry --quiet`
- required closed-loop stimuli gate: `make -C rust SHELL=/bin/bash annotation_stimuli_quality_gate`

Formal closure rule for this area:
- in this project, `Done` means "formally exhaustive with no possible coverage gap in the proof surface",
- therefore a curated/manual construct list is useful evidence but is not sufficient by itself for `Done`,
- closure requires the construct/proof surface to be auto-derived from `grammars/return_annotation.ebnf`,
- closure also requires objective parser-plus-stimuli proof rather than parser-only acceptance:
  - parser acceptance/rejection coverage,
  - typed-AST mapping coverage,
  - runtime-intent conformance coverage,
  - parser/stimuli roundtrip coverage,
  - stimuli-generation coverage/gap convergence,
  - deterministic replay coverage.

Current tracked state note (2026-03-14):
- return-annotation support in the Rust AST pipeline is now tracked as `Done`,
- the prior blocker was removed by making the closure proof grammar-driven instead of curated:
  - `return_annotation_exhaustiveness_gate` now derives its closure from the return stimuli generator's reachable-rule/reachable-branch gap reports for `grammars/return_annotation.ebnf`,
  - and `return_annotation_support_gate` now requires that exhaustiveness proof plus contract, roundtrip, parity, and typed-AST audit evidence.
- `rust/test_data/return_annotation/full_construct_grammar_contract.json` remains valuable regression coverage, but it is supplementary evidence rather than the formal closure dependency.

Binding policy note (2026-02-20):
- Built-in annotation parser support is no longer treated as an open-ended "limited subset" target.
- Built-in return/semantic parsers are required to cover all annotation construct forms exercised by their corresponding full-grammar corpora:
  - `grammars/return_annotation.ebnf`
  - `grammars/semantic_annotation.ebnf`
- `grammars/builtin_return_annotation.ebnf` and `grammars/builtin_semantic_annotation.ebnf` must remain exact executable compatibility specs for built-in parser behavior; drift is a contract failure.
- Verification quality is normative:
  - construct-level parse acceptance/rejection coverage,
  - typed-AST mapping coverage,
  - runtime-intent conformance coverage,
  - parser/stimuli roundtrip coverage,
  - deterministic replay coverage,
  - comparable bootstrap/generated parity coverage,
  - EBNF-based stimuli quality coverage (construct-complete generation, gap-target convergence, deterministic replay, and failure shrinking).
  - When a grammar also has an emitted stimuli module artifact (`generated/<grammar>_stimuli.rs`), parity between the in-memory stimuli path and the generated module path is part of the proof surface.

## The Notation's Edges (Normative)

Measured 2026-12-22 (`ANNOTATION-CONTRACT.14`) on the interpreter. Where a sentence names code generation, it was run or
read there too; the loader is one for both backends.
- **Where a directive goes.**
  - A rule-level directive is written on its own line directly above the rule it steers. A directive line steers the
    rule below it: written under a rule, it steers the next rule, and at the end of a file it is refused.
  - `@transform` and `@range` written after a rule's element load with no diagnostic and are not applied
    (`ANNOTATION-PLACEMENT`).
  - A closing ` ;` is refused, and `regex("…")` is a reference to an undefined rule; a regex terminal is `/…/`.
- **Spreads.** `*` and `**` are the only spread suffixes. `$N+`, `$N?` and `[...$1]` are refused at load, by the
  interpreter and by code generation.
- **References.** A reference names a position or a field of the rule's own template. There are no labeled elements;
  `min:number` in a rule body is refused at load.
- **Numbers and null.** A number literal is read once, for both backends: `grammars/return_annotation.ebnf` keeps its
  text (`{type: "number", text: "42"}`), and the template loader reads that text exactly (`UnifiedReturnAST::NumberLiteral`,
  `ANNOTATION-CONTRACT.15`). An integer is an `i64`, exact (`9007199254740993` stays `9007199254740993`). A float is a
  finite `f64`, written as an integer when it is whole and within `i64` (`1.0e3` gives `1000`, `-0.0` gives `0`). A float
  needs a fractional part: `1e3` is refused at load. The index of `$N` is an `i64`, and an extraction index `::N` a
  `usize`. `null` is JSON `null` (`PgenValue::Null`). The interpreter and the generated parser give the same value for
  every literal measured.
  - A literal or an index that does not fit refuses the grammar at load, on both backends, and the message names it:
    `{n: 9223372036854775808}` gives "the integer literal '9223372036854775808' is outside the 64-bit range,
    -9223372036854775808 to 9223372036854775807"; `{n: 1.0e400}` gives "the number literal '1.0e400' is outside the
    range of a 64-bit float"; `$99999999999999999999` gives "the reference '$99999999999999999999' is outside the 64-bit
    range, at most 9223372036854775807"; `$2::99999999999999999999*` gives "the extraction index
    '::99999999999999999999' is outside the range of a usize, at most 18446744073709551615". Until 2026-12-22 these
    became `0`, the string `"inf"`, `$0` and `::1` without a word.
  - A reference names a part of its own alternative. An alternative that is a sequence has one part for each of its
    top-level elements; any other alternative is one part, which `$1` names. A template that reads past its
    alternative refuses the grammar at load, on both backends: `imp := "import" q ("as" id)? -> {path: $2, alias: $4}`
    gives "the return template `{path: $2, alias: $4}` of rule 'imp', alternative 1, reads $4, and that alternative
    has 3 parts, `$1` to `$3`", and `r := "a" -> $2` gives "… reads $2, and that alternative has one part, which `$1`
    names". A `$N` under `.prop`, `[i]` or an extraction counts the same way. Until 2026-12-22 such a reference
    gave the marker `"<invalid_sequence_access>"` in the tree, with a warning shown only under `--trace`
    (`ANNOTATION-CONTRACT.15`, slice 2).
  - An extraction index names a part of the repeated group it reads: `l := id ("," id)* -> [$1, $2::3*]` refuses the
    grammar at load with "… reads `$2::3*`, part 3 of the repeated group at $2, and that group has 2 part(s)".
    `::first` and `::last` name no fixed part and are not checked.
- **Tie directives and operator levels:** see *Semantic Leverage Contract*, after `@branch_policy`.

## The Shape of a Rule's Result (Normative)

Measured 2026-12-22 on both backends, the interpreter and the compiled generated parser (`ANNOTATION-CONTRACT.2` to
`.13`). The driver is `docs/tasks/artifacts/annotation_contract/both_backends.py`, and its cases are in
`point_cases.py`. On every case below, the two backends return the same verdict and a byte-identical typed tree. Each
item answers one of GRAMORPH's blocking points. Where the measured behaviour is a defect, the item names its owning
leaf; a defect is not part of the contract. The values are written as JSON, a terminal as its text.

1. **The default return** (point 1).
   - A body of one element with no `->` returns that element: `r := "a"` gives `"a"`.
   - A body of several elements with no `->` returns all of its children, in order. `r := "a" "b"` gives
     `["a", "b"]`, and `r := num "+" num` on `1+2` gives `["1", "+", "2"]`. It is neither `$1` nor the last capture.
   - Each alternative follows the same rule: `r := "a" "b" | "c"` gives `["a", "b"]` for `ab` and `"c"` for `c`.
   - A bare `->`, with no template after it, is refused when the grammar loads: "no return template follows `->`". It
     is not the same as no annotation.
   - Defect: in a left-recursive rule, an alternative with no `->` returns its left operand only.
     `e := e "+" num | num` gives `"1"` for `1+2` and for `1+2+3` (`ENGINE-UNIVERSAL-SERVICES.199`).
2. **The reach of a trailing `->`** (point 2). A `->` belongs to the alternative it ends, never to the whole choice.
   - `r := "a" | "b" | "c" -> "x"` gives `"a"`, `"b"` and `"x"`.
   - `keyword := 'class' | 'function' -> "keyword"`, REF's example until `-0020`, gives `"class"` for `class` and
     `"keyword"` for `function`.
   - To give one value for every alternative, group the choice: `r := ("a" | "b" | "c") -> "x"` gives `"x"` for each
     text, and `('class' | 'function') -> "keyword"` gives `"keyword"` for both words. Writing the template on each
     alternative does the same.
3. **A sequence ending in a group** (point 3). The annotation of `x := "a" ("b" | "c") -> {f: $1, g: $2}` belongs to
   the whole sequence. `$2` is the group's value, so `ac` gives `{"f": "a", "g": "c"}`, and `x := "a" ("b" | "c") ->
   $1` gives `"a"` on both texts.
   - A group that is a whole alternative, and not the whole body, broadcasts as a whole-body group does:
     `r := "z" | ("a" | "b") -> "x"` gives `"z"`, `"x"` and `"x"` for `z`, `a` and `b` (measured on both backends,
     `p3c`).
   - The group's alternatives take none of the rule's templates: each gives its default, `$1` for one element, else
     its sequence. `ab` gives `{"f": "a", "g": "b"}` (`p3a`). Until `ENGINE-UNIVERSAL-SERVICES.189` (2026-12-23) the
     template was also applied inside the group's first alternative, giving `{"f": "a", "g": {"f": "b", "g":
     "<invalid_sequence_access>"}}`.
   - So is a group in the middle of a sequence, in a later alternative, or under a quantifier (cases `p189b` to
     `p189d` of `point_cases.py`):
     - `r := "a" ("x" | "y") "b" -> {k: $2, t: $3}` gives `{"k": "x", "t": "b"}` on `axb`;
     - `r := "z" -> "zz" | "a" ("x" | "y") -> {k: $2}` gives `"zz"`, `{"k": "x"}` and `{"k": "y"}` on `z`, `ax`, `ay`;
     - `l := "[" ("a" | "b")+ "]" -> {items: $2}` gives `{"items": ["a", "b"]}` on `[ab]`.
   - An operator chain with an inline operator group, `e := num (("+" | "-") num)* -> {first: $1, rest: $2}`, gives
     `{"first": "1", "rest": [["+", "2"], ["-", "3"]]}` on `1+2-3` (`p189a`).
   - Each value of this item, `p3a` and `p189a` to `p189e`, was measured on both backends on 2026-12-23, after the
     repair: the interpreter and the generated parser give the same value on every input
     (`docs/tasks/artifacts/annotation_contract/both_backends.py`: `inputs=288 unexpected_differences=0`).
4. **`*` on a repetition** (point 4). A spread `$N*` over a quantified group gives one value per iteration, and an
   iteration of several elements keeps all of them, separators included.
   - On `l := num ("," num)*` and `1,2,3`, `-> [$1, $2*]` gives pairs: `["1", [",", "2"], [",", "3"]]`.
   - For the items, extract them: `-> [$1, $2::2*]` gives `["1", "2", "3"]`.
   - Without the spread, `-> [$1, $2]` gives the group as one element: `["1", [[",", "2"], [",", "3"]]]`.
   - A rule that calls itself for the rest of a list nests instead: `l := num "," l -> [$1, $3*] | num` gives
     `["1", ["2", "3"]]` for `1,2,3`, a head and the tail's value.
   - An optional `X?` that did not match gives `[]`, the value of a repetition with no iteration: `e := "x" "::" t s? ->
     {target: $3, spread: $4}` (with `s := "*" -> "true"`) gives `{"spread": [], "target": "last"}` for `x::last`
     and `"spread": "true"` for `x::last*` (both backends, case `p15s` of `point_cases.py`, 2026-12-22).
5. **Extraction indices** (point 5). `$N::K*` takes the K-th element of each iteration of the group at `$N`, and K
   counts from 1.
   - On `l := num ("," num)*` and `1,2,3`: `$2::1*` gives the separators, `[$1, $2::1*]` giving `["1", ",", ","]`;
     `$2::2*` gives the items, `["1", "2", "3"]`.
   - Without `*`, `$2::2` keeps the extracted items as one list: `["1", ["2", "3"]]`.
   - The group `(',' /\s*/ num)` of REF's *Extraction Examples* has three elements. On `1, 2, 3`, `::3*` gives the
     items, `["1", "2", "3"]`. `::4*`, as REF wrote it until `-0021`, gives nothing: `["1"]`.
   - Defect: an index past an iteration's elements gives nothing, with no diagnostic (`::3*` on a two-element group
     gives `["1"]`). It is `ANNOTATION-CONTRACT.15`'s class, an index changed without a word, and that leaf owns it.
6. **A child without `->` inside a JSON value** (point 6). A child is written as its own value, by the rules above:
   - a terminal is its text: `r := "a" "b" -> {x: $2}` gives `{"x": "b"}`;
   - a sequence is the list of its children: with `pair := "b" "c"`, `r := "a" pair -> {x: $2}` gives
     `{"x": ["b", "c"]}`;
   - a choice is the chosen alternative's value: with `pick := "b" | "c"`, `r := "a" pick -> {x: $2}` on `ab` gives
     `{"x": "b"}`.
7. **The default choice** (point 7). With no `@branch_policy`, a choice takes its longest alternative, everywhere: in a
   rule's own alternatives, in an inline group, and in a group under a quantifier.
   - `r := "a" | "a" "b"` gives `["a", "b"]` for `ab`.
   - `r := ("a" | "a" "b") "c"` gives `[["a", "b"], "c"]` for `abc`.
   - `r := ("a" | "a" "b")+` gives `["a", ["a", "b"]]` for `aab` and `[["a", "b"], "a"]` for `aba`.
   - `grammars/return_annotation.ebnf` declares no `@branch_policy`, so it also takes the longest alternative. A
     document that calls it ordered is wrong.
8. **Layout, `$text` and spans** (point 8).
   - `$text` and a rule's span include the layout the rule skipped, before its first token and between tokens:
     `r := "a" "b" -> $text` gives `" a b"` for ` a b`, span 0..4.
   - No layout is skipped before a regex terminal that cannot match empty and whose every match is white space:
     that terminal reads the layout itself (`GRAMMAR-WELLFORMED.H.16.4a`, `regex_pattern_owns_its_layout`; read in
     the code). So the `/\s+/` of REF's `spaced` example (*Basic Positional References*) matches: `r := "a" /\s+/ "b"` gives `["a", " ", "b"]` for `a b` and refuses
     `ab`.
   - `/\s*/` can match empty, so layout is skipped before it and it matches empty: `r := "a" /\s*/ "b"` gives
     `["a", "", "b"]` for `ab`, for `a b` and for `a  b`.
   - Before any other token, layout is skipped first, and a lookahead skips it too: `r := "a" !"b" /[a-z]/` refuses
     `a b` and accepts `a c`. A lookahead takes no text, and its place in the tree is an empty sequence,
     `["a", [], "c"]`.
   - Defect: the node of each iteration of a quantified group (`quantified`), and each node that a list template
     builds from a child, have span 0..0 (`ENGINE-UNIVERSAL-SERVICES.200`).
9. **Left-recursion elimination** (point 9). Elimination runs with no flag, on every path, and a user never writes
   around direct left recursion.
   - Measured: `--lint-grammar` reads `left_recursion_eliminated=1` on `e := e "+" num | num`; the parser
     `--generate-parser` writes with `--eliminate-left-recursion` is byte-identical to the one it writes without; and
     both backends parse `1+2+3` with that rule.
   - Read in the code: the interpreter's loader eliminates, the parse harness passes the flag by default, and the
     flag can only set what is already set, so no switch turns the elimination off.
   - The tree of an alternative with no `->` is item 1's defect (`ENGINE-UNIVERSAL-SERVICES.199`).
10. **A bare identifier** (point 10). A bare identifier in a template is a string: `-> node_kind` gives
    `"node_kind"`, and `-> {kind: node_kind}` gives `{"kind": "node_kind"}`.
11. **The store directives** (point 11).
    - `@emit_fact` takes an object: `@emit_fact: { kind: K, name: $2 }`. The fact's name is the text of the reference:
      with `decl := "t" ident ";"` emitting `name: $2` and `use := ident` asking `has_fact`, `t foo;foo` is accepted
      and `t foo;bar` refused. The form `@emit_fact: type_name` is refused at load: "Directive '@emit_fact' expects an
      object payload."
    - `@predicate` takes a name or an object: `@predicate: { name: has_fact, args: [K, $1], phase: post }`. The call
      form `@predicate: has_fact(K, $head)` is refused at load ("expects a predicate name or structured object
      payload"). Written without a colon, `@predicate has_fact(K, $1)` is refused too: "is no annotation: it is
      written `@name: payload`".
    - With no `phase:`, a predicate runs before its rule, where the rule's own children do not exist yet. Write
      `phase: post` to read them.
    - `$head` and `$text` are no built-in names in a predicate. Each is a named reference, and it resolves to the key
      of that name in the rule's own template. With `use := ident -> {head: $1}` and `args: [k, $head]`, `t foo;foo`
      is accepted and `t foo;bar` refused (`p11u`). `grammars/systemverilog.ebnf`'s `context_member_method_call`
      does the same. On a rule with no such key, it does not resolve (`p11v`). Measured on both backends.
    - `@open_scope` and `@close_scope` take `{ kind: K }`. `{ name: K }` is refused at load: "Directive '@open_scope'
      requires a 'kind' field" (measured on both backends, `p11s`, `p11t`).
    - On a rule whose template returns an object, an `@emit_fact` names the object's key: `name: $name` above
      `type_declaration := "typedef" data_type identifier ";" -> {kind: "typedef", name: $3}`. Defect: a positional
      reference there, `name: $3`, does not resolve, and every text is refused (`ENGINE-UNIVERSAL-SERVICES.201`).
    - Defect: a predicate argument that cannot resolve (`$head` or `$text` on a rule with no such key, or `$1` before the rule) refuses every
      text, with "could not resolve attribute reference" or with no message, where the grammar should be refused at
      load (`ENGINE-UNIVERSAL-SERVICES.191`).
12. **`@fact_kind`** (point 12). The key is `name`: `@fact_kind: { name: K, attributes: [A, …] }`. `kind` is refused:
    "@fact_kind: unknown field 'kind' (accepted: name, attributes, required, indexes, scope_kind, exportable,
    artefact_kind, description, visibility)". `attributes` is required and must not be empty (V-DECL-2). `@fact_kind`
    is not required before `@emit_fact`: a grammar with none works, and an emitted kind that no `@fact_kind`
    declares is accepted.

## Scope Layers
PGEN annotation behavior is defined in three layers:

1. Bootstrap parser contract (built-in; the semantic one intentionally limited and permissive, the return one the
   template grammar's language since `ANNOTATION-CONTRACT.16`, see *Bootstrap Return Annotation Contract*):
   - `grammars/builtin_return_annotation.ebnf`
   - `grammars/builtin_semantic_annotation.ebnf`
   - These builtin grammars are the bootstrap-safe annotation contracts used to generate `generated/return_annotation_parser.rs` and `generated/semantic_annotation_parser.rs` in bootstrap mode, which is how PGEN avoids the annotation-parser chicken-and-egg problem.
   - Runtime implementations:
     - `rust/src/ast_pipeline/unified_return_ast.rs`
     - `rust/src/ast_pipeline/unified_semantic_ast.rs`
2. Full generated grammar contract:
   - `grammars/return_annotation.ebnf`
   - `grammars/semantic_annotation.ebnf`
3. Typed validation contract (generation-time diagnostics):
   - `rust/src/ast_pipeline/annotation_validator.rs`

## Bootstrap Return Annotation Contract
Normative input/output behavior for bootstrap return parsing. Since 2026-12-22 (`ANNOTATION-CONTRACT.16`) the bootstrap
reader reads the language of `grammars/return_annotation.ebnf`, with that grammar's verdict and tree on every template;
two unit tests hold it there, one on a corpus of the language's edges and one on every template of the tracked grammars
(`unified_return_ast::tests::the_bootstrap_reader_reads_the_template_grammars_language`,
`every_template_of_every_tracked_grammar_reads_the_same_on_both_readers`).

- Layout is the template grammar's: the white space ` `, tab, line feed and carriage return, and the comments of its
  `@comments` directive (`/* … */`, `// …`, `# …`), between any two tokens, a reference's included (`$1 . a`, `$ 1`,
  `$1 :: 2 *`, `$1 /* c */`). A string holds its text as written: no comment is read inside it.
- An optional leading `->` is taken after leading layout; layout is then trimmed.
- Empty payload after normalization maps to passthrough (`$1` on round-trip).
- Positional refs (`$N`) are 1-based (`$1` = first child).
- Whole-match text (`$text`, alias `$0`) is supported — returns the rule's full matched source text as one
  string `Terminal` (the native, Rust-regex-free equivalent of a `/.../`-with-capture; Perl5 convention:
  `$0` = whole match, `$1`..`$N` = captures). Recognized on BOTH the bootstrap surface (`parse_bootstrap`)
  and the generated `return_annotation.ebnf` surface: `$text` via
  `matched_text_reference := '$' 'text' -> {type: "matched_text"}`, and `$0` (any index-0 spelling — `$0`,
  `$00`, `$+0`) via the positional path lowered to `UnifiedReturnAST::MatchedText` → codegen
  `ParseContent::Terminal(&input[start..end])`. REGEX-SELF-HOSTING.3 (`$text`) / .3a (`$0`).
- The whole match is a flat string and is valid only as a BASE value. Composing extraction/property/index
  access on it (`$0::first`, `$0.field`, `$0[i]`, likewise for `$text`) is a semantic error
  (`E_RET_WHOLE_MATCH_NOT_COMPOSABLE`) — there is no "0th child" to index. (The former `E_RET_POS_ZERO` is
  retired: index 0 is now the meaningful whole-match, not an error.)
- Extraction (`::first`, `::last`, `::N` with `N` a positive integer written without a leading zero) follows a bare
  `$N` only: `$1.a::2` and `($1)::2` are refused, as are `::0` and `::01`.
- The accessors `.name` (an identifier) and `[expression]` follow `$N`, `( expression )` or another accessor; nothing
  follows an extraction but its own `*`, and nothing follows a spread (`$2::first.x` and `$1**.a` are refused).
- One `*` (spread) or `**` (flat spread) may end `$N`, an accessor, a parenthesis or an extraction. After an extraction
  the first `*` is the extraction's own, so `$1::2**` is a spread of `$1::2*` and `$1::2***` a flat spread of it. A
  literal is not spread: `[1*]`, `["a"*]` and `[{a: 1}*]` are refused.
- An object key is an identifier or a quoted string (`property_key := identifier | string_literal`): `{a-b: 1}`,
  `{1: 2}` and `{a b: 1}` are refused. Duplicate keys keep the last value.
- A string is quoted with `"` or `'` and has no escapes: it ends at its next quote of the same kind, so `"a\"b"` is
  refused and `["a\", $1]` holds the string `a\`.
- Trailing text is refused: after a spread (`$1*trailing`), after an access (`$1[0]trailing`), after a whole value.
- Leading, trailing and consecutive top-level commas in arrays and objects are refused.
- Until 2026-12-22 the reader took keys of any text, accessors after an extraction or a spread, extractions after an
  accessor, a `\` before a quote and a spread of any array element; it refused white space inside a reference and
  `$1::2***`; and it read `$1::2**` as a flat spread of `$1::2`. Templates of the tracked grammars were not affected
  (the census test above).

Source contract references:
- `grammars/builtin_return_annotation.ebnf`
- `rust/src/ast_pipeline/unified_return_ast.rs`

## Bootstrap Semantic Annotation Contract
Normative input/output behavior for bootstrap semantic parsing:

- Input is always outer-trimmed.
- Parser never hard-fails in current behavior.
- Classification order is:
  - `TransformExpr` when payload contains both `::parse::<` and `>().unwrap_or(`.
  - `Structured` when the bootstrap structured-value parser accepts the trimmed payload.
  - `Raw` otherwise.
- `TransformExpr` detection is marker-based only; it is not a structural expression parser.
- Current bootstrap structured payload subset includes:
  - scalar strings, numbers, booleans, null-like values, identifiers, and rule references
  - arrays of structured values
  - objects with identifier/string keys and structured values
- Empty or nonsensical payloads remain accepted and fall back to `Raw`.
- For same-line inline rule-body semantic annotations scanned by `rust/src/ebnf_frontend.rs`:
  - payload capture is bounded and must not consume following rule-body syntax on the same line
  - maintained inline payload shapes are:
    - quoted string / single-quoted string payloads
    - balanced `{...}`, `[...]`, or `(...)` payloads
    - scalar non-whitespace payloads
  - unterminated quoted or balanced payloads are malformed inline-annotation input, not “rest-of-line” payloads

Source contract references:
- `grammars/builtin_semantic_annotation.ebnf`
- `rust/src/ast_pipeline/unified_semantic_ast.rs`
- `rust/src/ebnf_frontend.rs`

## Rule Reference Syntax (Normative)

Normative grammar for `$<ref>` references inside semantic-annotation directive payloads — accepted by both the EBNF surface (`grammars/semantic_annotation.ebnf::rule_reference_name`) and the hand-rolled grammar-directive-payload parser (`StructuredSemanticValueParser::parse_rule_reference` in `unified_semantic_ast.rs`).

```
rule_reference   ::= "$" head segment*
head             ::= /[a-zA-Z_][a-zA-Z0-9_]*/        # named
                  |  /[0-9]+/                          # positional, 1-indexed
segment          ::= "." /[a-zA-Z_][a-zA-Z0-9_]*/     # dotted property
                  |  "[" /[0-9]+/ "]"                  # non-negative integer index
```

Normative invariants:

1. **Depth is structurally unbounded.** The Kleene `*` on `segment` is mathematically unbounded; no implementation layer may introduce a static depth cap without an explicit normative leaf that justifies the cap and updates this spec. Locked by `bootstrap_semantic_dotted_rule_reference_depth_is_structurally_unbounded` (64 dotted segments) and `bootstrap_semantic_indexed_rule_reference_depth_is_structurally_unbounded` (32 dotted + 32 indexed = 64 mixed) regression tests in `rust/src/ast_pipeline/unified_semantic_ast.rs::tests`.

2. **Strict trailing-dot / strict-bracket policy.** A bare `.` not followed by an identifier, or a `[` not followed by `<digits>` then `]`, MUST roll back to before the offending segment. The reference parser MUST NOT silently swallow a malformed segment, MUST NOT error on malformed input directly, and MUST leave the malformed leftover for the surrounding payload parser to handle (which typically then falls back to `Raw` via the bootstrap classification order).

3. **Resolution dispatches on rule content variant.** For shaped-JSON content (`ParseContent::Shaped`, serialized as `"Json"` — rules with `->` return annotations), the resolver walks via `serde_json::Value::get`, which polymorphically accepts both `&str` (property) and `usize` (index). For raw-tree content (rules without `->`), the resolver uses `find_semantic_named_descendant` for property segments and `find_semantic_indexed_child` for `[N]` segments. The walk is iterative across the lexed segment vector — there is no recursion on the reference depth itself. Raw-tree positional-walk semantics (AST-dump-established, `POSITIONAL-PAYLOAD-REFS.2`, differentially pinned by `sem_ref_positional` / `sem_ref_positional_deep_unresolvable`): a positional element that binds a RULE wraps that rule's node in `Alternative` content, so (a) a dotted segment MAY self-match the wrapped node's rule name (`$2.word` resolves when position 2 *is* the `word` element), (b) a `[M]` segment on such an element accepts only `[0]` (the Alternative unwrap) — indexing INTO the bound rule's children is the chained form `$N[0][M]`, and (c) a segment walking into terminal content (a literal element, or past a leaf) fails resolution, which is a hard directive error that fails the rule on both the generated parser and the interpreter.

4. **Subset boundary is fixed.** Dotted property access + non-negative integer array indexing only. NOT full JSONPath. The following are explicitly OUT OF SCOPE and would require their own normative leaf:
   - Filters: `[?(@.foo > 0)]`
   - Wildcards: `*`, `**`
   - Recursive descent: `..`
   - Negative indices: `[-1]`
   - Range slices: `[0:5]`
   - Function calls in references: `$length(items)`

5. **Two-surface lockstep.** The EBNF-language surface (`semantic_annotation.ebnf` → `semantic_annotation_parser.rs`) and the runtime grammar-directive-payload surface (`StructuredSemanticValueParser::parse_rule_reference`) MUST stay consistent. A change to one is not normative until the other is also updated. This asymmetry was surfaced by `SV-EXH-PROOF.3.3.4.a.1` (`PGEN-SV-EXH-PROOF-0026`).

6. **Compiled-literal sigil discipline.** When the payload parser captures a `$<ref>` into a compiled `RuleReference` literal, a NAMED reference freezes sigil-STRIPPED (`$body` → `RuleReference("body")`) while a POSITIONAL (digit-headed) reference freezes sigil-PRESERVED (`$2.word` → `RuleReference("$2.word")`) — the runtime resolver (`resolve_semantic_reference`) dispatches to the positional walk only on a `$`-headed, digit-bodied reference, and its segment parser requires the `$` itself. HISTORY: until `POSITIONAL-PAYLOAD-REFS.2` (2026-07-06) positional references were ALSO stripped, routing them to the named lexer (which rejects a digit head) — a positional reference in a directive payload could never resolve. The single capture point is `parse_rule_reference` (`unified_semantic_ast.rs`); the interpreter compiles annotations with the same shared function, so parity is automatic.

7. **Raw capture on the non-`Or` transform path (`RAWCAP-TRANSFORM-PATH.2`, 2026-07-09).** A `@predicate` resolves each arg against a *view*: the default (and explicit `raw`) view resolves against the rule's RAW body content; `view: shaped` resolves against the rule's `->` output. For a rule whose body is an `Or`, codegen always captures the raw body content before the per-branch transform, so a raw-view POSITIONAL (`$N`) arg resolves against the ordered raw captures. For a rule whose body is a **non-`Or`** node (Sequence / Atom / Quantified / Lookahead) that ALSO carries a `->`, the transform shadows the rule result with the shaped `ParseContent::Shaped` (serialized as `"Json"`); a positional `$N` has no slot in a Json object, so — before this fix — a raw-view positional predicate hard-errored ("could not resolve attribute reference '$N'"). The fix captures the raw body content on the non-`Or` transform path too, but **narrowly**: only when the rule has a raw-view POST predicate that uses a positional (`$N`) reference (`needs_positional_raw_post_capture_for_rule`). NAMED refs on a `->` rule are DELIBERATELY unaffected — they continue to resolve against the shaped Json per the `SEMREF-SHAPED` contract (item 3), because a `->` rule's declared output is its semantic surface for named refs; capturing raw for them would regress consumers such as the SystemVerilog `declared_*` family and regex `numeric_backreference`. The capture is decided at CODEGEN time (mirroring the `->`-span-transform emit): the capture token is emitted ONLY for a rule that actually has a positional raw-view post-predicate, so a rule without one — every shipped grammar rule today — is byte-identical to the pre-fix codegen (no token, no `unused_assignments`). The in-process interpreter applies the same gate at runtime, so the differential-equivalence contract holds. Differentially pinned by `sem_value_compare_under_transform` (`parse_harness_semantic_suite`): a non-`Or` `->` Sequence rule with a positional `value_compare` REJECTs pre-fix (hard error), and the comparison decides the verdict post-fix, byte-identical across the interpreter and the compile-and-run oracle.

Source contract references:
- `grammars/semantic_annotation.ebnf` (production: `rule_reference_name`)
- `rust/src/ast_pipeline/unified_semantic_ast.rs` (`StructuredSemanticValueParser::parse_rule_reference`)
- `rust/src/ast_pipeline/ast_based_generator.rs` (resolver helpers: `lex_semantic_reference_segments_suffix`, `lex_semantic_reference_segments_named`, `parse_bracketed_index`, `find_semantic_indexed_child`, `resolve_positional_semantic_reference`, `resolve_named_semantic_reference`)

## A Node Chosen at the End of the Parse (Normative)

`ENGINE-UNIVERSAL-SERVICES.139` (2026-12-16). `@predicate: { name, args, phase: choose }` settles which of two nodes a rule returns.

1. **Both nodes are returned.** Each alternative of the rule has a return annotation that is an object with exactly the fields
   `if_so` and `if_not`. Anything else is a compile error.
2. **One question, on the rule.** A second one on the rule, one on an alternative, and an argument that is a captured position are compile errors.
3. **When it is resolved and when it is answered.** The arguments are resolved at the rule's commit, against what the rule returned; the
   question is answered once the parse ends, against every fact of the text. It rolls back and is replayed as a `phase: final` obligation is.
4. **The answer.** *Yes* gives `if_so`; *no*, and a question that has no answer, give `if_not`. It never refuses the text.
5. **No undecided node leaves the parse.** `parse`, `parse_from`, `parse_full` and `parse_full_from` return a settled tree, and the questions of `phase: final`
   (a tree measure among them) are asked of the settled one. A parse that does not read its whole input settles on the facts it has.
6. **It is no gate.** The sample generator and the well-formedness pass read no requirement in it.
7. A grammar with no such question gets a generated parser with the bytes it had.

Source contract references: `rust/src/ast_pipeline/late_choice.rs`; `SemanticRuntimeState::enqueue_late_choice`, `late_answers` and
`check_late_choices` in `rust/src/ast_pipeline/semantic_runtime.rs`; the case `sem_late_choice` of `rust/src/parse_harness_semantic_suite.rs`.
Worked example: the platform book, *The semantic store*.

## The Number of a Fact (Normative)

`ENGINE-UNIVERSAL-SERVICES.135` (2026-12-15). Two built-in predicates ask for the number a fact of a kind has, where
`fact_count_at_least` asks how many there are.

1. **`fact_number_at_least(kind, N[, region_kind])`**, at any phase: is the number in force at least N? The facts of `kind` are
   numbered in the order they are emitted. A fact of `region_kind` moves the number by its NAME: `open` opens a region,
   `next` begins a further alternative and puts the number back to the one the region opened at, `close` goes on from the
   highest that an alternative reached. Regions nest. Without a region kind, or in a text that holds no region, the answer is
   `fact_count_at_least`'s.
2. **`fact_number_from_here_at_least(kind, N[, region_kind])`**, at `phase: final` alone: will the number reach N more than it is
   where the rule stands? The number at the rule is fixed when its obligation is registered. Another phase is a compile
   error.
3. **A marker's name is literal.** An `@emit_fact` of a region kind whose name is not `open`, `next` or `close`, or is computed,
   is a compile error.
4. **Both kinds have a producer.** A kind or a region kind that no rule emits is an unbound fact kind of the well-formedness
   pass.
5. The number is derived from the facts: it rolls back and is replayed with them.

Source contract references: `rust/src/ast_pipeline/semantic_runtime.rs` (`SemanticRuntimeState::fact_number`,
`question_from_here_as_absolute`, `check_numbering_region_markers`); the cases `sem_fact_number` and
`sem_fact_number_from_here` of `rust/src/parse_harness_semantic_suite.rs`. Worked example: the platform book,
*The semantic store*.

## Fact & Scope Name Matching (Normative)

How the semantic store compares NAMES in queries (`has_fact`, `lacks_fact`,
`has_fact_in_current_scope`, `has_fact_attribute`, `fact_attribute_equals`,
`lacks_fact_attribute_equals`, `current_scope_is`) against stored fact/scope names — the
`FACT-NAME-MATCHING.2` contract (2026-07-06):

1. **Name matching is TEXTUAL for text-bearing values.** `String("x")`, `Identifier("x")`,
   `RuleReference("x")`, and `Number("x")` all denote the text `x` and match each other. A quoted
   `"special"` predicate arg therefore matches a `$ref`-emitted fact name (which the emit hook
   coerces to `Identifier` via `coerce_semantic_runtime_scalar`). `Boolean` and `Null` names have
   no scalar text and match only their own variant/value. This is EXACTLY the semantics attribute
   VALUES have always had (`semantic_values_match` — "scalar-friendly", d4dc2284) and that
   `resolve_path`'s fact/scope name lookups have always had (`fact_name_matches`), now applied
   uniformly: kind (textual, case-insensitive), attribute key (textual, case-insensitive),
   attribute value (textual), fact name (textual, case-SENSITIVE), scope name (textual,
   case-SENSITIVE).
2. **Mechanism.** The fact index normalizes its name key (`FactNameKey`: text-bearing variants →
   their scalar text; `Boolean`/`Null` distinct) at insert, remove, and every query;
   `current_scope_is` compares via `semantic_runtime_values_match`. The index stays hash-based —
   the ≤200ns p99 store-performance contract is unaffected.
3. **HISTORY.** Until `FACT-NAME-MATCHING.2`, name matching was variant-STRICT (the index keyed on
   the raw `SemanticRuntimeValue` enum — an accident of the `be3c5754` performance-index commit
   inheriting the original `==` comparison), so the natural quoted form `args: [mode, "special"]`
   was a silently dead gate and grammars used the unquoted-identifier workaround convention.
   Quoted and unquoted name args are now equivalent; the workaround convention remains valid
   style. Differentially pinned by the `sem_quoted_name_args` suite case (both implementations,
   both unified sites).

Source contract references:
- `rust/src/ast_pipeline/semantic_runtime.rs` (`FactNameKey`, `FactIndex::{insert,remove,any_with_name,any_with_name_at_scope,positions_for_name}`, `semantic_runtime_values_match`, `semantic_values_match`, `fact_name_matches`)
- `rust/src/parse_harness_semantic_suite.rs` (`sem_quoted_name_args`)

## Effects Timing (Normative)

When semantic-directive EFFECTS (`@emit_fact` emissions, `@open_scope`/`@close_scope` scope
changes, library imports/exports) take effect and when they are undone — the `SEM-FINDINGS` F5
contract (2026-07-06, differentially pinned by the `sem_zero_len_emit` suite case on both the
generated parser and the interpreter):

1. **Effects commit on RULE SUCCESS — including zero-length success.** A rule that succeeds
   matching zero bytes (e.g. `maybe := "x"?` on input that has no `x`) fires its rule-level
   effects exactly like any other success. A zero-width marker emission is a legitimate, reliable
   idiom (cf. the `en := "on"?` enabling pattern).
2. **Rollback is TRANSACTIONAL, not structural.** Effects are undone only by the transaction
   rollback that accompanies a parse FAILURE or a losing tournament branch (C3-B). In particular,
   a quantifier's zero-length guard — which discards a zero-length iteration STRUCTURALLY to
   prevent infinite loops — is an anti-infinite-loop mechanism, NOT a transaction boundary: the
   discarded iteration's rule SUCCEEDED, so its effects PERSIST in the store even though the
   iteration contributes no node to the tree.
3. **Consequence for grammar authors.** "The fact is in the store iff the emitting rule's success
   was committed" — where a structurally-discarded zero-length iteration counts as COMMITTED
   (its success survived; only its tree contribution was dropped). An author who wants
   no-effect-when-empty must make the emitting rule fail on empty (consume ≥1 byte) rather than
   rely on the guard's discard.

Source contract references:
- `rust/src/parse_harness_semantic_suite.rs` (`sem_zero_len_emit` — the differential pin)
- `rust/src/ast_pipeline/ast_based_generator.rs` (the quantifier zero-length guard + the
  `with_semantic_runtime_rule_transaction` commit/rollback wrapper)

## Semantic Leverage Contract (Parser + Stimuli)
Normative runtime leverage behavior for semantic annotations:

- Parser generation (`rust/src/ast_pipeline/ast_based_generator.rs`):
  - `TransformExpr` currently steers regex atom code generation for matching rule names.
  - Canonical parse transforms (`str::parse::<T>().unwrap_or(default)`) emit `TransformedTerminal` code paths.
  - Target type parsing is path-aware (for example `std::primitive::i64`).
  - `@profiles` is typed/validated and currently drives parser-side rule/profile guards in generated parsers.
  - `@comments` (`ENGINE-UNIVERSAL-SERVICES.161`) is the grammar-level list of the language's comments, `[ { open: "//" }, { open: "/*", close: "*/" } ]`:
    without `close` a comment ends with its line. A parser skips the declared comments where it skips layout, and no others;
    a grammar that declares none has none. A comment whose closing text never comes is refused.
  - `@character_spellings` (`ENGINE-UNIVERSAL-SERVICES.161`) is the grammar-level table of the spellings that stand for one character
    (`{ open, value }`, `{ open, base, lead, close, most, blanks }`, `{ open, first, last, upper, and, xor }`). `value_compare_codepoint`
    reads it; without it a text of one character is compared, and no other.
  - `@source_encoding` (`JSON-RFC8259.6`) is the grammar-level list of the encodings that a file of the language may have, from
    `utf_8` (required), `utf_8_bom`, `utf_16` and `iso_8859_1`. The hosts that read files do not try a step that the list leaves out;
    a grammar without it has all four. It says nothing of a string that a host hands to the parser.
  - `@whitespace_sensitive` (WS-DIRECTIVE.2) is the grammar-level LAYOUT-POLICY directive:
    - payload `true` | `false` | `{ terminals: <bool>, regex_tokens: <bool>, trailing: <bool> }` (absent field = `false`),
    - a `true` facet means the generated parser must NOT auto-skip layout at that point (`terminals` → `match_string` leading skip, `regex_tokens` → `match_regex` leading skip, `trailing` → `parse_full` trailing consumption),
    - default (directive absent) is whitespace-INSENSITIVE (all skips active),
    - grammar-level semantics: every occurrence is merged; identical duplicates are allowed, conflicting payloads are a hard compile error; malformed payloads (unknown field / non-boolean value) are hard compile errors,
    - compiled by `semantic_runtime::compile_layout_sensitivity` into `CompiledSemanticRuntimeAnnotations::layout_sensitivity()`; consumed by parser codegen AND the parse-harness interpreter (one source of truth),
    - compile-time only: it never enters the per-rule runtime directive lists, so declaring it is emit-neutral for the serialized runtime-annotations blob and for the rule it mechanically binds to,
    - declared today by `grammars/regex.ebnf` (`true`) and `grammars/systemverilog_preprocessor.ebnf` (`{ regex_tokens: true }`) — this directive replaced the retired engine-side grammar-NAME layout gate,
    - lint surface: `W_SEM_INVALID_WHITESPACE_SENSITIVE_PAYLOAD` (validator warning through the SAME payload parser codegen uses).
  - `@default_profile` (DEFAULT-PROFILE.2) is the grammar-level DEFAULT-DIALECT-PROFILE directive:
    - payload = ONE non-empty profile name (identifier-shaped scalar such as `pcre2`, or a quoted string for other characters),
    - it names the profile an UNSPECIFIED/empty requested profile resolves to; an explicit requested profile always wins,
    - default (directive absent) keeps the permissive unspecified-profile posture (the `rule_profile_is_enabled` guard treats an unset profile as "all rules active"),
    - grammar-level semantics: every occurrence is merged; identical duplicates are allowed, conflicting payloads are a hard compile error; malformed payloads (empty / non-scalar / non-identifier-shaped) are hard compile errors,
    - compiled by `semantic_runtime::compile_default_profile` into `CompiledSemanticRuntimeAnnotations::default_profile()`; consumed by parser codegen (the generated parser embeds a `DEFAULT_GRAMMAR_PROFILE` constant, its constructor starts on it, and `set_grammar_profile(None)` RESTORES it), the generation-side profile filter, the parser registry's `active_grammar_profile` (via the generated constant), and the parse-harness interpreter (one source of truth),
    - compile-time only: it never enters the per-rule runtime directive lists, so declaring it is emit-neutral for the serialized runtime-annotations blob and for the rule it mechanically binds to,
    - declared today by `grammars/regex.ebnf` (`pcre2` — PCRE2-faithful by default, `relaxed` the opt-out) — this directive replaced the retired engine-side `== "regex" → "pcre2"` name literals (parse registry / generation filter / embedding API),
    - lint surface: `W_SEM_INVALID_DEFAULT_PROFILE_PAYLOAD` (validator warning through the SAME payload parser codegen uses).
  - `@profile_alias` (PROFILE-ALIAS.2) is the grammar-level REQUEST-SPELLING-ALIAS directive:
    - payload = an object of `alias-spelling → canonical-profile-name` pairs (keys quoted — needed for spellings like `"1364-2005"` — or bare identifier-shaped; targets identifier-shaped),
    - a requested profile spelling is looked up CASE-INSENSITIVELY; a declared spelling resolves to its canonical target, an undeclared spelling passes through UN-COERCED (it simply matches no `@profiles` list),
    - default (directive absent) = no aliasing — requested profiles pass through unchanged,
    - grammar-level MERGE semantics (deliberately unlike `@default_profile`'s single scalar): multiple declarations merge into one map; re-declaring a spelling with the SAME target is allowed, with a DIFFERENT target is a hard compile error,
    - well-formedness (hard compile errors): every alias target must be a member of the grammar's declared profile UNIVERSE (the union of every `@profiles` list payload plus the `@default_profile` payload — this also forbids alias→alias chains by construction); an alias key may not shadow a canonical profile name; declaring aliases in a grammar with NO declared profiles is an error; malformed payloads (non-object / empty object / empty or non-scalar or non-identifier-shaped entries) are errors,
    - compiled by `semantic_runtime::compile_profile_aliases` into `CompiledSemanticRuntimeAnnotations::profile_aliases()` (+ the `resolve_profile_alias` helper); consumed by parser codegen (the generated parser embeds a sorted `GRAMMAR_PROFILE_ALIASES` constant + a public `resolve_grammar_profile_alias` resolver, and `set_grammar_profile` resolves explicit spellings through it), the parser registry's `active_grammar_profile` (via the generated constant), the generation-side profile filter, and the parse-harness interpreter (one source of truth),
    - compile-time only: it never enters the per-rule runtime directive lists, so declaring it is emit-neutral for the serialized runtime-annotations blob and for the rule it mechanically binds to,
    - declared today by `grammars/systemverilog.ebnf` (the `2017`/`ieee1800-2017`/`ieee_1800_2017` → `sv_2017`, `2023`-group → `sv_2023`, and `1364-2005`-group → `verilog_2005` spellings) — this directive replaced the retired engine-side alias tables (the parser registry's `"systemverilog"` match arm and the global `main.rs` spelling table; the embedding API's typed `GrammarProfile::FromStr` spellings remain as typed-contract convenience, drift-gated against the generated constant),
    - lint surface: `W_SEM_INVALID_PROFILE_ALIAS_PAYLOAD` (validator warning through the SAME payload parser codegen uses).
  - `@tree_measure` (ENGINE-UNIVERSAL-SERVICES.154) is the grammar-level TREE-MEASURE directive:
    - payload = one object: `name`, `at` (the field of the returned root whose value, an alternation, is measured; the root itself where it has no such field), `otherwise` (the length of a node no row fits), `longest`, `longest_if_varies`, `alternatives_read`, optional `numbered_by` and `unnumbered_by` (fact kinds), `rows` (a list; the FIRST row that fits a node counts),
    - a row = `when` (an object of field path → text or list of texts; `a.b` is the field `b` of the field `a`) + EXACTLY ONE of `length`, `count`, `items`, `alternatives`, `branches`, `repeat` (with `least` and `most`), `refers_to_number` (optional `sign`, `one_target`), `refers_to_name` (optional `one_target`), `ends` + optional `apart`, `bounded`, `target` (with optional `named`), `renumbers`, `within`,
    - a word the payload reader takes for a truth value or null (`no`, `on`, `none`, …) is refused where a text is expected and has to be quoted,
    - the question `tree_measure_holds(NAME)` is allowed at `phase: final` alone; it has no answer while the parse runs and none in a `@predicate_def`,
    - meaning: the least and the greatest length of a node are added up from the left; a `bounded` node fails where a sum passes `longest`, where nothing limits it, where one of its alternatives varies and the greatest length passes `longest_if_varies`, or where more than `alternatives_read` alternatives were read for the whole tree; a reference to no target, to a target it stands in, or back into itself has no limit; a node of an `ends` row ends the sequence it stands in, and one with a repetition ends nothing outside that repetition,
    - the n-th node a `target` row fits, in the order of the text, belongs to the n-th fact of the two numbering kinds,
    - well-formedness (hard compile errors): a malformed table, a name declared twice, a measure no rule asks about, a question about an undeclared measure or at another phase, a numbering kind no `@emit_fact` emits,
    - compiled by `semantic_runtime::compile_tree_measures`; carried by the generated parser as one `install_tree_measures` call that the generator emits ONLY for a declaring grammar (emit-neutral for every other),
    - lint surface: `W_SEM_INVALID_TREE_MEASURE_PAYLOAD` (validator warning through the SAME payload parser codegen uses),
    - declared today by `grammars/regex.ebnf` (`lookbehind_length`).
  - `@profile_includes` (ENGINE-UNIVERSAL-SERVICES.149) is the grammar-level PROFILE-INCLUSION directive:
    - payload = an object of `including-profile → included-profile` pairs (both identifier-shaped canonical names; an alias is not accepted),
    - meaning: the including profile accepts every text the included profile accepts. A host reads a text under the requested profile (after alias and default resolution); when that reading REFUSES and the profile includes another, the host reads the WHOLE text ONCE MORE under the included profile with a NEW parser; an accepting second reading is the answer, with its tree; when both refuse, the FIRST refusal is the answer,
    - default (directive absent) = one reading,
    - grammar-level MERGE semantics: multiple declarations merge into one map; the SAME pair twice is allowed,
    - well-formedness (hard compile errors): a name that is not in the grammar's declared profile UNIVERSE, a profile that includes itself, a profile with two DIFFERENT included profiles, an included profile that itself includes one (no chain), a malformed payload,
    - compiled by `semantic_runtime::compile_profile_includes`, read through `CompiledSemanticRuntimeAnnotations::profile_included_by`; carried by the generated parser as one `set_profile_includes` call that the generator emits ONLY for a declaring grammar (emit-neutral for every other); applied by the hosts that build a parser per parse (the parser registry, the embedding API, the parse-harness interpreter) through `semantic_runtime::read_with_profile_inclusion`,
    - a generated parser by itself runs ONE reading; the refusal pass of the interpreter reads the requested profile alone,
    - declared today by `grammars/regex.ebnf` (`{ relaxed: pcre2 }`, regex release `1.1.118`),
    - lint surface: `W_SEM_INVALID_PROFILE_INCLUDES_PAYLOAD` (validator warning through the SAME payload parser codegen uses).
  - `Structured` and `Raw` semantic annotations do not alter regex atom parser generation behavior unless a typed directive path consumes them.
- Stimuli generation (`rust/src/ast_pipeline/stimuli_generator.rs`):
  - Regex sample generation checks semantic hints before regex-HIR sampling.
  - Current hint mapping is canonical-transform-driven and contract-enforced:
    - parse float targets -> `"1.0"`
    - parse integer/unsigned/isize/usize targets -> `"1"`
    - parse bool targets -> `"true"`
  - Non-canonical transform expressions do not apply typed hint overrides.
  - bare string payloads and literalish named string payloads (`sample|literal|example|stimulus`) -> unquoted literal output
  - `probe_sample` is the maintained probe-only literal hint:
    - payload shape matches the ordinary literalish string-hint path
    - it only activates when the annotated rule is the active generation entry
    - it exists so target-driven replay can seed broad dependency rules without short-circuiting ordinary top-level generation transitively
  - literalish sample hints now steer three maintained use sites:
    - regex atoms
    - non-regex non-OR rule expansion
    - branch-local OR alternatives through preserved inline branch semantic annotations
  - probe-only literal hints use the same non-regex / branch-local steering surfaces, but only for active-entry replay
  - branch-local inline semantic annotations depend on that bounded same-line scanner contract: the annotation payload may be inline, but following branch syntax must remain visible to the rule tokenizer
  - rule-level literal hints intentionally do not bypass OR rules; branch-local inline hints are the maintained way to steer a specific OR alternative while preserving branch accounting
  - `@quantified_separator` (STIMULI-SIGNOFF.12) is the RULE-level STACKED-RENDERING-SEPARATOR directive:
    - payload = a non-empty quoted separator string (shorthand — satisfied only by itself) or `{ insert: "...", satisfied_by: ["...", ...] }`; `satisfied_by` defaults to `[insert]` and MUST contain `insert`; string payloads support the standard escapes (`\n`, `\r`, `\t`),
    - it binds to the QUANTIFIED rule (the rule whose stacked renderings need separating): when the stimuli generator joins successive iterations of a quantified rule reference (`item*` / `item+` / bounded forms) and the referenced rule declares the directive, it inserts `insert` between two non-empty adjacent renderings UNLESS the junction is already separated (the output so far ends with — or the incoming rendering starts with — any `satisfied_by` spelling),
    - alternate junction spellings are GRAMMAR knowledge: svpp declares `{ insert: "\n", satisfied_by: ["\n", "\r\n"] }` on `pp_item` because its own `newline` token is `/\r?\n/` — the engine hardcodes no language-specific spellings,
    - rule-level semantics: identical duplicate declarations on one rule are allowed, conflicting payloads are that rule's compile error; a BRANCH-level attachment is a compile error (it is a whole-rule property); a declared-but-malformed payload fails generation LOUDLY at the first quantifier join that would need it,
    - compiled by `semantic_runtime::compile_quantified_separators` (per-rule verdict map); consumed ONLY by the stimuli generator — it compiles to ZERO runtime directives, never enters the per-rule runtime directive lists, and the annotated rule keeps the codegen fast-path emission (emit-neutral for every generated parser; pinned by the `quantified_separator_directive_keeps_the_annotated_rule_on_the_fast_path` codegen test),
    - declared today by `grammars/systemverilog_preprocessor.ebnf` on `pp_item` — this directive replaced the retired generator name-gate (`grammar_name == "systemverilog_preprocessor"` + four hardcoded container-rule names in `should_insert_quantified_separator`), the last per-language literal in the stimuli generator,
    - lint surface: `W_SEM_INVALID_QUANTIFIED_SEPARATOR_PAYLOAD` (validator warning through the SAME payload parser the generator compiles with).
  - `@refusal` (ENGINE-UNIVERSAL-SERVICES.123) is the RULE-level directive that names the clause of a refusal:
    - payload = `{ code: "snake_case_name", clause: "the sentence" }`, both required; identical duplicates on one rule are allowed, conflicting payloads and a BRANCH-level attachment are compile errors. Compiled by `semantic_runtime::compile_refusal_directives`; lint surface `W_SEM_INVALID_REFUSAL_PAYLOAD`, through the same payload parser.
    - a first pass cannot observe the rule: the generated `parse_<rule>` returns `Backtrack` as its first statement unless the second pass is on, before the recursion frame, the call counter, coverage and `furthest_position`; the rule's ordinary method is emitted as `__pgen_refusal_body_<rule>`. It is its own gate, not a `@profiles` entry: a `@profiles` gate opens inside a negative lookahead and under an unnamed profile.
    - the second pass is `read_refusal(self) -> Option<GrammarRefusal>`, emitted only for a grammar that declares the directive: the protocol graph with the rules live, returning the first that matched. The interpreter's mirror is `parse_harness_interpreter::interpret_read_refusal`. A grammar with no `@refusal` emits no byte of any of this.
    - refused at codegen by rule name (`grammar_wellformedness::check_refusal_rules`): a malformed payload; the entry rule; a rule nothing references; a rule that can match nothing; a rule offered as an alternative outside `@branch_policy: ordered` (a longest-match choice runs every alternative, so the refusal would answer on input a real alternative takes). Generation and the certificate read the grammar without `grammar_wellformedness::refusal_surface_rules` (every `@refusal` rule and whatever only they reach).
  - `@gen_emit_fact` / `@gen_predicate` (STIMULI-SIGNOFF.13.4) are the GENERATION-SIDE duals of `@emit_fact` / `@predicate` — the declarative gate for CROSS-REFERENTIAL constraints whose parse-time evaluation is UNSOUND because the reference target may legally appear LATER in the input (forward references — the motivating case is the regex scan-substring capture list, where PCRE2 validates references against the FULL-pattern capture inventory and `(*scs:('a'))(?<a>x)` is valid):
    - payloads are EXACTLY the `@emit_fact` / `@predicate` payload schemas, parsed by the same parsers (`semantic_runtime::parse_gen_emit_fact_payload` / `parse_gen_predicate_payload`) — no second dialect,
    - both are StimuliSteering: they compile to ZERO runtime directives, never enter parser artifacts, and the annotated rule keeps the codegen fast-path emission (pinned by the `gen_store_directives_keep_the_annotated_rule_on_the_fast_path` codegen test); parse-time acceptance is untouched (the parse-side check, if any, stays in its own layer),
    - `@gen_emit_fact` folds into the generator's generation-time store emission (on rule success; an undotted `$ref` name registers the rule's WHOLE render, so bind it to a rule whose render IS the registered value — e.g. regex `capture_name`); emissions are checkpoint/rollback-safe across the generation tournament,
    - `@gen_predicate` registers its fact-kind into the generation count-prune (zero live facts ⇒ the annotated rule is ungeneratable and backtracks) AND the count-prelude witness arming (targeting the rule — or a carrier whose MANDATORY render is forced through it — arms one upstream producer iteration), and derives a render-time VALUE DRAW from the predicate shape:
      - `has_fact(K, $ref)` — the rule's whole render is drawn seeded-deterministically from the live `K`-fact names,
      - `fact_count_at_least(K, $ref)` — drawn from `1..=count(K)` (absolute in-range indices only),
      - `fact_count_at_least(K, N)` — prune/prelude at the literal threshold, no draw,
      - `fact_number_at_least(K, $ref, R)` — drawn from `1..=` the number in force of `K` with the numbering regions of `R`
        (`ENGINE-UNIVERSAL-SERVICES.135`); with a literal `N`, prune/prelude on that number,
    - the draw enforces the SOUND already-generated-prefix subset: a forward-referencing-ONLY position (e.g. an scs group as the generation entry, whose capture list renders before its body) is honestly ungeneratable; the parseable language is unchanged,
    - draws key ONLY off `@gen_predicate` — parse-time `@predicate` generation behavior is byte-identical to the pre-13.4 engine,
    - declared today by `grammars/regex.ebnf`: `capture_name` (`@gen_emit_fact { kind: regex_capture_name, name: $name }`), `scs_capture_name` (`@gen_predicate has_fact(regex_capture_name, $text)`), `scs_capture_number` (`@gen_predicate fact_number_at_least(regex_capture_group, $value, regex_group_numbering)`),
    - lint surfaces: `W_SEM_INVALID_GEN_EMIT_FACT_PAYLOAD` / `W_SEM_INVALID_GEN_PREDICATE_PAYLOAD` (validator warnings through the SAME payload parsers).
- Shared canonical-transform parser utility:
  - `rust/src/ast_pipeline/semantic_transform.rs`
  - Used by validator, parser codegen, and stimuli hinting paths.
- Semantic runtime scaffold (`rust/src/ast_pipeline/semantic_runtime.rs`):
  - `@emit_fact`, `@open_scope`, `@close_scope`, and `@predicate` are typed/validated semantic directives with active generated-parser runtime behavior.
  - Their payloads currently rely on `UnifiedSemanticAST::Structured` values (object/array/scalar forms as appropriate) rather than raw-string-only handling.
  - Generated parsers compile these directives into semantic runtime flow for:
    - scope open/close effects
    - fact emission
    - pre/post/branch predicate gating
- Additional semantic steering contract (Phase K):
  - SC-01 canonical terminal transform/coercion Tier-4 contract:
    - shared canonical-transform parser utility contracts:
      - canonical `str::parse::<T>().unwrap_or(default)` expressions must parse successfully,
      - outer-whitespace trimming must not change canonical parsing,
      - noncanonical transform expressions must be rejected by the shared parser utility.
    - validator/codegen/stimuli contracts:
      - canonical transform expressions must validate cleanly,
      - strict semantic-transform mode must promote noncanonical transforms to errors,
      - parser codegen must emit `TransformedTerminal` paths for canonical transforms, including path target types,
      - stimuli generation must derive canonical numeric/float/bool hints and ignore noncanonical transforms.
    - dedicated shared semantic contract slice:
      - `rust/test_data/semantic_annotation/sc01_contract.json`
      - the shared slice currently tracks the named canonical-transform parseability boundary explicitly:
        - bootstrap parser: pass
        - generated parser: expected_fail
    - dedicated gate target:
      - `make -C rust sc01_contract_gate`
    - gate includes differential mismatch taxonomy parity checks over the SC-01 suite:
      - the comparable-only differential slice is currently empty because generated semantic parsing does not yet accept named canonical transform expressions,
      - allowed mismatch categories are constrained to the differential taxonomy set,
      - category-count totals must match `mismatched_cases`,
      - SC-01 currently still requires `mismatched_cases == 0`.
  - SC-02 raw literal sample hint Tier-4 contract:
    - stimuli runtime contracts:
      - bare quoted string payloads must surface as unquoted literal sample hints,
      - named literalish directives (`sample|literal|example|stimulus`) must surface string payloads as unquoted literal sample hints,
      - both raw-string and structured-string semantic payload representations must preserve that literal hint behavior,
      - literalish sample hints may override:
        - regex atoms,
        - non-regex non-OR rule expansion,
        - branch-local OR alternatives,
      - branch-local literal overrides must preserve branch-success accounting,
      - non-literalish named directives must not override regex-driven or non-regex literal-driven sample generation.
    - dedicated shared semantic contract slice:
      - `rust/test_data/semantic_annotation/sc02_contract.json`
      - shared bootstrap/generated parity currently targets the generated-comparable named string forms (`@sample|@literal|@example|@stimulus`),
      - bare-string and single-quoted named-string literal-hint behavior remain covered by focused stimuli runtime contracts.
    - dedicated gate target:
      - `make -C rust sc02_contract_gate`
    - gate includes differential mismatch taxonomy parity checks over the SC-02 suite:
      - allowed mismatch categories are constrained to the differential taxonomy set,
      - category-count totals must match `mismatched_cases`,
      - SC-02 comparable corpus currently requires `mismatched_cases == 0`.
  - SC-03 typed directive routing + strictness policy contract:
    - directive names are resolved through typed registry entries (`semantic_directive_spec(...)`),
    - unknown directive behavior is policy-controlled (`ignore|warn|strict`),
    - strict warning promotion is selector-controlled (`PGEN_STRICT_SEMANTIC_WARNING_CODES`),
    - transform steering is name-aware (`transform` only),
    - raw literal hint steering is restricted to literalish directives (`sample|literal|example|stimulus`) in named mode across regex, non-regex, and branch-local stimuli use sites.
    - `stimulus` remains a legacy named-routing alias in stimuli generation; it is not a registry-listed typed directive in `semantic_directive_registry.rs`.
    - Tier-4 gate contract:
      - dedicated shared semantic contract slice:
        - `rust/test_data/semantic_annotation/sc03_contract.json`
      - dedicated gate target:
        - `make -C rust sc03_contract_gate`
      - gate includes differential mismatch taxonomy parity checks over the SC-03 suite:
        - allowed mismatch categories are constrained to the differential taxonomy set,
        - category-count totals must match `mismatched_cases`,
        - SC-03 comparable corpus currently requires `mismatched_cases == 0`.
  - `@branch_policy` is a typed steering directive used in parser/stimuli OR-branch selection:
    - `longest_match` (default),
    - `ordered`,
    - `priority_first`.
  - `@priority`, `@precedence` and `@associativity` (SC-05) break ties between a rule's alternatives. They do not group
    an operator chain; `@operator_levels` does. Measured on the interpreter 2026-12-22 (`ANNOTATION-CONTRACT.14`); the
    tie rule is the same in the code of both backends (`ast_based_generator.rs`, `parse_harness_interpreter.rs`):
    - **Payload.** `@priority` and `@precedence` take a number, which every alternative gets, or a list by alternative
      index, where a missing entry is 0. Any other payload, such as `{level: 5, associativity: "left"}`, is ignored with
      `W_SEM_INVALID_PRIORITY_PAYLOAD`.
    - **Which applies.** `@priority` replaces `@precedence`, in either order. Of two of the same directive, the last
      applies (read in the code: `effective_rule_branch_priorities`).
    - **The tie under `longest_match`.** The default policy takes the longer alternative. Between alternatives of
      equal length, the higher priority wins, and `@associativity` decides what is left:
      - `left` (the default) keeps the earlier alternative;
      - `right` takes the later one;
      - `nonassoc` (also `non_assoc`, `non-assoc` and `none`) refuses the text.
    - **The tie under `priority_first`.** Priority is compared before length: `@priority: [9, 1]` on
      `r := "x" | "xy"` takes `x` from `xy`, where `longest_match` takes `xy`.
    - **Other associativity payloads** are ignored with `W_SEM_INVALID_ASSOCIATIVITY_PAYLOAD`. Both warnings print
      only under `--trace` (`ENGINE-UNIVERSAL-SERVICES.190`).
  - `@operator_levels` (`ENGINE-UNIVERSAL-SERVICES.168`) groups the chain of a left-recursive operator rule by a table of
    levels, tightest first, each `left` or `right`.
    - Without it, a rule whose right operand is the rule itself (`expr := expr op expr | num`) groups from the right:
      `1-2-3` is `(1-(2-3))`, and `2*3+1` is `(2*(3+1))`.
    - With `["left: power", "left: star slash", "left: plus minus", …]` they are `((1-2)-3)` and `((2*3)+1)`.
    - A rule whose right operand is another rule (`e := e "-" num | num`) folds from the left without it.
    - `@associativity: right` and `@precedence: [9, 1]` on `e := e "-" e | num` leave `(1-(2-3))` as it is.
    - A table that leaves an alternative without a level refuses the grammar when it loads, with an error that names the
      rule and the alternative: exit 1 on the command line, `InterpretError::Load` from `interpret_parse`. Until
      2026-12-23 it was a panic, exit 101 (`ENGINE-UNIVERSAL-SERVICES.193`).
  - SC-06 branch weighting/selection Tier-4 contract:
    - branch-policy payload validation:
      - invalid payloads must emit `W_SEM_INVALID_BRANCH_POLICY_PAYLOAD`,
      - valid payloads (`longest_match|ordered|priority_first`) must not emit that diagnostic.
    - parser/stimuli runtime contracts:
      - parser codegen resolves effective branch policy from typed semantic directives,
      - stimuli branch-policy selection behavior is exercised for `ordered` and `priority_first`,
      - weighted-probability sampling remains deterministic under fixed seed and has explicit fallback behavior when probabilities are omitted.
    - dedicated shared semantic contract slice:
      - `rust/test_data/semantic_annotation/sc06_contract.json`
    - dedicated gate target:
      - `make -C rust sc06_contract_gate`
    - gate includes differential mismatch taxonomy parity checks over the SC-06 suite:
      - allowed mismatch categories are constrained to the differential taxonomy set,
      - category-count totals must match `mismatched_cases`,
      - SC-06 comparable corpus currently requires `mismatched_cases == 0`.
  - SC-07 recovery/sync Tier-4 contract:
    - typed recovery payload/coherence validator contracts:
      - invalid payloads must emit stable diagnostics:
        - `W_SEM_INVALID_RECOVER_PAYLOAD`
        - `W_SEM_INVALID_RECOVER_BUDGET_PAYLOAD`
        - `W_SEM_INVALID_RECOVER_PARSE_BUDGET_PAYLOAD`
        - `W_SEM_INVALID_RECOVER_GLOBAL_BUDGET_PAYLOAD`
        - `W_SEM_INVALID_SYNC_PAYLOAD`
        - `W_SEM_INVALID_PANIC_UNTIL_PAYLOAD`
      - coherence warnings remain mandatory when recovery steering is not effectively enabled:
        - `W_SEM_RECOVER_BUDGET_WITHOUT_RECOVER`
        - `W_SEM_RECOVER_PARSE_BUDGET_WITHOUT_RECOVER`
        - `W_SEM_RECOVER_GLOBAL_BUDGET_WITHOUT_RECOVER`
        - `W_SEM_RECOVERY_HINT_WITHOUT_RECOVER`
    - parser/stimuli runtime contracts:
      - parser codegen extracts typed recovery policies and emits runtime recovery hooks only when `@recover: true` is effectively enabled,
      - generated parser runtime exposes structured recovery telemetry contracts:
        - `recovery_events()`
        - `take_recovery_events()`
        - `recovery_event_count()`
        - `recovery_parse_count()`
        - `recovery_global_count()`
      - stimuli runtime recovery fallback prefers `@panic_until` markers over `@sync` markers and stays inactive without `@recover: true`,
      - recovery-focused stimuli modes (`recovery_biased`, `near_sync_negative`) are contract-tested for deterministic behavior.
    - dedicated shared semantic contract slice:
      - `rust/test_data/semantic_annotation/sc07_contract.json`
    - dedicated gate target:
      - `make -C rust sc07_contract_gate`
    - gate includes differential mismatch taxonomy parity checks over the SC-07 suite:
      - allowed mismatch categories are constrained to the differential taxonomy set,
      - category-count totals must match `mismatched_cases`,
      - SC-07 comparable corpus currently requires `mismatched_cases == 0`.
  - `@token_class/@charset/@pattern` token steering baseline:
    - directives are typed/validated by the annotation validator,
    - payload forms:
      - `@token_class`: known class of the ASCII character table (`digit`, `xdigit`, `word`, `alnum`, `lower`, `upper`, `printable`); since `ENGINE-UNIVERSAL-SERVICES.161` (2026-12-16) a name, a number or a truth value is no class, because how a language writes one is the language's to say,
      - `@charset`: character-class payload (for example `A-Za-z_` or `[0-9A-F]`),
      - `@pattern`: non-empty valid regex payload.
    - deterministic precedence:
      - when multiple token steering directives are present, effective regex policy is:
        - `@pattern` > `@charset` > `@token_class`.
    - parser runtime baseline:
      - regex atom matching uses effective steering regex selected by precedence above.
    - stimuli runtime baseline:
      - regex atom sample generation uses the same effective steering regex selected by precedence above.
    - grammar-aware coherence warning:
      - `W_SEM_TOKEN_STEERING_WITHOUT_REGEX_ATOM` when valid token steering directives are present but rule AST has no regex atom (steering remains inactive).
    - Tier-4 gate contract:
      - dedicated shared semantic contract slice:
        - `rust/test_data/semantic_annotation/sc04_contract.json`
      - dedicated gate target:
        - `make -C rust sc04_contract_gate`
      - gate includes differential mismatch taxonomy parity checks over the SC-04 suite:
        - allowed mismatch categories are constrained to the differential taxonomy set,
        - category-count totals must match `mismatched_cases`,
        - SC-04 comparable corpus currently requires `mismatched_cases == 0`.
  - `@coverage_target/@critical_path` contract baseline:
    - directives are typed/validated by the annotation validator,
    - payload forms:
      - `@coverage_target`: non-negative integer or boolean payload (`0/1/2/...`, `true/false`),
      - `@critical_path`: boolean payload,
    - coherence warning:
      - `W_SEM_CRITICAL_PATH_WITHOUT_COVERAGE_TARGET` when `@critical_path` is enabled while effective `@coverage_target` is missing or zero,
    - stimuli runtime baseline uses SC-10 hints to steer coverage exploration:
      - OR-branch guidance multipliers consider current rule SC-10 hints and SC-10 hints on referenced rules,
      - gap-report priority scoring adds semantic bonuses for SC-10-tagged rules/branches.
    - parser runtime instrumentation baseline consumes SC-10 hints in generated parsers:
      - successful parses on SC-10-targeted rules emit `CoverageTargetEvent` records,
      - OR rules tag selected branch index in emitted events,
      - parser exposes deterministic accessors and counters:
        - `coverage_target_events()`
        - `take_coverage_target_events()`
        - `coverage_target_event_count()`
        - `coverage_target_rule_hits()`
        - `coverage_target_branch_hits()`
      - instrumentation remains inactive when effective `@coverage_target` weight is zero.
    - Tier-4 gate contract:
      - dedicated shared semantic contract slice:
        - `rust/test_data/semantic_annotation/sc10_contract.json`
      - dedicated gate target:
        - `make -C rust sc10_contract_gate`
      - gate includes differential mismatch taxonomy parity checks over the SC-10 suite:
        - allowed mismatch categories are constrained to the differential taxonomy set,
        - category-count totals must match `mismatched_cases`,
        - SC-10 comparable corpus currently requires `mismatched_cases == 0`.
  - `@invalid_case/@negative` contract baseline:
    - directives are typed/validated by the annotation validator,
    - payload forms:
      - `@invalid_case`: boolean payload,
      - `@negative`: boolean payload,
    - payload diagnostics:
      - `W_SEM_INVALID_INVALID_CASE_PAYLOAD`,
      - `W_SEM_INVALID_NEGATIVE_PAYLOAD`,
    - coherence warning:
      - `W_SEM_NEGATIVE_WITHOUT_INVALID_CASE` when `@negative` is enabled while effective `@invalid_case` is missing/false.
    - parser runtime baseline:
      - generated parsers record expected-failure semantic events on rule failure when effective `@invalid_case` is enabled,
      - emitted event type:
        - `NegativeCaseEvent { rule_name, parse_start, failure_position, negative, error_kind }`
      - parser exposes deterministic accessors/counters:
        - `negative_case_events()`
        - `take_negative_case_events()`
        - `negative_case_event_count()`
        - `negative_case_rule_hits()`
    - stimuli runtime baseline:
      - when effective `@invalid_case` is enabled, entry samples are deterministically mutated toward invalid/near-invalid shape,
      - when effective `@negative` is also enabled, deterministic negative-case marker suffix is appended.
    - Tier-4 gate contract:
      - dedicated shared semantic contract slice:
        - `rust/test_data/semantic_annotation/sc11_contract.json`
      - dedicated gate target:
        - `make -C rust sc11_contract_gate`
      - gate includes differential mismatch taxonomy parity checks over the SC-11 suite:
        - allowed mismatch categories are constrained to the differential taxonomy set,
        - category-count totals must match `mismatched_cases`,
        - SC-11 comparable corpus currently requires `mismatched_cases == 0`.
  - `@seed_group/@deterministic_group` determinism partition baseline:
    - directives are typed/validated by the annotation validator,
    - payload forms:
      - `@seed_group`: non-empty label using `[A-Za-z0-9_.-]`,
      - `@deterministic_group`: boolean payload or group-label payload.
    - payload diagnostics:
      - `W_SEM_INVALID_SEED_GROUP_PAYLOAD`,
      - `W_SEM_INVALID_DETERMINISTIC_GROUP_PAYLOAD`,
    - coherence warning:
      - `W_SEM_SEED_GROUP_WITHOUT_DETERMINISTIC_GROUP` when `@seed_group` is present while effective `@deterministic_group` is missing/false.
    - parser runtime baseline:
      - for OR rules under `@branch_policy: ordered`, effective deterministic partition hints drive stable branch-evaluation offsets before first-success short-circuit,
      - generated parsers expose explicit runtime partition override modes for embedders:
        - `DeterministicPartitionRuntimeMode::AnnotationDriven`
        - `DeterministicPartitionRuntimeMode::ForceEnabled`
        - `DeterministicPartitionRuntimeMode::ForceDisabled`
      - generated parser API surface includes:
        - `deterministic_partition_runtime_mode()`
        - `set_deterministic_partition_runtime_mode(...)`
      - effective partition-enable decision for branch ordering and event emission is computed at runtime from `(annotation, runtime_mode)`:
        - `AnnotationDriven`: honor annotation payload,
        - `ForceEnabled`: enable partition behavior regardless of annotation,
        - `ForceDisabled`: disable partition behavior regardless of annotation,
      - partition offset is deterministic per rule group key and branch count (group-key hash modulo branch count),
      - group key selection:
        - explicit `@seed_group` label when present,
        - else explicit label embedded in `@deterministic_group`,
        - else fallback `rule.<rule_name>`,
      - parser emits typed partition telemetry for effective deterministic-group rules:
        - event type:
          - `DeterministicPartitionEvent { rule_name, parse_start, parse_end, group_key }`
        - accessors/counters:
          - `deterministic_partition_events()`
          - `take_deterministic_partition_events()`
          - `deterministic_partition_event_count()`
          - `deterministic_partition_rule_hits()`
    - stimuli runtime baseline:
      - when effective `@deterministic_group` is enabled and seed is configured, stimuli generation uses deterministic per-group seed partition routing,
      - group key selection:
        - explicit `@seed_group` label when present,
        - else explicit label embedded in `@deterministic_group`,
        - else fallback `rule.<entry_rule>`,
      - partition counters are maintained per group so sample streams are deterministic and interleaving-order independent across groups.
    - Tier-4 gate contract:
      - dedicated shared semantic contract slice:
        - `rust/test_data/semantic_annotation/sc12_contract.json`
      - dedicated gate target:
        - `make -C rust sc12_contract_gate`
      - gate includes differential mismatch taxonomy parity checks over the SC-12 suite:
        - allowed mismatch categories are constrained to the differential taxonomy set,
        - category-count totals must match `mismatched_cases`,
        - SC-12 comparable corpus currently requires `mismatched_cases == 0`.
  - `@recover/@sync/@panic_until` are typed/validated contract directives with executable parser runtime recovery baseline:
    - recovery triggers when OR branches all fail and effective `@recover` is truthy,
    - optional scoped recovery budgets are enforced when present:
      - `@recover_budget`: caps successful recoveries per rule per parse run (`0` disables recovery for that rule in the current parse),
      - `@recover_parse_budget`: caps total successful recoveries across all rules in the current parse (`0` disables recovery for that parse run),
      - `@recover_global_budget`: caps total successful recoveries across parser lifetime (`0` disables recovery for that parser instance),
    - parser scans from rule start for nearest configured marker token (`panic_until` preferred over `sync` on same position),
    - parser advances past selected marker (or to EOF fallback when no marker exists),
    - recovery success continues parse flow with recovered empty branch content,
    - if no forward progress is possible, parser still backtracks.
    - parser records structured typed recovery events for successful recoveries and exposes them via:
      - `recovery_events()`
      - `take_recovery_events()`
      - `recovery_event_count()`
      - `recovery_parse_count()`
      - `recovery_global_count()`
    - event marker kinds:
      - `PanicUntil`
      - `Sync`
      - `EofFallback`
  - Stimuli generation baseline for these directives:
    - when OR branch generation exhausts all alternatives and effective `@recover` is truthy,
    - generator emits deterministic marker fallback sample from recovery directives:
      - first non-empty `@panic_until` token, else first non-empty `@sync` token.
    - dedicated recovery-focused generation modes are available through stimuli config/CLI:
      - `baseline`: standard generation behavior (default),
      - `recovery_biased`: generates base sample then injects recovery marker context for recover-enabled entry rules,
      - `near_sync_negative`: emits near-sync negative-case samples by injecting deterministic invalid noise adjacent to selected recovery marker for recover-enabled entry rules.
  - `@constraint/@requires/@implies` contract baseline:
    - directives are typed/validated by the annotation validator,
    - parser runtime baseline is active when `@constraint` is present:
      - `@requires`: each reference must resolve to a non-empty capture value,
      - `@constraint`: relational expression is evaluated against captures/references,
      - `@implies`: antecedent truth implies consequent truth.
    - parser-side reference resolution supports positional (`$1`, `$2.field`) and named dotted paths (`lhs.id`), including `.len` suffix.
      - a segment that reaches a sub-rule whose result is a `->` template continues into that template by key (decided
        2026-12-22, `ENGINE-UNIVERSAL-SERVICES.196`). Until that leaf lands, the generated parser refuses such a path
        (`lhs.id` with `lhs := … -> {id: $2}`) as "unresolved reference" (measured). The interpreter enforces no
        relational directive until `ENGINE-UNIVERSAL-SERVICES.192`.
    - **shaped-structure resolution (SEMREF-SHAPED, 2026-05-18):** a semantic-directive (`@predicate`/`@emit_fact`/…) argument reference (`$name` / `$a.b`) on a rule **X** resolves against **the structure rule X produces**:
      - if X has a `->` return annotation that produces an object (`ParseContent::Shaped`, serialized as `"Json"`), `$name` is a key/path lookup into that **shaped** structure down to a scalar leaf (`String`→as-is, `Number`/`Bool`→string; absent key / non-object intermediate / `Null` / non-scalar leaf → unresolved). This is **shaped-only** for `->` rules — the rule's declared output is its semantic surface (the engine does not fall back to raw parse content for a `->` rule).
      - if X has no `->`, resolution is unchanged: the existing raw sub-rule-name descendant search over `Sequence`/`Quantified`/`Alternative`.
      - the behavior is keyed purely on the `ParseContent` variant (`Json` ⇒ object-producing `->`), so rules without a `->` are byte-identical to prior behavior. The capability is parser-agnostic (any grammar's `->`-object rule may have a content-`$ref` directive read its declared output; first consumer: the regex `\NN` PCRE2 disambiguation, `PGEN-RGX-0084`).
    - parser unresolved references or failed relational checks return generated contextual parse errors.
    - relational hints remain inactive when `@constraint` is missing (validator still emits `W_SEM_RELATIONAL_HINT_WITHOUT_CONSTRAINT`).
    - stimuli runtime baseline is active for root sequence synthesis when `@constraint` is present:
      - sequence generation retries until relational contract checks pass or attempt budget is exhausted,
      - `@requires`, `@constraint`, and `@implies` use the same evaluator contract surface as parser baseline,
      - stimuli reference support covers positional and named references (including dotted nested paths and optional `.len`),
      - nested path traversal in stimuli is resolved over:
        - structured capture values (for example JSON-like object payloads emitted by grammar rules),
        - non-structured object-like capture values parsed from `=/:` key-value pairs with wrapper-aware delimiter handling,
      - on retry exhaustion, stimuli emits structured diagnostics including relational/generation failure counts, ranked top violation reasons, and a `likely_unsatisfiable` signal,
      - dotted key materialization is supported for non-structured captures (for example `meta.id=AA` -> nested `meta.id` path resolution).
    - Tier-4 gate contract:
      - dedicated shared semantic contract slice:
        - `rust/test_data/semantic_annotation/sc09_contract.json`
      - dedicated gate target:
        - `make -C rust sc09_contract_gate`
      - gate includes differential mismatch taxonomy parity checks over the SC-09 suite:
        - allowed mismatch categories are constrained to the differential taxonomy set,
        - category-count totals must match `mismatched_cases`,
        - SC-09 comparable corpus currently requires `mismatched_cases == 0`.
  - `@profiles/@emit_fact/@open_scope/@close_scope/@predicate` contract baseline:
    - directives are typed/validated by the annotation validator,
    - `@profiles` payload form:
      - string-list payload naming one or more allowed grammar profiles,
    - generated parser baseline:
      - `@profiles` drives rule-level profile guards through the generated parser `grammar_profile` runtime setting,
      - disabled rules backtrack before entering normal rule parsing.
    - semantic runtime scaffold baseline:
      - `@open_scope`, `@close_scope`, and `@emit_fact` compile into effect directives over scoped semantic runtime state,
      - `@predicate` compiles into typed predicate directives with explicit phase/view defaults and object/scalar payload support,
      - compiled rule views remain split across pre predicates, post predicates, branch predicates, and effect directives,
      - branch-phase predicate scope is normative (`BRANCH-PREDICATE-LOCALITY.2`, 2026-07-06):
        - a `phase: branch` predicate written at RULE level gates every alternative of the rule's choice,
        - an INLINE `phase: branch` predicate written at the start of one alternative is branch-LOCAL — it gates only that alternative and is evaluated exactly once per candidate attempt,
        - this matches the semantic-annotation parser book's published contract; the pre-fix rule-wide flattening of inline branch predicates was an engine defect, pinned and re-anchored by the `parse_harness_semantic_gate` `sem_branch_gate` case.
    - Tier-4 gate contract:
      - dedicated shared semantic contract slice:
        - `rust/test_data/semantic_annotation/sc13_contract.json`
      - dedicated gate target:
        - `make -C rust sc13_contract_gate`
      - gate includes differential mismatch taxonomy parity checks over the SC-13 suite:
        - allowed mismatch categories are constrained to the differential taxonomy set,
        - category-count totals must match `mismatched_cases`,
        - SC-13 comparable corpus currently requires `mismatched_cases == 0`.

## Typed Annotation Validator Contract
Validator diagnostics are part of normative generation-time behavior.

These are all the codes the validator emits, read from the source on 2026-12-22: `rust/src/`, outside test modules,
11 return codes and 64 semantic codes. Each is stable, so renaming or removing one is a contract change named in
`CHANGES.md` (decided 2026-12-22, `ANNOTATION-CONTRACT.14`). Until then this list lacked one return code and 30
semantic codes that were already emitted, and it listed one retired code as stable.

- Return:
  - `E_RET_POS_OUT_OF_RANGE`
  - `E_RET_EMPTY_PROPERTY`
  - `E_RET_EMPTY_OBJECT_KEY`
  - `W_RET_UNPARSED`
  - `W_RET_LARGE_EXTRACTION_INDEX`
  - `W_RET_SPREAD_PASSTHROUGH`
  - `W_RET_RULE_NOT_FOUND`
  - `W_RET_BRANCH_INDEX_OOB`
  - `W_RET_BRANCH_NOT_SEQUENCE`
  - `W_RET_POS_RULE_BOUND`
  - `E_RET_WHOLE_MATCH_NOT_COMPOSABLE`
- Retired: `E_RET_POS_ZERO`. Since `REGEX-SELF-HOSTING.3a`, `$0` is the whole match, so no positional reference
  reaches index 0, and the code is never emitted.
- Semantic:
  - `W_SEM_MARKER_IN_RAW`
  - `W_SEM_NON_CANONICAL_TRANSFORM`
  - `E_SEM_EMPTY_COMPONENT`
  - `W_SEM_UNKNOWN_TARGET_TYPE`
  - `W_SEM_DEFAULT_TYPE_MISMATCH`
  - `W_SEM_INVALID_BRANCH_POLICY_PAYLOAD`
  - `W_SEM_INVALID_RECOVER_PAYLOAD`
  - `W_SEM_INVALID_RECOVER_BUDGET_PAYLOAD`
  - `W_SEM_INVALID_RECOVER_PARSE_BUDGET_PAYLOAD`
  - `W_SEM_INVALID_RECOVER_GLOBAL_BUDGET_PAYLOAD`
  - `W_SEM_INVALID_CONSTRAINT_PAYLOAD`
  - `W_SEM_INVALID_REQUIRES_PAYLOAD`
  - `W_SEM_INVALID_IMPLIES_PAYLOAD`
  - `W_SEM_INVALID_COVERAGE_TARGET_PAYLOAD`
  - `W_SEM_INVALID_CRITICAL_PATH_PAYLOAD`
  - `W_SEM_INVALID_INVALID_CASE_PAYLOAD`
  - `W_SEM_INVALID_NEGATIVE_PAYLOAD`
  - `W_SEM_INVALID_SEED_GROUP_PAYLOAD`
  - `W_SEM_INVALID_DETERMINISTIC_GROUP_PAYLOAD`
  - `W_SEM_INVALID_TOKEN_CLASS_PAYLOAD`
  - `W_SEM_INVALID_CHARSET_PAYLOAD`
  - `W_SEM_INVALID_PATTERN_PAYLOAD`
  - `W_SEM_INVALID_SYNC_PAYLOAD`
  - `W_SEM_INVALID_PANIC_UNTIL_PAYLOAD`
  - `W_SEM_CRITICAL_PATH_WITHOUT_COVERAGE_TARGET`
  - `W_SEM_NEGATIVE_WITHOUT_INVALID_CASE`
  - `W_SEM_SEED_GROUP_WITHOUT_DETERMINISTIC_GROUP`
  - `W_SEM_TOKEN_STEERING_PRECEDENCE`
  - `W_SEM_TOKEN_STEERING_WITHOUT_REGEX_ATOM`
  - `W_SEM_RECOVER_BUDGET_WITHOUT_RECOVER`
  - `W_SEM_RECOVER_PARSE_BUDGET_WITHOUT_RECOVER`
  - `W_SEM_RECOVER_GLOBAL_BUDGET_WITHOUT_RECOVER`
  - `W_SEM_RECOVERY_HINT_WITHOUT_RECOVER`
  - `W_SEM_RELATIONAL_HINT_WITHOUT_CONSTRAINT`
  - `W_SEM_DIRECTIVE_OVERRIDDEN`
  - `W_SEM_INVALID_ASSOCIATIVITY_PAYLOAD`
  - `W_SEM_INVALID_CHARACTER_SPELLINGS_PAYLOAD`
  - `W_SEM_INVALID_CLOSE_SCOPE_PAYLOAD`
  - `W_SEM_INVALID_COMMENTS_PAYLOAD`
  - `W_SEM_INVALID_DEFAULT_PROFILE_PAYLOAD`
  - `W_SEM_INVALID_EMIT_FACT_PAYLOAD`
  - `W_SEM_INVALID_ENUM_PAYLOAD`
  - `W_SEM_INVALID_GEN_EMIT_FACT_PAYLOAD`
  - `W_SEM_INVALID_GEN_PREDICATE_PAYLOAD`
  - `W_SEM_INVALID_GLUED_PAYLOAD`
  - `W_SEM_INVALID_LEN_PAYLOAD`
  - `W_SEM_INVALID_OPEN_SCOPE_PAYLOAD`
  - `W_SEM_INVALID_PREDICATE_PAYLOAD`
  - `W_SEM_INVALID_PRIORITY_PAYLOAD`
  - `W_SEM_INVALID_PROFILE_ALIAS_PAYLOAD`
  - `W_SEM_INVALID_PROFILE_INCLUDES_PAYLOAD`
  - `W_SEM_INVALID_PROFILES_PAYLOAD`
  - `W_SEM_INVALID_QUANTIFIED_SEPARATOR_PAYLOAD`
  - `W_SEM_INVALID_RANGE_PAYLOAD`
  - `W_SEM_INVALID_REFUSAL_PAYLOAD`
  - `W_SEM_INVALID_REGEX_PAYLOAD`
  - `W_SEM_INVALID_SOURCE_ENCODING_PAYLOAD`
  - `W_SEM_INVALID_TREE_MEASURE_PAYLOAD`
  - `W_SEM_INVALID_WHITESPACE_CHARACTERS_PAYLOAD`
  - `W_SEM_INVALID_WHITESPACE_SENSITIVE_PAYLOAD`
  - `W_SEM_INVALID_WITNESS_PAYLOAD`
  - `W_SEM_PRIORITY_PRECEDENCE_CONFLICT`
  - `W_SEM_UNKNOWN_DIRECTIVE`
  - `W_SEM_UNSATISFIABLE_VALUE_DOMAIN`

When a diagnostic is shown (since 2026-12-23, `ENGINE-UNIVERSAL-SERVICES.190`; measured on the debug `ast_pipeline`
`9a9fe8f7e137` with `r := "a" "b" -> $0::1`, whose diagnostic is the error `E_RET_WHOLE_MATCH_NOT_COMPOSABLE`):

- Every error-class diagnostic is printed on standard error, in every mode, with its code, its rule and the number of
  the rule's annotation, counted from 1, then the annotation's text. A diagnostic with no annotation number says only
  the rule (`error[CODE]: rule 'R': message`):

  ```text
  error[E_RET_WHOLE_MATCH_NOT_COMPOSABLE]: rule 'r', annotation 1: Cannot apply extraction ('::') to the whole-match `$0`/`$text`: it is a flat string with no elements to index. Use `$1`..`$N` to compose on a captured child.
    -> $0::1
  ```

- Outside strict mode, that is with neither `CI` nor `PGEN_STRICT_ANNOTATION_VALIDATION` set true, generation goes on
  after the lines: the grammar above generates with exit 0.
- In strict mode, generation fails with exit 1 after the lines: "Annotation validation failed: 1 error(s), 0
  warning(s); each error is printed above. …".
- Warnings are printed only under `--trace`: the ten shipped grammars print 5,268 of them and no error (measured
  2026-12-22 and 2026-12-23).
- Until 2026-12-23 an error was silent outside strict mode, and strict mode printed only the counts; the code and the
  rule were in the trace alone.

Strict mode behavior:
- Strict mode warning promotion is policy-controlled, not blanket:
  - `PGEN_STRICT_SEMANTIC_WARNING_CODES=<comma-separated-codes|all|none>`
  - `all` (or `*`) promotes all semantic warning-class diagnostics to errors,
  - `none` disables strict warning promotions while keeping strict mode enabled for existing error-class checks.
- Strict default profile (when strict mode is enabled and no explicit warning policy is provided):
  - `W_SEM_INVALID_COVERAGE_TARGET_PAYLOAD`
  - `W_SEM_INVALID_CRITICAL_PATH_PAYLOAD`
- CI/fixed-point paths are expected to run with strict validation enabled.

Source contract reference:
- `rust/src/ast_pipeline/annotation_validator.rs`

## Executable Conformance
Normative contract checks are executable, not only documented:

- Bootstrap return contract suite:
  - `rust/test_data/return_annotation/builtin_contract.json`
- Bootstrap semantic contract suite:
  - `rust/test_data/semantic_annotation/builtin_contract.json`
- Shared bootstrap/generated return contract suite:
  - `rust/test_data/return_annotation/normative_shared_contract.json`
- Shared bootstrap/generated semantic contract suite:
  - `rust/test_data/semantic_annotation/normative_shared_contract.json`
- SC-03 shared semantic contract suite:
  - `rust/test_data/semantic_annotation/sc03_contract.json`
- SC-05 shared semantic contract suite:
  - `rust/test_data/semantic_annotation/sc05_contract.json`
- SC-08 shared semantic contract suite:
  - `rust/test_data/semantic_annotation/sc08_contract.json`
- SC-06 shared semantic contract suite:
  - `rust/test_data/semantic_annotation/sc06_contract.json`
- SC-07 shared semantic contract suite:
  - `rust/test_data/semantic_annotation/sc07_contract.json`
- SC-09 shared semantic contract suite:
  - `rust/test_data/semantic_annotation/sc09_contract.json`
- SC-10 shared semantic contract suite:
  - `rust/test_data/semantic_annotation/sc10_contract.json`
- SC-11 shared semantic contract suite:
  - `rust/test_data/semantic_annotation/sc11_contract.json`
- SC-12 shared semantic contract suite:
  - `rust/test_data/semantic_annotation/sc12_contract.json`
- SC-13 shared semantic contract suite:
  - `rust/test_data/semantic_annotation/sc13_contract.json`
- SC-04 shared semantic contract suite:
  - `rust/test_data/semantic_annotation/sc04_contract.json`
- Semantic leverage usage suite:
  - parser/stimuli unit tests prefixed `semantic_usage_`
- Gate target:
  - `make -C rust annotation_contract_gate`
  - `make -C rust annotation_shared_contract_gate`
  - `make -C rust annotation_robustness_gate`
  - `make -C rust sc01_contract_gate`
  - `make -C rust sc02_contract_gate`
  - `make -C rust sc13_contract_gate`
  - `make -C rust sc08_contract_gate`
  - `make -C rust sc05_contract_gate`
  - `make -C rust sc12_contract_gate`
  - `make -C rust sc11_contract_gate`
  - `make -C rust sc10_contract_gate`
  - `make -C rust sc09_contract_gate`
  - `make -C rust sc07_contract_gate`
  - `make -C rust sc06_contract_gate`
  - `make -C rust sc03_contract_gate`
  - `make -C rust sc04_contract_gate`
  - `make -C rust semantic_usage_gate`
  - `make -C rust semantic_runtime_contract_gate`
  - `make -C rust semantic_ast_roundtrip_gate`
  - `make -C rust semantic_full_contract_gate`
  - `make -C rust return_runtime_semantics_gate`
  - `make -C rust return_ast_roundtrip_gate`
  - `make -C rust return_full_contract_gate`
  - `make -C rust annotation_stimuli_quality_gate`

The gate runs:
- typed validator unit coverage
- bootstrap return contract suite
- bootstrap semantic contract suite
- shared return contract suite (bootstrap + generated)
- shared semantic contract suite (bootstrap + generated)
- SC-01 semantic contract slice + differential taxonomy parity check
- SC-02 semantic contract slice + differential taxonomy parity check
- SC-06 semantic contract slice + differential taxonomy parity check
- SC-05 semantic contract slice + differential taxonomy parity check
- SC-08 semantic contract slice + differential taxonomy parity check
- SC-09 semantic contract slice + differential taxonomy parity check
- SC-10 semantic contract slice + differential taxonomy parity check
- SC-11 semantic contract slice + differential taxonomy parity check
- SC-12 semantic contract slice + differential taxonomy parity check
- SC-13 semantic contract slice + differential taxonomy parity check
- SC-07 semantic contract slice + differential taxonomy parity check
- SC-03 semantic contract slice + differential taxonomy parity check
- SC-04 semantic contract slice + differential taxonomy parity check
- semantic leverage unit contract suite (parser + stimuli)
- aggregate semantic contract verification:
  - runtime/typed-AST contract checks,
  - shared-suite round-trip verification,
  - comparable-only semantic differential regression verification
- aggregate return contract verification:
  - typed return runtime/transform contract checks,
  - return AST round-trip verification,
  - comparable-only return differential parity verification
- advanced annotation robustness verification for generated return/semantic parser-backed suites
- strict closed-loop stimuli quality verification (return + semantic):
  - baseline parseability/coverage/gap snapshot,
  - gap-priority generation with merged-coverage monotonicity checks,
  - target-driven generation summary integrity checks,
  - final gap no-regression assertions.

## Maintenance Rules
When annotation behavior changes intentionally:

1. Update code first.
2. Update corresponding built-in EBNF (`grammars/builtin_*.ebnf`) when bootstrap behavior changed.
3. Update this normative spec.
4. Update contract suites under `rust/test_data/*/builtin_contract.json` and `rust/test_data/*/normative_shared_contract.json`.
5. Keep generated artifacts under `generated/` out of manual edits (they are regenerated from EBNF).
