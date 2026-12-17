---
id: ebnf-supported-vs-aspirational-constructs
topic: grammar-authoring
title: "Which EBNF constructs PGEN has — the meta-grammar lists them all, and the generator acts on each"
answers:
  - "which EBNF constructs does PGEN actually support"
  - "is parametric_rule / template_instantiation / lexer_mode / grammar inheritance / import implemented in pgen EBNF"
  - "does pgen EBNF support except / case control ~ / named captures / error productions / semantic predicates {? ?} / action blocks"
  - "why is a construct refused in my pgen grammar"
  - "is the @N% probability quantifier implemented"
  - "how do I weight the alternatives of a rule for the sample generator"
  - "why does [a-z] not match a character class in my pgen grammar"
  - "what does element-level [ ... ] mean in a pgen EBNF rule"
  - "which rule operators := ::= = :- does pgen accept"
  - "what terminals and built-in matchers does pgen EBNF support (any_char ascii_char)"
  - "how do I declare the comments of a language in a pgen grammar"
date: 2026-12-16
status: current
tags: [ebnf, meta-grammar, codegen, grammar-authoring, no-drift, ebnf-frontend, supported-surface]
evidence: >-
  "grammars/ebnf.ebnf v2.1 (LANG-CAPABILITY-AUDIT.10.13 to .10.22, PGEN-REGEX-PCRE2-0103): the constructs the generator never
  acted on were removed, the ones in use that it did not know were added, and its parser decides on every grammar load which
  file is a grammar. The two unit tests of rust/src/ebnf_frontend.rs hold a list of refused texts and a list of accepted ones."
reverify: "grep -n '^[a-z_]* :=' grammars/ebnf.ebnf | head -80; cargo test --features 'generated_parsers ebnf_dual_run' --lib ebnf_frontend"
---

## The fact

**`grammars/ebnf.ebnf` is the list.** What it accepts, the generator acts on; what it does not accept, the generator refuses,
with the line. Until 2026-12-16 the file described many constructs that nobody had built, and a grammar that used one was read
in some other way or failed later without a useful message.

- **In the notation:** the four rule operators (`:=` `::=` `=` `:-`, interchangeable); string, character, raw and regex
  literals; the built-in matchers `any_char` / `builtin_any_char` and `ascii_char` / `builtin_ascii_char`; the quantifiers
  `?` `*` `+` `{n}` `{n,m}` `{n,}` `{,m}`; lookaheads `&` and `!`; groups `( … )`; optional `[ … ]`; weights `@N%` in
  front of an alternative; return templates `-> …`; `include(…)`, `include_file(…)`, `include_dir(…)`; annotations `@name: …` above a
  rule and inside it; the lexical restrictions `[> … ]` / `[>! … ]` ([[lexical-follow-restrictions]]).
- **Facts of the language that a grammar declares**, because the engine knows none: its comments (`@comments:`), its white
  space (`@whitespace_characters:`, `@whitespace_sensitive:`), the spelling of a character by its number
  (`@character_spellings:`), its profiles.
- **Not in the notation**, refused: `except`, case control `~` / `~i`, named captures `name:pattern`, parametric rules
  `rule[…]`, templates `rule<…>`, lexer modes, `extends`, `import`, `error` / `sync` / `skip` / `panic` productions, semantic
  predicates `{? … ?}`, action blocks `{ … }`, an `epsilon` keyword, flags behind a regex literal. Use `@predicate` to gate a
  rule, `include(…)` to compose grammars, `""` for an empty alternative.

A weight `@N%` steers the sample generator only; the parser reads the alternatives as before. The weights of one rule add up
to 100, and alternatives without one share the rest.

## The `[ … ]` trap

In a rule, `[ … ]` means **optional**: the frontend turns it into `( … )?`. It is **not** a character class. A class stands
**inside a regex literal** (`/[a-z]/`), and in a return template `[ … ]` is an **array**.

## Where it is written for grammar authors

`docs/ebnf_parser_book/`: the table in `rules-and-expressions.md` and the `[ … ]` section of `terminals.md`.

Related: [[ebnf-frontend-architecture]], [[ebnf-self-hosting-what-it-means]], [[ebnf-single-source-of-truth]],
[[lexical-follow-restrictions]], [[pgen-parsing-model]].
