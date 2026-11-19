# Grammar Reference — Every Rule, Derived from the EBNF

This chapter lists **every rule** of `grammars/systemverilog_preprocessor.ebnf`, the grammar this parser is generated
from, so a downstream consumer can see everything the parser offers: each directive and line form, each lexical piece,
each profile-gated form and each typed AST shape. [Top-Level Rules](rules-top-level.md) is the curated companion: it
groups the shapes a walker dispatches on and explains them. This page is exhaustive and explains nothing it cannot
derive.

## How this page is kept true

Everything between the `BEGIN DERIVED` and `END DERIVED` markers below is **generated** from the grammar's raw AST,
which is what the code generator reads, **each time this book is built**. The page's source in Git holds only the two
marker lines; the book's preprocessor (`scripts/mdbook_derived_blocks.py`) runs
`scripts/report_grammar_reference.sh systemverilog_preprocessor --markdown` between them. So the page you read describes the grammar the
book was built from: a grammar edit is here on the next build, with nothing to re-derive by hand.

The writer reads the grammar through the debug `ast_pipeline` binary. A checkout that has not built it shows a notice in
place of the rules; the published site builds the binary first and is not published without them. The parser book
gate checks that the block is empty in the page's source, that the book runs the preprocessor, and that the block
renders wherever the binary exists.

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
<!-- END DERIVED -->
