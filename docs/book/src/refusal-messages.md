# What a Refusal Tells You

When a PGEN parser refuses an input, it prints one message. This page says what those messages contain today, how PGEN
measures them, and where they are going. The work that improves them is the task tree `PARSE-DIAGNOSTICS`; its model is
the Rust compiler, whose messages say what is wrong, point at it, and often say how to fix it. PGEN serves any EBNF / PEG
grammar, so it splits the job: the engine gives every grammar the mechanisms, and each grammar gives its language's
knowledge as annotations in its EBNF. The EBNF stays the only source of truth.

## What a message looks like today

Most refusals carry the engine's generic text and a byte offset:

```text
Error: parse_full rejected sample for grammar 'json' on 'bad.json': Backtrack at position 0
[furthest_position=12, +12 bytes deeper than surface position]
```

- **The surface position** (`at position 0`) is where the top-level parse gave up.
- **The furthest position** (`furthest_position=12`) is the deepest byte any alternative reached. It is usually nearer the
  mistake, and it is in every parser's refusal (see [Diagnostic & Debug Toolbox](diagnosing-unknowns.md)).

The SystemVerilog pipeline (`--preprocess`) adds where that byte came from, through the source map:
`[origin=path/to/file.svh:86:16]`.

The SystemVerilog preprocessing service says what is wrong and quotes the standard:

```text
an unterminated string literal at …/sv2v/test/error/string_literal_eof.sv:2 — IEEE 1800-2017 / 1800-2023 §5.9: a string "shall be
contained in a single line unless the newline character is immediately preceded by a \ (backslash)"; …
```

A grammar can also name its refusals with [`@refusal`](annotation-system.md) rules. Their names are read by a second pass,
on request (`--read-refusal`), and the plain `--parse` message does not show them yet:

```text
$ parseability_probe --parse systemverilog_preprocessor bt.sv
Error: … Parser did not consume full input at position 0 [furthest_position=0, +0 bytes deeper than surface position]
$ parseability_probe --read-refusal systemverilog_preprocessor bt.sv
GRAMMAR-REFUSAL: grammar='systemverilog_preprocessor' code='backtick_outside_macro' rule='refused_backtick_text' start=0
end=1 clause="a grave accent introduces a compiler directive or a text macro usage (IEEE 1800-2017 / 1800-2023 §22.2, …)"
```

## How the messages are measured

`scripts/parse_diagnostics_census.py` runs every refused input that is already on disk through `parseability_probe` and
sorts the message it prints on two axes.

**What the message says:**

| class | meaning |
|---|---|
| specific | it says what is wrong, in the language's terms (a family service's message, a named refusal) |
| mechanism | it says what failed in the words of an engine mechanism, such as `whole-input predicate 'has_fact' not satisfied … regex_defined_capture_name`: the facts are there, and the reader has to translate them |
| generic | it is one of the engine's texts that say only where the parse stopped: "Parser did not consume full input", "Backtrack", "Unexpected EOF", "No alternative matched", or "Expected 'x', found 'y'" |
| limit | a resource bound was reached (a depth guard, the span bound): it says nothing about the text |
| other | a timeout or a crash |

**Where it points:** `line_col` (a file, a line and a column), `line` (a file and a line), `byte_offset` (a byte offset
only) or `none`.

Three more readings:

- **Named on request.** For a grammar that declares refusal rules, a generic refusal is asked again with `--read-refusal`.
  If a rule names it, the name exists and the plain message does not give it.
- **The stuck point.** For a generic refusal, the text at the reported position: a word the grammar quotes as a terminal is
  shown as itself, any other word as `<identifier>`, and white space and the end of input by name. The most frequent stuck
  points show which messages users meet most.
- **The distance to a reference position.** Where the population records one, the distance from the reported position to
  it. The PCRE2 corpus does: each failing pattern comes with PCRE2's own "error N at offset K". Where PCRE2 reports an error
  is PCRE2's choice (for a class left open, the end of the pattern), so the reading says how far the two parsers' marks are
  apart, not which one is right.

The populations are the corpora's lane tables (SystemVerilog, VHDL), the preprocessor parser's census and bank, and the
PCRE2 oracle of the regex corpus. A parser with no refused input on disk is listed as `population=none`. The outputs go to
`rust/target/parse_diagnostics_census/` and are never committed.

```text
python3 scripts/parse_diagnostics_census.py all          # every population, one DIAG-CENSUS line each
python3 scripts/parse_diagnostics_census.py self-test    # the classifier on fixed messages, with an arm that must fail
```

The readings of each census are recorded in the `PARSE-DIAGNOSTICS` tree, with the probe they were taken on.

## Where this is going

In the tree's order, after the census:

1. **A message bank**: cases pin the whole rendered message, so no message gets worse unseen.
2. **"Expected here"**, for every grammar with no annotation: at the furthest failure, the terminals and rules that would
   have been accepted, with the text found there.
3. **Refusal rules** for the classes users meet most, in each grammar's EBNF.
4. **Spans at the cause**, with labelled secondary spans ("string opened here").
5. **Hints and explanations**: an optional hint on a refusal rule, with how sure it is (rustc's applicability levels),
   and an explanation per code that each parser's book derives from its grammar.
6. **Several errors per file**, on the [error recovery](error-recovery.md) PGEN already ships, once the first error is right.
