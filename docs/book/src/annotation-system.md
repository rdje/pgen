# Annotation System

Annotations are one of the defining differences between PGEN and a simpler grammar-to-parser tool.

> **Which text decides.** `docs/reference/PGEN_ANNOTATION_NORMATIVE_SPEC.md` is the normative contract for return
> and semantic annotations (decided 2026-12-22, `ANNOTATION-CONTRACT.1`). This page explains it, and so do:
> - the return_annotation and semantic_annotation parser books;
> - the EBNF book's chapters on annotations;
> - `docs/RETURN_ANNOTATIONS_REFERENCE.md`;
> - `PGEN_USER_GUIDE.md`.
>
> Where any of them differs from the specification, the specification decides.
>
> On 2026-12-22 the specification's section *The Shape of a Rule's Result* answered the 12 points where these texts
> disagreed (`ANNOTATION-CONTRACT.2` to `.13`), each measured on both backends. The points are the default return, the
> reach of a trailing `->`, a sequence ending in a group, `*` on a repetition, extraction indices, a raw child inside
> JSON, the default choice, layout and spans, left-recursion elimination, a bare identifier, the store directives and
> `@fact_kind`. The passages of this page and the others that contradict an answer are being corrected, one point at a
> time.
>
> On 2026-12-22 GRAMORPH, which generates grammars for PGEN, found 24 points where these documents disagree or say
> nothing (12 that block an automatic emitter). Leaves `ANNOTATION-CONTRACT.2` to `.14` answer each one in the
> specification, by what both backends do on a minimal grammar.

## Two Annotation Families

### Return annotations

Return annotations shape the AST that generated parsers return. They are the normative way to control parse-result structure instead of treating the generated tree as fixed.

### Semantic annotations

Semantic annotations steer parser-generation behavior and related transformation/runtime choices in the Rust AST pipeline.

They also now have a stricter same-line scanner contract. Inline rule-body annotations consume only their own payload:

- quoted payloads,
- balanced structured payloads such as `{...}`, `[...]`, or `(...)`,
- or a scalar token payload.

They do not get to swallow the rest of the rule body. That matters because branch-local hints like `@sample: "..." alpha | beta` are only useful if `alpha | beta` still survives as real branch syntax after tokenization.

That steering now includes more than regex-target tweaks. Literalish directives such as `@sample`, `@literal`, `@example`, and legacy `@stimulus` can now be used as parser-proven stimuli seeds for:

- regex atoms,
- non-regex non-OR rule expansions,
- and inline branch-local OR alternatives.

PGEN also now has a narrower replay-only variant: `@probe_sample`.

- `@sample` is the ordinary always-on literalish steering tool.
- `@probe_sample` is for target-drive replay.
- `@probe_sample` only short-circuits when that rule is the active generation entry, so it can help probe broad dependency rules without collapsing ordinary top-level generation transitively.

That widened the annotation system from "token-shape nudges" into a real narrow branch-steering surface for coverage-guided replay, while still keeping the project rule that sample hints must be justified by parser-backed evidence rather than sprayed across a grammar blindly.

#### Grammar-level layout policy: `@whitespace_sensitive` (WS-DIRECTIVE)

By default a generated parser is whitespace-INSENSITIVE — it auto-skips layout (white space, and the comments that the grammar declares with [`@comments`](#grammar-level-comments-comments-engine-universal-services161)) before terminals and regex tokens and consumes trailing layout. A whitespace-sensitive language (regex is the canonical case: a space is a literal atom) declares its policy **in the grammar** with the grammar-level `@whitespace_sensitive: true` directive, or granularly with `{ terminals: …, regex_tokens: …, trailing: … }` (`grammars/systemverilog_preprocessor.ebnf` declares `{ regex_tokens: true }`). The directive is compile-time only (the policy is burned into the emitted parser; the parse-harness interpreter derives its layout policy from the same compiled declaration), conflicting duplicate declarations are hard errors, and malformed payloads are linted (`W_SEM_INVALID_WHITESPACE_SENSITIVE_PAYLOAD`) and rejected at generation. This replaced the historical engine-internal gate that keyed layout on the grammar's *file name* — any grammar, including a scratch/probe grammar, can now be whitespace-sensitive. Grammar-author reference: the ebnf parser book's *Semantic Annotations* chapter (Layout policy section); proof cases: the structural combinator suite's three `layout_*` cases.

#### Grammar-level white space: `@whitespace_characters` (`ENGINE-UNIVERSAL-SERVICES.129`)

Which characters separate tokens is the language's to say, and the standards disagree. IEEE 1800 §5.3 lists "spaces, tabs,
newlines, and formfeeds". IEEE 1076 §15.3 lists the space, the no-break space, the format effectors (the horizontal and the
vertical tabulation, the carriage return, the line feed, the form feed) and the end of a line. RFC 8259 lists four characters and
no form feed. Until this directive the layout skipper of every generated parser took the same four: a space, a horizontal tab,
a line feed and a carriage return. A SystemVerilog source with a form feed between two tokens was refused, and so was a VHDL
source with a vertical tab (ledger `SV-0139`, `VHDL-0008`).

A grammar now declares its white space, once, as its standard's sentence reads:

```text
@whitespace_characters: ["space", "horizontal_tab", "line_feed", "carriage_return", "form_feed"]
```

- **The payload is the complete set, by name.** The names are a closed vocabulary: `space`, `horizontal_tab`, `line_feed`,
  `carriage_return`, `vertical_tab`, `form_feed`, `no_break_space`. A name outside it, a name given twice, or a payload that
  is not a list refuses generation. A grammar file holds no invisible byte.
- **The set holds the engine's four.** A comment that a grammar declares without a closing text ends at a line feed or a carriage
  return, and the form that must not cross a line takes a space and a tab. A set without one of the four is refused, not half
  honoured.
- **A grammar that declares nothing keeps the four**, and its generated parser is byte-identical to the one before the
  directive existed.
- **A character of several bytes is matched whole.** The no-break space is two bytes in UTF-8; the skipper never takes its
  first byte alone.
- **One definition, two readers.** The generated parser's skipper is written from the declaration, and the parse-harness
  interpreter reads the same compiled value, so the two cannot drift.
- **What it does not change.** `@whitespace_sensitive` still decides *where* layout is skipped; this directive decides *what*
  layout is. A white-space-sensitive grammar that reads its own layout in its rules names the characters there.

#### Grammar-level comments: `@comments` (`ENGINE-UNIVERSAL-SERVICES.161`)

What a comment looks like is the language's to say as well. RFC 8259 has none, IEEE 1076 opens one with `--`, IEEE 1800 with `//`
and `/*`, an EBNF file with `#`. **The engine knows no comment mark.** A grammar declares its comments once, and the parser skips
them between two tokens, as it skips white space:

```text
@comments: [ { open: "//" }, { open: "/*", close: "*/" } ]
```

- **Each form has the text that opens a comment.** With `close`, the comment runs to that text. Without it, to the end of the line.
- **A grammar that declares nothing has no comments.** Its parser skips white space only, and refuses `[1, // two` where the
  language has no such thing. JSON is the example: the standard has no comment, and `grammars/json.ebnf` declares none.
- **A comment that never closes is no comment.** The parser stops in front of it, so a file that ends inside one is refused.
- **Two openings that begin alike** are read longest first, whatever their order in the list.
- **A token may share its first characters with a comment.** Where a comment's opening stands and a rule asks for a token, the
  token takes the bytes only if it reads the **whole opening**; a shorter token is only the beginning of the comment, and the
  comment is skipped. A literal `//` takes the opening `//`; a literal `/` does not take `/*` or `//`; a pattern takes the
  opening when its match is at least as long. So a language reads its longest lexical element: in `a /* x */ / b` the
  division is the second `/`. Measured on 2026-12-18 (leaf `ENGINE-UNIVERSAL-SERVICES.165`), on `rtl_const_expr`, in the
  emitted parser and in the interpreter:

  | Text | Before `.165` | Since |
  | --- | --- | --- |
  | `1 /* c */ + 2` | accepted | accepted |
  | `1 /* c */ / 2` | refused, at the comment | accepted |
  | `1 // c`, then `/ 2` on the next line | refused, at the comment | accepted |

  VHDL's `constant k : integer := 4 /* x */ / 2;` moved the same way. Until `.165` the test was "the two share their first
  character", and a comment in front of `/` was not skipped.
- **One definition, two readers.** The emitted parser holds the declared table, and the parse-harness interpreter compiles the same
  one from the same line.
- **A wrong payload stops generation**: an unknown key, an empty text, a text with white space, an opening given twice, or two
  different declarations in one grammar.

Until regex `1.1.121`'s release the engine skipped `#`, `//` and `/* */` in every language unless the grammar used the mark for
something else. A JSON parser therefore accepted comments that no line of its grammar mentions. The grammar file is the only
definition of a language, so the three marks left the engine and each grammar says what its standard says.

#### How a language writes one character: `@character_spellings` (`ENGINE-UNIVERSAL-SERVICES.161`)

`\n`, `\x41` and `\cA` each stand for one character, and which spelling stands for which is again the language's to say. The predicate
[`value_compare_codepoint`](semantic-store.md#comparing-by-code-point-value_compare_codepoint) compares two characters by code
point, for instance the ends of the range in `[a-z]`. A character that stands for itself needs no declaration. Every other
spelling is read from the grammar's table:

```text
@character_spellings: [
  { open: "\\x{", close: "}", base: 16, blanks: true },
  { open: "\\x", base: 16, most: 2 },
  { open: "\\n", value: 10 },
  { open: "\\c", first: " ", last: "~", upper: true, xor: 64 },
  { open: "\\" }
]
```

| Form | Reads | Example |
| --- | --- | --- |
| `{ open, value }` | the opening text alone; `value` is the code point | `\n` is 10 |
| `{ open, base, lead, close, most, blanks }` | digits of `base`, after the text `lead` and before the text `close`, at most `most` of them, with spaces and tabs around them if `blanks` is true; only `base` is required | `\x{ 41 }` is 65 |
| `{ open, first, last, upper, and, xor }` | one character, from `first` to `last`; its code point is taken in upper case if `upper` is true, then masked by `and`, then inverted by `xor`; all optional | `\cA` is 1, `\-` is 45 |

The forms with the longest opening that a text begins with decide it, in the order of the list: `\x{…}` is read by the first line
above or names no character, never by the second. A text that names no character makes the comparison *inapplicable*, as before.
A grammar without the directive compares plain characters only. The regex grammar declares PCRE2's table.

#### How a file of the language is encoded: `@source_encoding` (`JSON-RFC8259.6`)

The reader of source files tries several encodings, because hardware sources come in several: UTF-8, with or without a byte order
mark, UTF-16 with one, and ISO 8859-1 for bytes that are none of these. A language whose standard settles the question says so:

```text
@source_encoding: ["utf_8"]
```

| Name | The step of the reader |
| --- | --- |
| `utf_8` | the bytes are UTF-8; every language has this step, and the list has to name it |
| `utf_8_bom` | a UTF-8 byte order mark in front is taken away |
| `utf_16` | a file that begins with a UTF-16 byte order mark is transcoded |
| `iso_8859_1` | bytes that are no UTF-8 are read one by one |

- **A step that the list leaves out is not tried.** Bytes that are no UTF-8 are then refused before the parse, with the place of the
  first one, and a byte order mark stays a character of the text, for the grammar to accept or refuse. JSON does both: RFC 8259 asks for
  UTF-8 and has no byte order mark in its grammar.
- **A grammar without the directive has all four**, as before.
- **It speaks of files.** A program that hands the parser a string has decoded it already.
- **One definition, every reader of a file.** `parseability_probe`, `generated_parse_probe` and `ast_pipeline`'s readers
  (`--interpret-parse` among them) ask the same compiled value. The library's string entry points decode nothing: the
  interpreter reads the string it is given, and since 2026-12-21 (`ENGINE-UNIVERSAL-SERVICES.185`) the parse harness
  reads the file it writes for its probe back exactly. So `"\u{feff}a"` is the mark and then `a` to both backends, and a
  grammar `document := "a"` refuses it on both; the file readers strip that leading mark, as the table says.
- **A wrong payload stops generation**: an unknown name, a list without `utf_8`, or two different declarations in one grammar.

#### Rule-level adjacency: `@glued` (GLUED-DIRECTIVE, `ENGINE-UNIVERSAL-SERVICES.103`)

A whitespace-INSENSITIVE grammar cannot say "no layout between these two tokens": the engine skips
layout before every terminal it tries, and a return template cannot slice a regex's capture groups, so
a lexical adjacency rule such as IEEE 1800-2017 Annex A footnote 44 — *the unsigned number or
fixed-point number in `time_literal` shall not be followed by white_space* — had exactly two spellings
before `1.0.226`: fold the number and the unit into one opaque regex (and change every time literal's
typed node), or accept `1 ns` as a time literal (and lose the identifier `s` in `#1 s = 0;` and
`##1 s`). The rule-level `@glued: true` directive is the third: the rule's **regex terminals accept
no leading layout** — neither white space nor a comment — so each atom must begin at the byte the
previous element ended on. `time_literal := number time_unit_glued` with `@glued: true` on
`time_unit_glued := /s\b/ | /ms\b/ | …` reads `1ns` and refuses `1 ns`, while the `` `timescale ``
directive keeps its layout-skipping `time_unit` (the LRM allows `1 ns / 1 ps` there). The payload
is a bare boolean; duplicates with the same value are allowed, conflicting values refuse generation.
The decision is read in the ONE shared layout function (`regex_atom_skips_leading_layout`) that
every codegen path and the parse-harness interpreter query, so generated parser and interpreter
cannot drift. A glued rule may spell only regex terminals and rule references: a literal terminal
takes the layout skip unconditionally, so codegen refuses the grammar rather than half-honour the
directive.

#### Grammar-level default dialect profile: `@default_profile` (DEFAULT-PROFILE)

A grammar that gates rules by dialect profile (`@profiles`) can declare what an **unspecified** requested profile resolves to, with the grammar-level `@default_profile: <name>` directive. `grammars/regex.ebnf` declares `@default_profile: pcre2`, making regex PCRE2-faithful by default: the `@profiles: ["relaxed"]`-gated constructs (`\u`, …) are excluded unless the `relaxed` profile is requested explicitly. The declared default is carried by the artifact itself — the generated parser embeds a `DEFAULT_GRAMMAR_PROFILE` constant, its constructor starts on it, and `set_grammar_profile(None)` *restores* it rather than falling back to a permissive unset state — and the generation-side profile filter and the parse-harness interpreter resolve from the same compiled declaration. The certificate does too: `--report-certificate-coverage` with no `--grammar-profile` is asked under the declared default, proofs included, so it gives the answer of the run that names that profile (`ENGINE-UNIVERSAL-SERVICES.132`, 2026-11-23). An explicit requested profile always wins; without the directive, an unspecified profile keeps today's permissive guard (all rules active). Conflicting duplicates and malformed payloads are hard errors, linted early as `W_SEM_INVALID_DEFAULT_PROFILE_PAYLOAD`. This replaced the historical engine-internal gates that keyed the regex→`pcre2` default on the grammar's *name* — any grammar can now declare its own default. Grammar-author reference: the ebnf parser book's *Semantic Annotations* chapter (Default profile section); proof cases: the structural combinator suite's `profile_unspecified_permissive` / `profile_default_gate` pair.

#### Grammar-level profile request aliases: `@profile_alias` (PROFILE-ALIAS)

A profiled grammar can also declare which request **spellings** resolve to its canonical profile names, with the grammar-level `@profile_alias: { "<spelling>": <canonical>, … }` map directive. `grammars/systemverilog.ebnf` declares `2017`/`ieee1800-2017`/`ieee_1800_2017` → `sv_2017` (plus the `2023` and `1364-2005` groups), which is why `--profile 2017` works everywhere. Multiple declarations **merge** (an alias table is naturally written in groups); re-declaring a spelling with a different target is a hard error. Every alias target must be a profile the grammar actually declares (the union of its `@profiles` lists and its `@default_profile`), and a spelling may not shadow a canonical name — so typos and alias-chains are compile errors, linted early as `W_SEM_INVALID_PROFILE_ALIAS_PAYLOAD`. The map is carried by the artifact itself — the generated parser embeds a sorted `GRAMMAR_PROFILE_ALIASES` constant and resolves spellings case-insensitively inside `set_grammar_profile` — and the registry's profile oracle, the generation-side profile filter, and the parse-harness interpreter resolve from the same compiled declaration. A spelling that resolves to no declared profile is never coerced to one. Since 2026-12-18 (`ENGINE-UNIVERSAL-SERVICES.171`) the two command-line tools refuse it by name: `ast_pipeline grammars/json.ebnf … --grammar-profile nosuch`, in every mode that reads a profile (the generator, the certificate, the lint, `--interpret-parse`), stops with *"Grammar 'json': profile 'nosuch' is not declared by this grammar, which declares rfc_4627, rfc_8259"* (exit code 2 since `ENGINE-UNIVERSAL-SERVICES.176`; a rejected text exits 1), and `parseability_probe … --profile nosuch` exits 2 with the embedding API's `E_UNSUPPORTED_PROFILE`. A grammar that declares no profile filters nothing, so any name passes there. Since 2026-12-21 (`ENGINE-UNIVERSAL-SERVICES.176`) the library refuses it too, before any reading: the interpreter (`interpret_parse` and the gen-AST entry points) returns `InterpretError::UnknownProfile { requested, declared }`, and the parse harness (`compile_and_parse`, `compile_and_drive`) returns `HarnessError::UnknownProfile` with the same two fields. The generated parser's own `set_grammar_profile` still takes an undeclared spelling as given: it matches no `@profiles` list, every rule under a profile is dropped, and the text reads as refused. A caller of a generated parser names a profile from its `GRAMMAR_PROFILES`, or asks `GrammarFamily::profile`, which refuses with `E_UNSUPPORTED_PROFILE`. This replaced the historical engine alias tables (a `"systemverilog"`-name-gated match in the parser registry and a global spelling table on the generation side) — any grammar can now declare its own request spellings. Grammar-author reference: the ebnf parser book's *Semantic Annotations* chapter (Profile aliases section); proof cases: the structural combinator suite's `profile_alias_resolves` / `profile_alias_unknown_passthrough` pair.

#### One profile that accepts everything another accepts: `@profile_includes` (`ENGINE-UNIVERSAL-SERVICES.149`)

A grammar often has a strict profile and a wide one, and promises that **the wide profile refuses nothing the strict one accepts**. Rule by rule that promise is easy to break: the moment the strict profile learns to read a construct better, and the wide one keeps its older reading of the same text, some text is accepted by the strict profile alone. The grammar-level directive states the promise, and the engine keeps it:

```ebnf
@profile_includes: { relaxed: pcre2 }
```

Read it as "`relaxed` includes `pcre2`". A text is read under the profile that was asked for. If that reading accepts, its tree is the answer and nothing else happens. If it refuses, the text is read **once more** under the included profile, by a new parser, and an accepting second reading is the answer, with that profile's tree. If both refuse, the caller gets the first refusal, the one of the profile it asked for.

What follows from that, and is worth knowing before you use it:

- **A tree that the wide profile already returned never changes.** The second reading runs only where there was no tree.
- **The whole text is read again, never a part of it.** A text that needs the wide reading in one place and the strict one in another is refused by both, and stays refused: `[\N{U+41}-A][\N{U+7F}-~]` under the regex grammar's `relaxed` is such a text, and no PCRE2 library compiles it either.
- **An accepted text costs nothing more; a refused one costs two readings.** A profile that includes no other, the strict one among them, is never read twice.
- **It goes one way and one step.** `strict` does not gain what `wide` accepts, and a chain (`a` includes `b`, `b` includes `c`) is a generation error.

The directive is data in the generated parser: the generator writes one line for a grammar that declares it and no byte for one that does not. The hosts act on it: the parser registry and the embedding API, which build a parser for each parse, and the parse-harness interpreter. Code that constructs a generated parser itself gets one reading per parser, as before, and can ask for the second with `ast_pipeline::read_with_profile_inclusion`. The first grammar to declare it is `grammars/regex.ebnf`, with regex release `1.1.118`, which closed ledger `REGEX-0157` by it: `relaxed` refused `[\N{U+41}-Z]`, which the default profile and PCRE2 accept. The two isolating cases of the structural combinator suite are `profile_includes_reads_again` and `profile_includes_one_way`.

#### A bound on how long a construct can be: `@tree_measure` (`ENGINE-UNIVERSAL-SERVICES.154`)

Some languages limit the **length of what a construct can stand for**. A regular expression's lookbehind is the well-known case: PCRE2 refuses `(?<=a*)b`, because the text a lookbehind looks back over must have a longest length. The length goes through references, and these may point anywhere: in `(a*)(?<=\1)b` the lookbehind is as long as group 1, and the group may as well stand after it. No rule can say that, and no fact can: it is a value computed over the finished tree.

A grammar says it with a table. Each row names the nodes it fits by the values of their fields, the first row that fits counts, and the row says how long such a node is. Here is a whole small language. `a` is one letter, `(…)` a group with a number, `#1` the first group again, and `<…>` a bracket that may stand for at most 6 letters, or 3 where one of its alternatives varies:

```ebnf
@entry: true
@tree_measure: {
  name: width, at: body, otherwise: 1,
  longest: 6, longest_if_varies: 3, alternatives_read: 20,
  numbered_by: grp,
  rows: [
    { when: { kind: times }, repeat: of, least: least, most: most },
    { when: { kind: group }, alternatives: body, target: true },
    { when: { kind: bounded }, alternatives: body, bounded: true },
    { when: { kind: ref }, refers_to_number: number }
  ]
}
program := alts -> {body: $1}
alts := seq ( "|" seq )*
seq := piece*
piece := atom many -> {kind: times, of: $1, least: $2.least, most: $2.most} | atom -> $1
atom := one | group | bounded | ref
one := "a" -> {kind: one}
many := "*" -> {least: 0, most: null} | "?" -> {least: 0, most: 1}
group := group_open alts ")" -> {kind: group, body: $2}
@emit_fact: { kind: grp, name: g }
group_open := "("
bounded := bounded_open alts ">" -> {kind: bounded, body: $2}
@predicate: { name: tree_measure_holds, args: [width], phase: final }
bounded_open := "<"
ref := "#" digit -> {kind: ref, number: $2}
digit := /[0-9]/
```

| Text | Verdict | Why |
| --- | --- | --- |
| `a*<a>` | accepted | nothing limits what stands outside a bracket |
| `<a*>` | refused | `its length has no limit` |
| `(aaa)<#1>` | accepted | the reference is 3 letters long |
| `<#1>(a*)` | refused | the group stands after its reference, and it counts all the same |
| `(<#1>)` | refused | the reference stands in the group it names |
| `<a\|aaaa>` | accepted | each alternative has one length |
| `<a?aaa>` | refused | `its length varies and can be too long`: 3 to 4 letters |

The question is `tree_measure_holds`, at `phase: final`, on the rule that opens the bracket. It is answered once the whole text is read; the error names the measure and the reason, at the place where the question was asked. **A text that asks no question pays nothing**: the tree is measured only where a rule left one.

What a row can say about the length of a node:

| Key | The node is as long as |
| --- | --- |
| `length: 2`, `length: [1, 2]`, `length: unlimited` | a number, an interval, or nothing limits it |
| `count: FIELD` | the list in the field has elements |
| `items: [FIELD, …]` | the fields one after the other |
| `alternatives: FIELD` | any alternative of a rule `item (separator item)*` |
| `branches: [[FIELD, …], FIELD]` | any entry; one after the first whose fields are empty is not there |
| `repeat: FIELD, least: FIELD, most: FIELD` | the field, that many times; no limit where `most` is null |
| `refers_to_number: FIELD, sign: FIELD` | the target with the number; with a sign it counts from the place of the reference, and `signs: { back: "-", ahead: "+" }` in the table says which text means which direction |
| `refers_to_name: FIELD` | the first target with the name |
| `ends: true` | nothing, and neither is the rest of the sequence it stands in; one that a `repeat` row repeats ends nothing outside its own repetition |

And what else it can say: `bounded: true` (the node must stay within the bounds, and adds nothing to what it stands in), `apart: true` (it adds nothing, and nothing limits it: a lookahead), `target: true` with `named: FIELD` (a reference can name it), `renumbers: true` (each of its alternatives numbers its targets from the same number), `within: FIELD` (a field that holds further nodes but adds no length), and `one_target: true` on a reference that must name exactly one target.

Worth knowing before you write one:

- **Numbers come from facts, in the order of the text.** `numbered_by` names the fact kind your rules emit for each target. If some nodes of the same shape have no number, let the rule emit another kind for them and name it in `unnumbered_by`.
- **Write `"no"`, `"on"` and `"yes"` in quotes.** A bare `no` in a payload is read as `false`, so a field of that name would never be found; the table is refused instead.
- **The order of the fields in a row is the order of the text.** The finished tree keeps its fields sorted by name.
- **A grammar may declare several tables, and each question names one.** So a bound can hold under a condition: the rule that reads the condition asks, and where it did not match nobody does. `grammars/regex.ebnf` has a second table, with a stricter row for one escape, that the rules of two start options ask.
- **A table may stand on another one.** `@tree_measure: { name: width_in_mode, like: width, rows: [ … ] }` has the rows written here and behind them those of `width`, and everything else of `width`. The first row that fits counts, so a row written here overrules one of `width`. `like` names a table written out whole, and stands beside `name` and `rows` alone.
- A malformed table, a measure nobody asks about, a question about an unknown measure and a fact kind no rule emits are all generation errors.

The table is data in the generated parser of a grammar that declares one; every other parser keeps its bytes. The evaluator follows references without recursion, so a chain of them, however long, does not depend on the stack of the thread that parses. The first grammar to declare one is `grammars/regex.ebnf`; the isolating case of the semantic suite is `sem_tree_measure`.

#### ⭐ A lookahead occupies a positional slot — the template must count it (`SV-CORPUS-GRAD.3.61`)

A lookahead derives nothing, but it is a **child** of the sequence it stands in: the parse content the
positional refs index over includes it, and it binds `[]` (the interpreter walks it as the `/l` node
path; the generated parser keeps a successful lookahead's pushes). Three consequences, each of which
shipped wrong in the SystemVerilog grammar and stayed green under every gate until 2026-09-10:

| Spelling | What `$N` sees | Correct template |
|---|---|---|
| `!kw_type ident ( assign data_type )?` | `$1` = the guard (`[]`), `$2` = the identifier, `$3` = the optional | `{name: $2, value: $3}` |
| `item ( !( comma ident ident ) comma item )*` | in each iteration child 1 = the guard, 2 = the comma, 3 = the item | `[$1, $2::3*]` |
| `( comma !dot ( arg )? )*` bound as `[$2::2*]` | child 2 = the guard, so every element is `[]` | `[$2::3*]` |

The per-iteration slice `$N::K*` reads the **K-th child of each iteration** of the group at slot N —
not a stride over a flattened list — so K is the item's position inside the group, guard included. A
guard-opened group bound **raw** (`tail: $3`) carries the guard's `[]` beside every separator and item;
slice it. Why no gate saw it: the accept set never moved, the corpus AST identity sweep compares a
release with the one before (a consistently wrong tree is byte-identical to itself), and the
certificate reads reachability, not bindings. The textual auditor `scripts/lookahead_slot_audit.py`
(`TOOLBOX.md` §1.5i; doctrine `LOOKAHEAD-SLOT-TEMPLATES`, every commit) reads each template against
its sequence's slots; the engine-side lint that reads the real child list is routed, not built.

#### ⭐ A `@profiles` gate and a negative lookahead: the guard does NOT vanish (`ENGINE-UNIVERSAL-SERVICES.46`)

**If you gate a rule `X` out of a profile, a `!X` negative lookahead elsewhere keeps constraining
under that profile.** That is deliberate, and it is worth stating because the naive reading is the
opposite. A lookahead is a **constraint**, not a production — it derives nothing — so removing its
subject from a dialect must not loosen it. Concretely, a negative lookahead's body is evaluated with
`@profiles` gating **ignored** under exactly the profiles in which that body would otherwise be
unsatisfiable.

⛔ **It did not always work this way, and the bug is worth knowing about because it is the shape to
look for elsewhere.** Gating does not delete a rule; it makes the rule's parse method backtrack
unconditionally. A negative lookahead fails only when its body *matched*. Composed, `!X` used to
succeed **vacuously** the moment `X` was gated away — so the *narrower* profile accepted strings the
wider one rejected, silently, with `--lint-grammar` reporting every counter at zero. ⭐⭐⭐ That broke
the invariant every dialect-profile system depends on: **gating may remove a production from a
dialect, but it must never delete a constraint.**

⛔ **State that invariant precisely or it is false here.** The blunter version — *"gating may only
ever remove strings from the language, never add them"* — is what this page said until
`ENGINE-UNIVERSAL-SERVICES.46` (d), and the **selection** row of the table below violates it on
purpose: `reg class;` is rejected with no profile requested and accepted under `verilog_2005`,
because gating the IEEE 1800 keyword list away removes a *constraint that the v2005 list replaces*.
Two dialects' languages are incomparable; what may never happen is a constraint being deleted with
nothing put in its place.

⭐⭐ **The condition is satisfiability, and the distinction matters when you write a profiled
grammar.** A `@profiles` gate gets used two ways:

| use | shape | what gating does to `!X` |
|---|---|---|
| **narrowing** | the rule is absent from the narrow dialect, nothing replaces it | the guard would be **deleted** — so the engine bypasses the gate inside the lookahead and the guard survives |
| **selection** | sibling rules, one per dialect, behind a dispatcher | the guard is **switched**, never deleted — one alternative is always live, so the engine leaves it alone |

`grammars/systemverilog.ebnf` uses both. Its keyword guard is selection:

```ebnf
reserved_non_keyword_identifier := reserved_non_keyword_identifier_sv      # @profiles ["sv_2017","sv_2023"]
                                 | reserved_non_keyword_identifier_v2005   # @profiles ["verilog_2005"]
non_keyword_identifier := escaped_identifier | !reserved_non_keyword_identifier simple_identifier
```

`class` is a legal IEEE 1364-2005 identifier and an IEEE 1800 keyword, and `reg class;` parses under
`--profile 1364-2005` and is refused under `--profile 2017` — which only works because the guard
switches rather than unions. A repair that bypassed the gate *everywhere* would have broken exactly
that.

⚠️ **One case remains vacuous and cannot be helped by any static rule: a requested profile the
grammar never declares.** `set_grammar_profile` passes an unknown spelling through un-coerced, and in
that state every `@profiles`-gated rule is absent. The command-line tools refuse such a profile by name
before any reading (`ENGINE-UNIVERSAL-SERVICES.171`); the library's interpreter and the generated parser
do not yet (`.176`). The engine treats such a profile as maximally
narrow — a `!X` whose body is unsatisfiable there is bypassed too — but a grammar author should
request a declared profile.

`--lint-grammar` reports both polarities as notes (`profile_gated_negative_lookaheads`,
`profile_gated_positive_lookaheads`) so the sites are visible; see
[Grammar Well-Formedness § the profile-gated lookahead arm](grammar-wellformedness.md) and, for the
standing proof lane, [The Parse Harness § the profile-gate monotonicity probe](parse-harness.md).

#### Rule-level stimuli separator cohesion: `@quantified_separator` (STIMULI-SIGNOFF.12)

A line-oriented (or otherwise junction-sensitive) rule can declare how the **stimuli generator** separates its **stacked quantified renderings**, with the rule-level `@quantified_separator` directive. `grammars/systemverilog_preprocessor.ebnf` declares `{ insert: "\n", satisfied_by: ["\n", "\r\n"] }` on `pp_item`: every directive's trailing newline is optional in that grammar, so two stacked `pp_item` renderings could fuse into one line (a `` `define `` body eats to end-of-line and would swallow the next directive) — the generator therefore inserts `"\n"` between adjacent renderings unless the junction already carries a line break, and `"\r\n"` also counts as one *because the grammar's own `newline` token is `/\r?\n/`*. That last part is the design point: alternate junction spellings are **grammar knowledge, declared in the grammar** — the engine hardcodes no language-specific spellings. The shorthand `@quantified_separator: "<sep>"` means "satisfied only by itself"; the object form requires `satisfied_by` to contain `insert`. The directive binds to the **quantified** rule (the item), so every container that stacks it inherits the policy. It steers stimuli generation only — it compiles to zero runtime directives and the annotated rule keeps the fast-path parser emission, so declaring it is emit-neutral for the generated parser (pinned by a codegen test). Malformed payloads are linted (`W_SEM_INVALID_QUANTIFIED_SEPARATOR_PAYLOAD`) and fail generation loudly at the first join that would need them. This replaced the last per-language literal in the stimuli generator (a hardcoded `systemverilog_preprocessor` + container-rule-name gate) — any grammar, including a scratch/probe grammar, can now declare separator cohesion. Grammar-author reference: the ebnf parser book's *Semantic Annotations* chapter (Quantified separator section).

#### Declaring a witness for the certificate: `@witness` (`ENGINE-UNIVERSAL-SERVICES.148`)

A rule can carry a text of the grammar's language whose parse commits that rule:

```ebnf
@witness: "(?x) a # c\nb"
xmode_blank = ( whitespace | xmode_unicode_blank )+ xmode_on -> $text
```

The certificate (`--report-certificate-coverage`) gives each declared text to the grammar's own generated parser, from the entry rule, under the profile it certifies. A declaration **holds** when the parser reads the whole text and the declaring rule is among the rules that parse committed. The rules of that parse then count as witnessed, as the rules of a generated sample do. A declaration that does not hold gives nothing and is named in the report, so a grammar edit that breaks one is seen at the next run. The value is one quoted text; the escapes of a quoted literal apply to it, `\n` and the code-point escape `\u{85}` among them, so a declared text can hold a control character that the grammar file does not hold raw. The lint names any other value.

The directive steers neither the parser nor the sample generator, and it compiles to nothing in the generated parser: the rule keeps the emission it had. A grammar that declares no witness gets the report it got before, byte for byte.

**When to use it.** For a rule that the sample generator does not reach yet, and only then, with the reason written beside the declaration. A declared witness proves that the parser reads the rule; it does not prove that the generator exercises it. The report counts the rules whose only witness is a declared one (`only_declared=`), and that count is the open work on the generator. The regex grammar declares 42 (release `1.1.119`): for rules behind a lookahead that the generator writes nothing for, and for the nine rules that a gate closes to the generator (*Closing a rule to the generator*, below). The full description is in [Grammar well-formedness](grammar-wellformedness.md), under *Declared witnesses*.

#### Generation-side store gates: `@gen_emit_fact` / `@gen_predicate` (STIMULI-SIGNOFF.13.4)

Some store constraints are **true of the language but unsound to enforce at parse time**, because the reference target may legally appear *later* in the input. The motivating case is the regex scan-substring capture list: PCRE2 validates `(*scs:('name'))` against the **full-pattern** named-capture inventory, and forward references are legal (`(*scs:('a'))(?<a>x)` compiles) — so a parse-time `@predicate has_fact(...)` would wrongly reject valid patterns. Yet a **generator** that renders such a reference blindly emits mostly-invalid samples (the generator⟷parser duality break the hunter finds). The fix is the generation-side dual pair: `@gen_emit_fact` (payload = the exact `@emit_fact` schema) registers a fact into the **generation-time** store the instant the annotated rule renders — bind it to a rule whose whole render *is* the registered value, like regex's `capture_name` — and `@gen_predicate` (payload = the exact `@predicate` schema) makes the annotated rule render a value **drawn from the live store**: `has_fact(K, $ref)` draws a live `K`-fact *name*, `fact_count_at_least(K, $ref)` draws an integer in `1..=count(K)`, and zero live facts make the rule cleanly **ungeneratable** (the generation tournament backtracks to a sibling; the certificate-coverage witness pass arms an upstream producer prelude instead). The drawn subset — references to *already-generated* targets — is sound by construction; forward-referencing-only positions are honestly not generated, while the **parseable language is untouched**: both directives are stimuli-steering only, compile to zero runtime directives, and the annotated rules keep the fast-path parser emission (pinned by codegen tests). Payload lint: `W_SEM_INVALID_GEN_EMIT_FACT_PAYLOAD` / `W_SEM_INVALID_GEN_PREDICATE_PAYLOAD`, through the same payload parsers as the parse-time pair. First consumer: `grammars/regex.ebnf`'s scs capture list (`scs_capture_name` / `scs_capture_number`), which closed the last observed regex duality-break class. Grammar-author reference: the ebnf parser book's *Semantic Annotations* chapter (Generation-side store gates section).

**Closing a rule to the generator: a gate on a fact that nothing emits.** Some rules are sound for the parser and unsound for the sample generator, because what makes a text valid there is said by a lookahead, and the generator writes nothing for a lookahead. Three examples from the regex grammar: a rule that is valid only as the last text of a pattern; a backslash that stands for itself only when a certain text follows; an option that the parser records by looking ahead over the option letters, so that the generator's own store does not know it was set. Until the generator can write such a rule soundly, the grammar closes the rule to it:

```ebnf
@witness: "(?xx)a"
@gen_predicate: { name: fact_count_at_least, args: [regex_gen_follows_option_x, 1], phase: pre }
modifier_extended = "xx" -> "xx" | "x" -> "x"
```

The predicate asks the generation-time store for a fact of a kind that no `@gen_emit_fact` emits, so it never holds: the generator backtracks at the rule and writes another alternative. The parser and its tree do not see the gate (it is generation-side only), and the certificate, which could no longer witness the rule by a generated sample, reads the declared witness instead. Three things follow, and each is deliberate:

- **The gate needs a rule.** A rule-level directive stands on a named rule; an alternative written inline cannot carry one. Giving an alternative a rule of its own changes the generated parser's bytes (one function more) and neither the language nor the tree, when the new rule returns what the alternative returned.
- **The kind names the missing capability.** `regex_gen_follows_option_x` says what the generator must learn; the day it can, an emitter of that kind at the right place opens the gate, and nothing else in the grammar changes.
- **The cost is counted.** The generator writes no text from a closed rule, so the texts it would have produced are missing from every run that reads generated samples. When nothing else certifies the rule, its declared text is its only witness and the certificate counts it in `only_declared=`: ten of the regex grammar's twelve closed rules at seed 0 under the default profile (the other two, `unterminated_quoted_literal` and `octal_escape_lone_digit`, are certified without a declaration and are not in that count).

Regex release `1.1.119` holds twelve such rules under seven kinds (`regex_gen_knows_pattern_end`, `regex_gen_orders_range_ends`, `regex_gen_writes_lookahead_text`, `regex_gen_follows_option_x`, `regex_gen_knows_no_utf_option`, `regex_gen_follows_option_n`, `regex_gen_counts_groups_ahead`); the task leaf `STIMULI-SIGNOFF.16` owns the seven capabilities. Place the directive group after a rule that ends in a return annotation: the second frontend of the EBNF dual-run binds a directive line to the rule before it otherwise (`LANG-CAPABILITY-AUDIT.10.14`).

#### Semantic refs resolve against the rule's *produced* structure (SEMREF-SHAPED)

A semantic-directive argument reference (`$name`, `$a.b`) on rule **X** resolves against **the structure X produces** — not X's internal parse plumbing:

- if X has a `->` return annotation that yields an object, `$name` is a field/path lookup into that **shaped** structure down to a scalar leaf. This is **shaped-only**: the rule's declared output *is* its semantic surface; the engine does not reach back into raw parse content for a `->` rule (an absent/non-scalar field is an unresolved ref — a grammar-author error, surfaced loudly, never silently mis-parsed).
- if X has **no** `->`, resolution is the unchanged raw sub-rule-name search.

This lets a single rule legitimately carry both a `->` and a content-`$ref`-bearing `@predicate`/`@emit_fact` (e.g. `numeric_backreference … -> {…, index:$2}` gated by `@predicate fact_count_at_least(regex_capture_group, $index)` reading its own produced `index`). The capability is parser-agnostic and keyed purely on the content variant, so no-`->` rules are byte-identical to prior behavior. First consumer: the regex `\NN` PCRE2 octal-vs-backref disambiguation (downstream report `PGEN-RGX-0084`).

Together, these two annotation families make PGEN a parser platform rather than only a parser emitter.

#### Rule-reference syntax in semantic-directive payloads (SEMREF-SYNTAX)

Semantic-directive payloads (`@emit_fact: { … }`, `@predicate: { … }`, `@export_to_library: { … }`, `@import_from_library: { … }`, `@open_scope: { … }`, `@close_scope: { … }`) can reference values via four shapes — all four are accepted to **unbounded depth** with no static cap:

| Form | Meaning | Example |
|---|---|---|
| `$<ident>` | Named ref into the current rule's shaped output (`->` rule) OR sub-rule-name descendant search (raw rule) | `$body` |
| `$<int>` | Positional ref to the N'th child (1-indexed) of the current rule's parse content. ⛔ A **lookahead** (`!x`, `&x`, `!( … )`) IS a child: it occupies a slot and binds `[]`, so behind a leading guard the first real element is `$2`, and inside `( !( … ) comma item )*` the item is child 3 (`$N::3*`) — see *A lookahead occupies a positional slot* below; enforced by `LOOKAHEAD-SLOT-TEMPLATES` | `$1` |
| `$text` / `$0` | Whole-match ref — the rule's entire matched source text as one string `Terminal` (native, Rust-regex-free equivalent of a `/.../` capture; Perl5 convention `$0`=whole match, `$1..$N`=captures; lets `octal_digit+ -> $text` yield `"777"` instead of a structured `Quantified`). Valid only as a base value — `$0::first`/`$0.x`/`$0[i]` is an error (`E_RET_WHOLE_MATCH_NOT_COMPOSABLE`). REGEX-SELF-HOSTING.3/.3a. | `digit+ -> $0` |
| `$<head>.<ident>(\.<ident>)*` | Dotted property-access chain over the shaped JSON object-key path / raw sub-rule tree | `$name.body`, `$1.body.subkey` |
| `$<head>(\.<ident>\|\[<int>\])*` | Mixed dotted + non-negative-integer indexed-access chain | `$items[0].name`, `$matrix[0][1]`, `$a.b[0].c[1].d.e[2].r.z` |

**Subset boundary** is fixed: dotted property access + non-negative integer array indexing only. **NOT** full JSONPath — no filters (`[?(@.foo)]`), no wildcards (`*`), no recursive descent (`..`). Each of those would be its own future leaf with its own runtime semantics and depth analysis.

**Durable no-depth-limit guarantee.** The reference depth is structurally unbounded at every layer of the implementation — EBNF regex `*` quantifier (strict-math unbounded), hand-rolled `parse_rule_reference` loop with no max-iteration cap, runtime resolver iterator-based walk over the lexed segment vector. Locked by two regression tests (one for pure-dotted depth at 64 segments, one for mixed dotted + indexed at 64 segments) — any future "cap the depth for safety/perf" proposal must fire those tests and justify the cap in its own leaf, or back off.

**Strict-bracket / strict-trailing-dot policy.** Malformed forms — a bare `.` not followed by an identifier, or a `[` not followed by `<digits>]` — roll back to before the offending segment, leaving the leftover for the surrounding parser to handle. The reference parser never silently swallows a malformed segment; the surrounding payload parser then errors or falls back to `Raw`.

**Resolution path.** Resolution dispatches on the rule's content variant: shaped-JSON content (rules with `->`) walks the object/array via `serde_json::Value::get`, which polymorphically accepts both `&str` (property) and `usize` (index); raw-tree content (rules without `->`) uses `find_semantic_named_descendant` for property segments and `find_semantic_indexed_child` for `[N]` segments. The walk is iterative across the lexed segment vector — no recursion on the reference depth itself.

#### Architecture note: which parser parses what

There are **two distinct surfaces** for parsing semantic-annotation source, and they are easy to confuse:

1. **`grammars/semantic_annotation.ebnf` → `generated/semantic_annotation_parser.rs`** — this is the **EBNF-language surface**: it parses semantic-annotation `*.ebnf` source text (or freestanding annotation strings passed through the `parse_annotation` embedding API). This is what `grammars/semantic_annotation.ebnf` formally defines.
2. **`rust/src/ast_pipeline/unified_semantic_ast.rs::StructuredSemanticValueParser`** (hand-rolled) — this is the **runtime path for grammar directive payloads** (the `{ … }` after `@directive:` inside any grammar `.ebnf` file). It is invoked via `UnifiedSemanticAST::parse_bootstrap` → `parse_structured_payload` whenever the AST pipeline reads a grammar's annotations during parser generation.

Changes to "what `$<ref>` accepts" must therefore touch **both** surfaces in lockstep so the language definition (the EBNF) stays consistent with the runtime that actually parses payloads from real grammars. The `SV-EXH-PROOF.3.3.4.a.1` slice surfaced this distinction — initial regex-only edits to `semantic_annotation.ebnf` were no-ops for grammar directive payloads until the hand-rolled `parse_rule_reference` was also extended. Full bootstrap-mode details: see `docs/BOOTSTRAP_MODE_SPECIFICATION.md`.

#### Rule-span value comparison: `value_compare` (RULE-SPAN-VALUE-CONSTRAINT)

Most `@predicate` built-ins read the semantic store. `value_compare` instead gates a rule on a
**comparison between two of the rule's own resolved captures** — `@predicate: { name: value_compare,
args: [$lhs, <op>, $rhs], phase: post }`, where `<op>` is a word-form operator (`lt`/`le`/`gt`/`ge`/
`eq`/`ne`). The comparison is value-oriented (numeric for all ops when both operands parse as
integers — `05` equals `5`, `05 < 4` is false — deterministic lexical/textual fallback otherwise),
so a grammar can declaratively own an accept/reject rule that previously required out-of-band Rust
(the motivating case is a counted-quantifier `{min,max}` order rule like PCRE2's `{5,4}` reject).

This is a **rule-span** constraint (it spans two *different* captures), categorically distinct from
the **atom-scoped** value guards `@range`/`@len`/`@enum`/`@regex`, each of which constrains a *single*
atom's matched text against a constant. It is parser-agnostic and enabled for every grammar — a
grammar opts in simply by writing the predicate — and evaluates byte-identically in the generated
parser and the parse-harness interpreter (both call the shared semantic runtime). Full semantics: the
*Value-comparison predicates* section of [The Semantic Store](semantic-store.md).

A sibling built-in `value_compare_codepoint` takes the same shape but compares its operands by their
decoded **Unicode code point** — each operand is decoded as a single character (one that stands for itself, or a spelling
that the grammar declares with [`@character_spellings`](#how-a-language-writes-one-character-character_spellings-engine-universal-services161))
before comparing — for constraints like a character-class range order (`[z-a]`, `[\x{100}-z]`)
where a textual comparison would mis-order an escape spelling against a bare character. See the same
Semantic Store section.

#### Naming a refusal: `@refusal`

A generated parser refuses an input by naming the byte it reached. That is true and often not enough: a
reader of the language wants the sentence the input breaks. `@refusal` lets a grammar write that sentence
as a rule, without touching what the grammar accepts.

```ebnf
@entry: true
pattern := item+ unterminated_class? -> {items: $1}
item := class | literal
class := "[" /[a-z]+/ "]"
literal := /[a-z]/

@refusal: { code: "class_unterminated", clause: "a character class is closed by ]" }
unterminated_class := "[" /[a-z]*/
```

`ab[cd]e` is accepted. `ab[cd` is refused, exactly as it would be with the two refusal lines deleted. Asked
why, the parser answers `class_unterminated` at byte 2, with that sentence.

**How it works.** An ordinary parse never enters a `@refusal` rule: its method returns a backtrack as its
first statement, before the rule's recursion frame, call counter, coverage record or furthest position. So
the rule cannot change a verdict, a furthest position or an accepted tree. Only a second pass, run when a
consumer asks, opens them, and the first one that matches is the answer. Python's parser reads its
`invalid_` rules the same way.

```rust
// `parser` refused the input; build one more over the same input and ask.
let reader = Parser::new(input, &arena, logger);
if let Some(refusal) = reader.read_refusal() {
    println!("{} at byte {}: {}", refusal.code, refusal.start, refusal.clause);
}
```

`read_refusal` is emitted only for a grammar that declares the directive, so every other grammar's parser
is byte-identical. It costs a parse of the input and runs only when called: neither an accepted input nor a
refusal nobody asks about pays for it. Set the same profile on the reader as on the parser it follows.

**Where to put the rule.** The grammar places it by referencing it, at the point the refusal belongs:

- after a repetition, so it is tried where the repetition stopped (`item+ unterminated_class?`);
- as the last alternative of a rule with `@branch_policy: ordered`, so it is tried only where the real
  alternatives failed:

  ```ebnf
  @branch_policy: ordered
  end_tail := "entity" id? | id | end_wrong_keyword
  ```

The policy is required. A choice is longest-match by default: every alternative runs and the longest is kept,
so a refusal alternative would run and answer on input a real alternative takes. Check this before adding the
directive to a rule with several real alternatives, because `ordered` can change which of them wins; a
position after a repetition has no such question.

Write a rule that only matches when you are sure of the reading. The first match wins, and a match inside a
branch the parse later abandons still counts. A rule that references a `@refusal` rule gains a child in its raw
tree, so shape that rule's value with `->` when the tree matters.

**The rules, each refused at generation by rule name:** `code` is snake_case and `clause` is a non-empty
sentence; the directive sits on a rule, not a branch; the rule is not the entry, is referenced by another
rule, cannot match nothing, and is offered as an alternative only under `@branch_policy: ordered`. `@profiles`
on the same rule makes the clause one edition's.

**Generation and the certificate read the language without these rules.** Every `@refusal` rule, and
whatever only those rules reach, is left out of stimuli and of the certificate's rule count. `ast_pipeline
<grammar> --interpret-parse <file>` prints `INTERPRET-REFUSAL: code=… rule=… start=… end=… clause=…` on a
refused input, so a clause can be tried on a candidate grammar with no build.

**Measured** (`ENGINE-UNIVERSAL-SERVICES.123`). All eight grammars emitted through the patched generator are
byte-identical to their previous parsers. The first-pass property and the two second passes are held
differentially on the generated parser and the interpreter (`rust/src/parse_harness_refusal_suite.rs`). On
copies of the real VHDL and regex grammars, a refusal rule moved no verdict and no furthest position on
twelve inputs, and named `entity_missing_end` on `entity a is` and `class_unterminated` on `[abc`. Deleting
the directive from the regex copy makes `[abc` accepted, so the gate is what holds the verdict.

## Semantic Seeds, Linters, And Front-End Workbenches

The next major widening for semantic annotations is not "more random annotation flexibility." It is a disciplined semantic-seed layer that downstream tools can trust.

The intended model is:

- the grammar emits local semantic seeds,
- the parser preserves source fidelity and provenance,
- later attribution passes compute broader meaning such as binding, typing, and flow,
- and downstream rule engines consume that attributed model rather than guessing from raw parse trees.

That matters first for HDL signoff-style consumers, but it is not an HDL-only idea. If PGEN lands the right semantic-seed, provenance, and export infrastructure, the same platform work should help:

- linters,
- compiler front-ends,
- elaborators,
- and other downstream semantic tools built on PGEN-backed grammars.

The detailed planning surfaces for those adjacent lanes now live in:

- `docs/reference/PGEN_LINTER_ENABLEMENT_ROADMAP.md`
- `docs/reference/PGEN_COMPILER_ELABORATOR_ENABLEMENT_ROADMAP.md`

## Why They Matter

Without annotations, grammar-driven generation can still produce parsers. With annotations, PGEN can also control:

- AST shape,
- transformation behavior,
- steering metadata,
- downstream usability of generated parsers.

That is why annotation grammars are core platform surfaces, not optional extras.

## Bootstrap Reality

Annotations also sit at the center of one of PGEN's historic bootstrapping constraints.

Because annotation parsers are needed by the generation pipeline itself, PGEN carries bootstrap-safe annotation grammar contracts so those parsers can be generated without circular dependency on themselves.

This is why the docs distinguish between:

- bootstrap-safe built-in annotation grammars,
- full main annotation grammars,
- generated parser steady-state behavior.

## Left recursion is folded back into *your* shape

You never write around PGEN's left-recursion elimination, and you never see it in the AST. Write the
standard's own binary production:

```ebnf
expr := add | sub | term
add  := expr "+" term  -> {type: "add", lhs: $1, rhs: $3}
sub  := expr "-" term  -> {type: "sub", lhs: $1, rhs: $3}
term := "n"            -> {type: "num"}
```

PGEN rewrites `expr` internally into `expr_lr_base (expr_lr_suffix)*` — and then **folds the result
back through your annotations**, left-associatively, so `n+n-n` parses to exactly what you declared:

```json
{ "type": "sub",
  "lhs": {"type": "add", "lhs": {"type": "num"}, "rhs": {"type": "num"}},
  "rhs": {"type": "num"} }
```

`$1` in a left-recursive alternative is the accumulated left operand; the remaining `$N` are that
alternative's own positions. An LR-eliminated rule is **indistinguishable from a hand-written one**,
which is the whole point: the responsibility boundary says the engine absorbs what is common to all
EBNFs, and left recursion is a property of *parsing*, not of your language.

**Honest bounds.** A left-recursive alternative's annotation may not use `$text`/`$0`, a quantified
extraction (`$N::first`), or an out-of-range positional — those cannot be replayed over a folded
chain, so PGEN **refuses them at generation time**, naming the rule and the construct, rather than
emitting an AST that does not match your declaration.

> ⛔ Historical note worth keeping (`ENGINE-UNIVERSAL-SERVICES.8`): before this fold existed, an
> LR-eliminated rule published the eliminator's own record —
> `{initial, suffixes, type: "_pgen_lr_chain", wrapper_specs}` — instead of the declared shape, in
> every grammar, for the life of the feature. Every differential gate stayed green, because they
> assert the interpreter and the generated parser are byte-identical **to each other**, and both
> leaked identically. *Two implementations agreeing is not evidence either one is right.* The gate
> that closes it is negative space: a value carrying an engine-reserved `_pgen_` discriminator now
> fails the annotation-shape gate outright.

### Operators by levels: `@operator_levels` (since 2026-12-18)

A standard writes its operators as one table of levels (IEEE 1800-2017 Table 11-2, for example). Write the rule that way,
left-recursive, and declare the levels once; the fold groups the chain by them (`ENGINE-UNIVERSAL-SERVICES.168`):

```ebnf
@operator_levels: ["left: power", "left: star slash", "left: plus minus", "right: conditional", "right: implies"]
@entry: true
expr := expr op expr                -> {kind: "binary", op: $2, left: $1, right: $3}
      | expr "?" expr ":" expr      -> {kind: "conditional", condition: $1, then_expr: $3, else_expr: $5}
      | num                         -> $1
op := "**" -> {kind: "power"} | "*" -> {kind: "star"} | "/" -> {kind: "slash"}
    | "+" -> {kind: "plus"} | "-" -> {kind: "minus"} | "->" -> {kind: "implies"}
num := /[0-9]+/ -> $0
```

Read with `ast_pipeline g.ebnf --interpret-parse t.txt --interpret-parse-ast-json t.json`:

| Text | Tree |
| --- | --- |
| `1+2*3` | `{kind: "binary", op: {kind: "plus"}, left: "1", right: {kind: "binary", op: {kind: "star"}, left: "2", right: "3"}}` |
| `1-2-3` | `{kind: "binary", op: {kind: "minus"}, left: {kind: "binary", op: {kind: "minus"}, left: "1", right: "2"}, right: "3"}` |
| `1->2?3:4` | `{kind: "binary", op: {kind: "implies"}, left: "1", right: {kind: "conditional", condition: "2", then_expr: "3", else_expr: "4"}}` |

The first level binds tightest; `left` groups from the left, `right` from the right. An alternative finds its level by the
`kind` its own template writes, or else by the `kind` its operator returns, and the generator refuses a grammar where a
`kind` the operator can return stands on no level or on two. A rule may name another rule's table, `@operator_levels: expr`.
Without the directive, a rule whose right operand is the rule itself, as here, groups from the right. Read without the
first line, this grammar gives `(1-(2-3))` for `1-2-3` and `(2*(3+1))` for `2*3+1` (measured 2026-12-22). A rule whose
right operand is another rule, `e := e "-" num | num`, folds from the left without it. `@associativity` and
`@precedence` do not group a chain; they choose between alternatives of equal length. A table that leaves an alternative
without a level refuses the grammar when it loads. The refusal names the rule and the alternative (`rule 'e' alternative 0
has no level: …`); the command line prints it and exits 1, and `interpret_parse` returns it as `InterpretError::Load`.
Until 2026-12-23 it was a panic, exit code 101 (`ENGINE-UNIVERSAL-SERVICES.193`). The SystemVerilog grammar declares the table of
Table 11-2 since release `1.0.256`; the rules in full are in `docs/RETURN_ANNOTATIONS_REFERENCE.md`, *Operators and their
levels*.

## Proof Expectations

Annotation support is not considered real just because syntax exists. It is expected to have:

- validator coverage,
- shared/built-in suite coverage,
- round-trip or comparable contract evidence,
- maintained aggregate gates,
- an **annotation-vs-emitted-AST** check: the AST a parser returns is verified against what the
  grammar declared, not merely against a second implementation of the same engine.

## Spread Operators: `*` and `**`

Return annotations support two spread variants for unpacking multi-element values into an array literal.

### `*` — single-level spread

```ebnf
items := first rest* -> [$1, $2*]
# If `rest` matched [a, b, c], result is [first, a, b, c].
```

`$N*` iterates the Sequence/Quantified bound to `$N` and pushes each child node into the parent array. Each pushed node retains its own `content` — no recursion. This is the right operator for "flatten one level of repetition into a sibling array."

### `**` — flatten-spread (recursive-spread)

```ebnf
concatenation = piece+ -> [$1**]

piece = piece_quoted_run_quantified -> $1
      | atom quantifier? -> {type: "piece", atom: $1, quantifier: $2}

piece_quoted_run_quantified
   = "\\Q" quoted_run_inner_piece* quoted_literal_char "\\E" quantifier
   -> [$2**, {type: "piece", atom: $3, quantifier: $5}]
```

`$N**` is like `$N*`, but for each pushed child whose `content` is itself a `Sequence`/`Quantified`, it unwraps **one level** and pushes that wrapper's children inline. This is the operator to reach for when a child rule may produce *either* a single value *or* an array of values that should appear flat under the parent's accumulator.

The `regex.ebnf` example above is the canonical motivating case (PGEN-RGX-0074): the `piece` rule has two branches, one returning a single piece object (`{type:"piece", ...}`) and one returning an array of piece objects (the multi-char `\Q...\E quantifier` case). At the parent level, `concatenation = piece+ -> [$1**]` flattens both shapes uniformly so consumers see a flat array of pieces regardless of which `piece` branch matched.

### When to pick which

- **Use `*`** when the spread base's iterations are themselves your final array elements (the typical case — e.g. `(',' item)*` extracted-and-spread).
- **Use `**`** only when one of the iterations may itself wrap another array of items that need to flatten. Don't reach for it preemptively — `*` is the correct default and covers most patterns.

### More than one `**` in one array

An array may hold several flatten-spreads (`ENGINE-UNIVERSAL-SERVICES.130`, 2026-11-23). That is how one rule joins
two parts of variable length into one flat array:

```ebnf
ecx_body = ecx_pre* ecx_simple ecx_tail* ecx_skip*                       -> [$1*, $2, $3**, $4*]
         | ecx_pre* &"(" ecx_open ecx_body{1,1} ecx_close ecx_tail* ecx_skip*   -> [$1*, $3, $4**, $5, $6**, $7*]
```

The second line of this rule of `grammars/regex.ebnf` splices the expression inside the parentheses (`$4**`) and
the operators and operands after them (`$6**`); `ecx_open` and `ecx_close` are the two parentheses, and the
lookahead `&"("` counts as an element. What a `**` splices is a *repetition* of a rule that returns an
array: `X*`, `X+`, or `X{1,1}` for exactly one. A direct reference, a group or an optional is pushed as one
nested element. Until this change a second `**` in one array generated a parser that did not compile, and a rule
that needed two was written as a chain of rules, each splicing its one continuation; such a chain copies the
rest of the array at every step, so its time grows with the square of the length.

### Bootstrap caveat

The hand-written bootstrap parser (`UnifiedReturnAST::parse_bootstrap` in `rust/src/ast_pipeline/unified_return_ast.rs`) historically parses `$N**` as nested `Spread(Spread($N))` — semantically different from `FlattenSpread`. Bootstrap-chain grammars (`return_annotation.ebnf`, `semantic_annotation.ebnf`, `builtin_*.ebnf`) do not use `**`, so this divergence is benign. Tooling that calls `parse_bootstrap` on a `**`-using annotation (e.g. `auto_return_annotation_shape_gate`) maps to `ShapeKind::Passthrough` and skips shape verification gracefully. If a future bootstrap grammar needs `**`, the bootstrap parser will need to be aligned in a separate slice.

### The `null` keyword and the loud-refusal guard (RGX-0078.5.i.1.t2)

Two hardenings close the bootstrap-drift class exposed by the RGX-0078.5.i.1.t1 incident (a
feature-gated regen silently degraded annotation `null` literals to the *string* `"null"` in the
emitted parser):

- **`null` lowers faithfully.** `parse_bootstrap` now recognizes the bare keyword `null` as
  `NullLiteral` → `serde_json::Value::Null`, exactly like the canonical generated-parser path
  (`null_literal := 'null' -> {type: "null"}` in `return_annotation.ebnf`). Previously it fell into
  the identifier branch and serialized as the string `"null"`. Identifiers merely prefixed by the
  keyword (`nullable`, `null_value`, …) still parse as identifiers.
- **The silent fallback is refused loudly.** A pipeline running in **non-bootstrap** mode but built
  **without** `--features generated_parsers` used to fall back to the hand-rolled bootstrap
  annotation parsers with only a debug-gated warning — the exact flow that produced the drift. It
  now **hard-errors** (`REFUSED: … annotation … needs the generated annotation backend …`) for both
  the return and semantic annotation lanes, unless `PGEN_ALLOW_BOOTSTRAP_ANNOTATION_FALLBACK=1`
  explicitly opts in (the legitimate cold-bootstrap / chicken-and-egg recovery flow). The opt-in
  prints a once-per-process, verbosity-independent banner declaring the emitted artifacts
  **NON-CANONICAL** until re-derived via `make -C rust focus_<grammar>` and verified by
  `make -C rust parse_harness_equivalence_gate`. The canonical flows are unaffected: `make focus_*`
  builds the pipeline with `generated_parsers`, the annotation parsers regenerate under
  `--bootstrap-mode` (explicitly licensed), and the `ebnf_dual_run`-only frontend binary only
  performs standalone raw-AST export, which parses no annotations.

## Implicit `-> $1` default — what it does and what it doesn't

When a rule body is a **single Atom** (one terminal, one regex, one rule-reference) or a **single-element Sequence**, and the author has not declared a return annotation, the codegen synthesizes an implicit `-> $1` so the matched value flows through cleanly. This is what lets `boolean_literal := 'true' | 'false'` produce a clean string output without forcing per-branch `-> $1` everywhere.

The implicit default does **not** fire on:

- **Multi-element Sequence bodies** (e.g. `'(' expression ')'`). Picking which `$N` to surface would be an arbitrary author decision; require an explicit declaration.
- **Quantified bodies** (`X+`, `X*`, `X?`). The natural reading of `$1` here is "the whole capture group" — i.e. passthrough — and that is just what no-transform produces. The earlier (now-fixed) shape that synthesized `-> $1` on Quantified bodies emitted an `elements[0].content.clone()` extraction that silently dropped every match past the first; the regression is documented in the codegen-tightening tracker entry on 2026-04-30. Authors who want a different shape on a Quantified body declare it explicitly (`concatenation = piece+ -> [$1*]`).
- **Or-bodies as a whole.** Each Or branch is judged independently against the same rule (single Atom → implicit; single-element Sequence → implicit; multi-element Sequence → no synthetic; Quantified → no synthetic).

Synthetic defaults are codegen-only — they never appear in the inventory artifact, and the grammar-author-written annotations remain the visible declared surface.

## Parens-grouped Or with trailing annotation — broadcast

Annotation authors can write a single trailing return annotation on a parens-grouped Or and have it apply to **every** alternative inside the group:

```ebnf
RULE = ( A | B | C ) -> ann
```

is semantically equivalent to:

```ebnf
RULE = A -> ann
     | B -> ann
     | C -> ann
```

The trailing form is preferred when every branch produces the same shape (e.g. all branches use `-> $1` for positional passthrough, or all branches lift sub-rule results identically).

Per PEG/EBNF precedence rules, this **only** fires when the annotation immediately follows a `group_close`. For un-grouped alternations:

```ebnf
RULE = A | B -> ann
```

`-> ann` binds to `B` alone (the last alternative), as before — author-visible per-branch precedence is unchanged.

Bug history: pre-task-#38, parens-grouped-Or trailing annotations only applied to branch 0 inside the group; branches 1+ silently fell through to raw passthrough. Empirically caught by the `string_literal := ('"' ... '"' | "'" ... "'") -> {type:"string", value:$2}` rule in `grammars/return_annotation.ebnf` — single-quoted strings produced raw `Sequence` while double-quoted produced typed `Json`. The fix is in `extract_rule_annotations` (`rust/src/ast_pipeline/mod.rs`) and the cross-checker `extract_declared_annotations_from_json` (`rust/src/ast_shape_contract.rs`); both now track the branch range of the just-closed group via a stack and broadcast the trailing annotation to that range. The disambiguation cases (`(A|B) | C -> ann` → `ann` on `C` only; `A | (B|C) -> ann` → `ann` on `B` and `C`; nested groups) all behave per the principle "the annotation applies to the alternatives inside the just-closed group ONLY when it directly follows the group's close."

A 2026-05-14 refinement (the inner→outer branch-index remap, added so annotations on groups that are *sub-parts* of a sequence — `id ( a | b )* -> ann`, `( a | b )? id -> ann` — stop being silently dropped) accidentally **regressed the broadcast for whole-body groups**: in `RULE = ( A | B ) -> ann` the remap collapsed both branches' annotations onto branch 0, reintroducing the exact pre-#38 defect (single-quoted `string_literal` shipped as raw `Sequence` again). Fixed on 2026-06-10 (`BRANCH-BROADCAST-FIX.2`): the engine now distinguishes the **whole-body-group** shape — the rule body is exactly one top-level parens group, so the group's alternatives *are* the rule's runtime branches and the annotation indices stay group-local — from groups inside a larger sequence, which keep the 2026-05-14 outer remap. The discriminator is purely structural (the first syntax token is a `group_open` whose matching `group_close` is the last syntax token) and is shared by the pipeline and the cross-checker. The measured blast radius of the correction is confined to the two annotation grammars: `return_annotation` (`string_literal` branch 1 typed again) and `semantic_annotation` (43 whole-body-group branch annotations — e.g. `annotation_name`, `annotation_value`, `boolean_literal` — now correctly broadcast); every other shipped grammar regenerates semantically unchanged.

**A group inside a longer sequence** (measured on both backends 2026-12-22, and again on 2026-12-23 after the repair of `ENGINE-UNIVERSAL-SERVICES.189`; the specification's *The Shape of a Rule's Result*, item 3, `ANNOTATION-CONTRACT.4`). In `x := "a" ("b" | "c") -> {f: $1, g: $2}` the annotation directly follows the group's close, but the group is not the whole body or a whole alternative, so the annotation belongs to the whole sequence and `$2` is the group's value: `ac` gives `{"f": "a", "g": "c"}`. The principle above, "the annotation applies to the alternatives inside the just-closed group ONLY when it directly follows the group's close", covers a group that is the whole body or a whole alternative. The group's alternatives take none of the rule's templates, only their default (`$1` for one element, else the sequence): `ab` gives `{"f": "a", "g": "b"}`. The same holds for a group in the middle of a sequence, in a later alternative, or under a quantifier: `l := "[" ("a" | "b")+ "]" -> {items: $2}` gives `{"items": ["a", "b"]}` for `[ab]` (cases `p3a` and `p189a` to `p189d` of `docs/tasks/artifacts/annotation_contract/point_cases.py`). Until `ENGINE-UNIVERSAL-SERVICES.189` (2026-12-23) the template was also applied inside the group's first alternative, so `ab` gave `{"f": "a", "g": {"f": "b", "g": "<invalid_sequence_access>"}}`, and this page asked for the group to be put into a rule of its own. A named rule is still how an alternative gets a template of its own: with `pick := "b" -> "B" | "c" -> "C"`, `r := "a" pick -> {x: $2}` gives `{"x": "B"}` for `ab`.

A companion defect was fixed the same day (`BRANCH-BROADCAST-FIX.3`): a **branch-level `$text`** (MatchedText) inside a *multi-branch* rule used to return the **empty string** — the generated tournament arm rolled the parser position back to the rule start before evaluating the branch's transform, so the `$text` span sliced `start..start`. The branch transform is now evaluated before that rollback, so branch-level `$text` returns the exact matched span. `$text` is the only transform form that reads the parser position; object/array/property transforms read the captured content and were never affected.

## Phase 2: Eliminate Stringification Roundtrips In Return-Annotation Transforms (retargeted)

### Earlier framing was wrong

An earlier framing said return + semantic annotations had drifted to a "post-parse transform" applied by `UnifiedReturnAST::parse_generated_return_annotation` walking a generic `ParseNode` tree at parse time, and that Phase 2 had to "restore inline application." A direct read of the codebase shows that framing is wrong:

- Return annotations are already applied inline at runtime. [rust/src/ast_pipeline/ast_based_generator.rs](../../../rust/src/ast_pipeline/ast_based_generator.rs) emits `result = #transform;` directly inside each rule's parse function whenever the rule carries a return annotation, with the transform tokens produced by [rust/src/ast_pipeline/ast_return_transform.rs](../../../rust/src/ast_pipeline/ast_return_transform.rs).
- `UnifiedReturnAST::parse_generated_return_annotation` is a build-time parser of annotation source text (e.g. `-> $1.foo`); it runs during PGEN code generation, not during downstream input parsing.
- Semantic annotations already use a typed structured carrier (`UnifiedSemanticValue` / `SemanticRuntimeValue`) — they do not carry an analogous problem.

The earlier framing also claimed PGEN-RGX-0073 closure depended on "moving annotations inline for the regex grammar." That claim was retracted after a direct check: `generated/regex_parser.rs` currently has zero hits for `json_obj`, `serde_json::to_string`, or `serde_json::json!(`, and the `parse_regex` / `parse_piece` functions emit raw `ParseContent::Quantified(...)` / `ParseContent::Sequence(...)` with no `result = #transform` step. The regex grammar's two object-literal annotations (`-> {type: "regex", pattern: $1}` and `-> {type: "piece", atom: $1, quantifier: $2}`) are silently dropped at codegen for that grammar today. Whatever the dominant cost in the regex parser is, it is not a stringification roundtrip — that code is not present in the regex parser at all.

### What is actually wrong

The real defect is in how return-annotation object literals and property/array access are carried at runtime in the generated parsers that *do* emit transforms (notably `generated/return_annotation_parser.rs`):

- [`generate_object_transform`](../../../rust/src/ast_pipeline/ast_return_transform.rs) builds a `serde_json::Value` then `serde_json::to_string`s it and wraps the resulting `String` in `ParseContent::TransformedTerminal(String)`. From that point on the shaped value lives as JSON-encoded text inside a string variant.
- [`generate_property_access`](../../../rust/src/ast_pipeline/ast_return_transform.rs) deserialises that string back into `serde_json::Value`, looks up a property, and re-stringifies before wrapping again. Each property access pays serialise → parse → serialise.
- [`generate_array_transform`](../../../rust/src/ast_pipeline/ast_return_transform.rs) builds a `ParseContent::Sequence(Vec<ParseNode>)` with synthetic `element_N` rule names and zero spans, which is a different shape than the JSON-string carrier and does not compose cleanly with property access.
- `parse_content_to_string` falls back to `format!("{:?}", other)` (Debug formatter) for any non-trivial `ParseContent`, so structured shapes degrade silently into Rust Debug strings rather than failing visibly.

That serialise/parse/serialise roundtrip — and the Debug-format fallback — is the "stringification nonsense" Phase 2 retargets to remove.

### What Phase 2 now does

Phase 2 introduces a typed structured carrier in `ParseContent` so return-annotation transforms operate on values, not on serialised strings.

1. Extend `ParseContent` with a typed structured variant (e.g. `Json(serde_json::Value)`).
2. `generate_object_transform` builds `serde_json::Value::Object(...)` directly and wraps it as the new variant. No `to_string`.
3. `generate_array_transform` builds `serde_json::Value::Array(...)` and wraps it as the new variant. The synthetic-`ParseNode` array shape is no longer needed for array literals (it remains for sequence captures the grammar already produces).
4. `generate_property_access` and `generate_array_access` operate in place on the typed value (`value.get(prop)` / `value.get(idx)`). No `from_str`, no `to_string`.
5. `parse_content_to_string` is rewritten to handle the typed variant explicitly, and the `format!("{:?}", other)` Debug fallback is removed in favour of structured handling.
6. `parse_full_<entry>_typed` (M1's seam) returns the typed value directly rather than `serde_json::to_value(&node)`-wrapping a string-encoded tree.

Semantic annotations are out of scope of this work — they already use a typed carrier and are not affected.

### What this phase is not

- It is not a "move post-parse to inline" phase. Inline application is already in place.
- It is not on the critical path for PGEN-RGX-0073 closure as currently understood. The regex parser does not carry the stringify roundtrip today, so removing it cannot directly speed regex parsing. It is, however, a precondition for any future typed-shape API on regex, because turning the dropped annotations on without first fixing the carrier would just import the stringify cost into regex.
- It is not a `serde_json::Value` lock-in for the public API. `parse_full_<entry>_typed` keeps its `ParseResult<serde_json::Value>` signature; only the internal carrier changes.

### Separate defect surfaced during this investigation

The regex grammar declares object-literal return annotations that never reach the generated regex parser. That is a silent codegen drop, separate from the stringification work, and it is not closed by Phase 2 alone. It is tracked as a follow-up to investigate after the typed carrier lands.

### Commit cadence

Phase 2 lands in two commits:

1. Documentation retarget — replaces the wrong "post-parse" framing across the book chapter, live tracker, and continuity docs. No code or test changes.
2. Code change — introduces the typed structured carrier, rewrites the affected codegen helpers, regenerates the affected tracked parsers, and adds a focused differential test that asserts byte-identical wire-JSON output for the existing return + semantic annotation contract corpora before and after the change.

The earlier M1 commit (`4450b93`) remains useful: the typed-entry-skeleton flag (originally `--inline-annotations`, renamed in slice 4 to `--emit-typed-entry-skeleton` for honesty about its scope) and the `parse_full_<entry>_typed` skeleton are the right seam for surfacing the typed value through the public API; only the Phase 2 narrative attached to that commit was wrong.

## Primary Source Docs

- `docs/reference/PGEN_ANNOTATION_NORMATIVE_SPEC.md`
- `docs/reference/PGEN_LINTER_ENABLEMENT_ROADMAP.md`
- `docs/reference/PGEN_COMPILER_ELABORATOR_ENABLEMENT_ROADMAP.md`
- `docs/RETURN_ANNOTATIONS_REFERENCE.md`
- `docs/contracts/PGEN_RETURN_ANNOTATION_PARSER_INTEGRATION_CONTRACT.md`
- `docs/contracts/PGEN_SEMANTIC_ANNOTATION_PARSER_INTEGRATION_CONTRACT.md`
- `README.md`
