---
id: a-grammars-raw-ast-is-statements-and-unescaped-literals
topic: codegen-and-build
title: A grammar's raw AST is a list of STATEMENTS with UNESCAPED literals — a renderer that keys on the rule name or writes a literal raw is wrong on some grammar
answers:
  - "why does my grammar reference page show the same rule twice"
  - "how does the raw AST represent a rule written as several name := statements"
  - "why does the rule count of a grammar differ between the raw AST and the grammar's names"
  - "my derive-and-diff check reports a difference but the unified diff shows zero changed lines"
  - "how are quoted string literals with backslash escapes stored in the raw AST"
  - "why does the generator's return-annotation inventory count more annotations than the -> in the grammar"
  - "how do I render a PGEN grammar back to EBNF from --emit-raw-ast-json"
tags: [raw-ast, ebnf, rendering, books, derived-docs, instruments, parser-book-lockstep]
date: 2026-11-04
status: current
evidence: >-
  PARSER-BOOK-LOCKSTEP.2 (`PGEN-PARSER-BOOK-LOCKSTEP-0001`). The first derivation of the nine other books by
  `scripts/report_grammar_reference.sh` found three defects at once. (1) grammars/json.ebnf writes `value` as 7
  statements and grammars/rtl_const_expr.ebnf writes `unary_expr` as 5, so the raw AST holds 19 entries for
  json's 9 rules and 56 for rtl_const_expr's 48, and the page repeated headings. (2) grammars/regex.ebnf's
  `whitespace` literals `'\r'`, `'\f'`, `'\v'` arrive as raw control characters; written raw, the carriage
  return read back as a newline, and tier 2 reported "0 diff lines". (3) The page counted 223 `->` in regex
  where `generated/regex_return_annotations.json` lists 240: one annotation over a group of alternatives is one
  entry per branch there (`short_prop_letter` 1 → 14, `ascii_restrict_modifier` 1 → 5).
reverify: "bash scripts/report_grammar_reference.sh --self-test   # the arms 'a rule written as two statements is ONE entry…' and 'a control character is escaped as the grammars write it…' pass; bash scripts/check_parser_book_lockstep.sh  # all 10 books OK"
---

**`ast_pipeline GRAMMAR --emit-raw-ast-json` emits one entry per `name := …` STATEMENT, not one per rule.** A
grammar may write a rule as several statements, which the frontend reads as alternatives in order. json does it
for 5 of its 9 rules (`value` has 7 statements) and rtl_const_expr for 4 of its 48 (`unary_expr` has 5). The
other eight grammars do not, so a renderer tested on them alone will look right. Group by `rule[0][1]` in order
of first appearance before you count, anchor or link.

**Quoted literals arrive unescaped.** The source `'\\'` is one backslash in the raw AST, and `'\r'` is a raw carriage
return. Rendered back into a page, every character the page cannot carry literally must be escaped the way the
grammars write it (`\r`, `\f`, `\v`, else `\xNN`). A raw CR survives the write but not a read that translates line
endings, and a derive-and-diff then reports a difference that `splitlines()` hides.

**"Annotations" has two units.** One per `->` written in the grammar (the raw AST's `return_*` elements), or one per
alternative an annotation types (the generator's `generated/<grammar>_return_annotations.json`, which the shape
contracts embed). They differ wherever one `->` closes a group of alternatives. Name the unit in every published
count.
