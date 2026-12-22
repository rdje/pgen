# Grammar File Structure

A PGEN grammar is a plain-text `.ebnf` file. At the top level it is a sequence of **rules**, optionally
interleaved with **include directives**, **semantic annotations**, **comments**, and **whitespace**
(`grammars/ebnf.ebnf`, rule `grammar_file`). Rule order does not affect **name resolution** — every rule
name in the file is in scope for every other rule, so you may reference a rule defined further down. It
does, however, decide one thing, and it is the most important thing in the file: **the entry rule**.

## The entry rule — declare it with `@entry: true`

A grammar's **entry rule** (start symbol) is where parsing begins. Everything follows from it:
reachability analysis, the linter's dead-rule verdicts, certificate coverage and the emitted `parse()`
all anchor on it.

**Declare it by attaching `@entry: true` to the rule itself:**

```ebnf
statement := "a" ";"        # helper rules may live wherever reads best

@entry: true
program := statement+       # ← this rule is the entry
```

The rule is identified by **what the annotation is attached to**, so the payload is just `true` — it
does not name the rule. (A payload is required because PGEN's annotation syntax always takes one; see
[Semantic Annotations](semantic-annotations.md). A bare `@entry` with no payload is *silently ignored*,
so always write `: true`.)

> **A main EBNF file shall contain one and only one `@entry: true`, attached to the proper rule.**
> Declaring it on two rules is a hard error naming both. Writing it *inside* a rule body (branch-start
> or mid-sequence) is also a hard error — it marks a whole rule, so it belongs directly above one.

### Why it is required, and not merely recommended

`@entry: true` is **mandatory**: a main EBNF file with no declaration is rejected at load with a
message telling you what to add. PGEN used to fall back to "whichever rule appears first in the file",
and that fallback is exactly the hazard:

```ebnf
# ✅ entry is `program` — the parser parses a whole program
program := statement+
statement := "a" ";"
```

```ebnf
# ⛔ SAME two rules, reordered — the entry silently became `statement`.
#    The parser accepted exactly ONE statement; `a;a;` was REJECTED at position 2,
#    and NOTHING reported it: `unreachable_rules=0`, exit 0.
statement := "a" ";"
program := statement+
```

An unreferenced rule such as `program` counts as a *root*, so it was never flagged as unreachable —
moving a helper rule above your start symbol changed the language your parser accepted, silently. That
cost a full investigation before the cause was found. Declaring the entry removes the failure mode
**by construction**: rule order carries no meaning again, which is how EBNF is supposed to work.

### Checking, and overriding, the entry

`--lint-grammar` reports the resolved entry rule:

```text
$ ast_pipeline grammars/mine.ebnf --lint-grammar
grammar lint: 'mine' (2 rules) — left_recursive=0 …
  [info] entry rule 'program' — declared via `@entry: true`
```

and a grammar that declares none never gets that far:

```text
$ ast_pipeline grammars/undeclared.ebnf --lint-grammar
Error: grammar 'undeclared': no entry rule is declared. A main EBNF file must contain
one and only one `@entry: true`, written directly above the rule where parsing starts:

    @entry: true
    program := …
```

`--entry-rule RULE` (on `ast_pipeline` and `parseability_probe`) parses from an **alternate** start
symbol and **takes precedence over a declared `@entry`**. It is an out-of-band override for probing and
for entry-relative inspection — not the normal way to select the entry. Naming a rule the grammar does
not define is a hard error, not a silent fallback.

Certificate coverage also prints `entry='…'` on its headline and flags rules with no reach path from it —
but it verifies witnesses through a real generated parser, so it only runs for a **registered** grammar
and refuses an arbitrary `.ebnf` with `no generated parser is registered for grammar '…'`.

See also [Includes](includes.md), where the same rule is what stops an included file from re-rooting your
grammar: main-file rules are always spliced first.

## A rule

The core unit is a rule definition (`grammars/ebnf.ebnf`, rule `rule_definition`):

```ebnf
rule_name  :=  expression  -> return_annotation
```

- `rule_name` is an identifier matching `[a-zA-Z_][a-zA-Z0-9_]*`.
- `:=` is the rule operator (see below).
- `expression` is the rule body — terminals, rule references, ordered choice, sequences, quantifiers,
  grouping (see [Rules and Expressions](rules-and-expressions.md)).
- `-> return_annotation` is **optional**; when omitted, the rule returns its body under the
  [implicit / passthrough policy](return-policy.md).

A rule may be preceded by one or more `@…` [semantic annotations](semantic-annotations.md) that steer how
it is generated:

```ebnf
@emit_fact: { kind: type_name, name: $3 }
type_declaration := "typedef" data_type identifier ";"
```

## Rule operators

PGEN's EBNF frontend accepts **four** rule operators, and treats them as **interchangeable** at parse time
(`rust/src/ebnf_frontend.rs`). The semantic distinctions some EBNF dialects attach to them are *not*
modelled — pick one and be consistent within a grammar.

| Operator | Name | Used by shipped grammars |
| --- | --- | --- |
| `:=` | standard EBNF assignment | dominant — e.g. ~1480 rules in `grammars/systemverilog.ebnf` |
| `::=` | alternative assignment | yes — 8 rules in `grammars/systemverilog.ebnf` |
| `=` | simple assignment | yes — `grammars/regex.ebnf` (e.g. `control_escape = "c" any_char -> …`) |
| `:-` | Prolog-style assignment | accepted; not used by a shipped grammar |

The convention across most of the tracked grammars is `:=`; `grammars/regex.ebnf` consistently uses `=`.
Both are equally valid.

## Comments

Comments are ordinary top-level content and may appear between rules or at the end of a line:

```ebnf
# line comment (hash form)
// line comment (slash form)

/* block comment */
```

The hash form (`#`) is by far the most common in the tracked grammars; the shipped grammars use it for the
header banners and per-rule rationale you see throughout `grammars/*.ebnf`.

A line comment may stand anywhere, inside a rule too: behind an element, behind the `|` at the end of a line, or on a line of its own
between two alternatives. A block comment stands **between** rules: it starts in the first column of a line, ends the rule above it,
and nothing but a line comment may follow its `*/` on that line. It may hold whole rules, which is how a rule is switched off:

```ebnf
number := /[0-9]+/
/* not yet:
hex_number := /0x[0-9a-f]+/
*/
name := /[a-z]+/
```

A block comment inside the body of a rule is refused. These are the comments of a grammar file; what a comment looks like in the language you
describe is said with [`@comments`](semantic-annotations.md#comments--comments).

## Whitespace

Whitespace (spaces, tabs, newlines) separates tokens and is otherwise insignificant at the grammar-author
level — a rule may span multiple lines, and alternatives are commonly laid out one per line for
readability:

```ebnf
rule_operator := (
    ":=" |
    "::=" |
    "=" |
    ":-"
)
```

> Whitespace *inside the language you are describing* is governed by the grammar's **layout policy**.
> By default a generated parser is whitespace-INSENSITIVE: it automatically skips layout (white space, and the
> comments that the grammar [declares](semantic-annotations.md#comments--comments)) before each string terminal and regex token, and consumes
> trailing layout after the entry rule — so `start := "a" "b"` accepts `a b` out of the box. A
> whitespace-SENSITIVE language (regex is the canonical example: every space is a literal atom) opts
> out with the grammar-level [`@whitespace_sensitive` directive](semantic-annotations.md#layout-policy--whitespace_sensitive).
> Grammars can additionally thread an explicit `trivia` rule through their sequences when they need
> the skipped layout to be *visible* in the AST or to control it rule-by-rule.

## Includes and annotations at the top

Include directives and grammar-level semantic annotations conventionally sit near the top of the file:

```ebnf
# pull in shared rule files
include("tokens", "expressions")

# a grammar-level declaration: what a comment looks like in the language described here
@comments: [ { open: "//" }, { open: "/*", close: "*/" } ]
@entry: true
source_text := item+
```

See [The Include System](includes.md) for composition and [Semantic Annotations](semantic-annotations.md)
for the directives.

## Where a rule ends

Nothing closes a rule. It ends where the next item of the file begins, and every item begins in the **first column** of a line: a rule header
(`name :=`, `name ::=`, `name :-` or `name =`), an annotation line (`@name: …`, `[> … ]`), an include directive or a block comment. So the
continuation of a rule may stand in any column as long as it does not look like one of these, and two rules never share a line:

```ebnf
choice := "a"
| "b"                 # fine: a bar begins no item
  | "c"

first := "a"
  second := "b"       # refused: a header that does not start in the first column
```

Text that belongs to no rule is refused with its line number, and so is an annotation with no rule below it:

```text
line 7: `stray words` belongs to no rule: a rule (`name := …`), an annotation (`@name: …`, `[> … ]`), an include directive and a
comment start in the first column
```

Until 2026-12-16 such a line was skipped without a word, and a rule could lose the rest of its body to one wrong character.

`grammars/ebnf.ebnf` writes the same knowledge as a lookahead, in the rule `sequence_step`. Until 2026-12-16 a directive
`@stop_at_rule_boundary` asked the engine for it, so every generated parser carried a helper that knew EBNF's own rule header. The
directive is gone (`ENGINE-UNIVERSAL-SERVICES.161`).

## Two readers and one definition

A grammar file is read twice. The reader written by hand (`rust/src/ebnf_frontend.rs`) makes what the generator works on. Then the parser that PGEN
generates from `grammars/ebnf.ebnf`, the definition of the notation in the notation itself, reads the file and every file that it includes; if it
refuses one, the generator refuses the grammar:

```text
grammars/ebnf.ebnf, the definition of the notation, does not accept 'mine.ebnf': … (line 3: `) c`)
```

A gate compares what the two readers make of each grammar in the repository, token by token, and allows no difference. So `grammars/ebnf.ebnf` can be
trusted when this book leaves a question open: what it does not describe is not in the notation.

Only someone who changes the notation itself meets a disagreement: while a new construct is being added, the parser in hand comes from the
older `ebnf.ebnf`. `PGEN_EBNF_FRONTEND_REQUIRE_GENERATED_VERIFY=0` turns the refusal into a warning for that step, and
`make -C rust reseed_ebnf` does it.
