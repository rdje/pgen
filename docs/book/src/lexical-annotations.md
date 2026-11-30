# Lexical Annotations — the 4th pillar (surface faithfulness)

> **Status: landing incrementally** (tree [`LEXICAL-ANNOTATIONS`]). The derived obligations (A
> intra-token anchor honouring, B inter-token boundary separation) and the **before-rule declarative
> follow-restriction** `[> … ]` / `[>! … ]` are implemented and consumed by the stimuli generator (see
> *Notation* and *What the generator does with it* below). Still to come: the inline (per-element) form
> and the cross-grammar verification sweep. *Lexical annotations* is the preferred name; *layout
> annotations* is an accepted synonym.

## Three pillars describe the tree; a fourth describes the text

PGEN describes a language with three declarative pillars you have already met:

| Pillar | Governs | Direction |
|---|---|---|
| **EBNF grammar** | structure — which token sequences are valid | text → tree |
| **Return annotations** | structure → data — the AST/output shape | tree → data |
| **Semantic annotations** | meaning — types, scopes, the store | tree ⟷ meaning |

Together they pin down the **tree** and what it *means*. But they say nothing about how that tree turns
back into **characters** — how tokens are separated, where a newline is mandatory, how layout works.
That is a distinct, fourth concern:

> **Lexical annotations** govern **surface faithfulness**: the characters emitted must **re-lex (and
> re-parse) to exactly the tokens they were meant to be.**

## Why you only notice it when generating

Parsing never seems to need this, because the lexer uses **maximal munch** (it always takes the longest
match). That is *why* `endprogrammodule` is read as one identifier, not `endprogram` followed by
`module` — and the parser handles all of this automatically.

**Generation is the inverse, and it has no maximal munch to lean on.** When PGEN's stimuli generator
turns a tree back into text, it must *actively* insert enough separation that the result re-lexes to the
tokens it intended. If it doesn't, it produces text that is no longer valid:

```text
# the generator meant two tokens: `endprogram` then `module`
endprogrammodule          # ✗ lexes as ONE identifier — the keywords fused

# the generator meant a comment, then `;` to be parsed
timeunit 1 ps //note ;    # ✗ the // comment with no newline swallows the `;` to end-of-line
```

Both are valid *trees* that render to *invalid text*. Pillars 1–3 cannot prevent this; the lexical
pillar is what does.

So, in one line: **lexical annotations can steer both parsing and generation, but in PGEN today they
are needed for generation far more often.** The constraints are a property of the lexical interface that
*both* directions cross — the same kind of rule can disambiguate parsing (as it does in scannerless
parsers) and enforce faithful rendering in generation. PGEN's parser simply already covers most of its
side automatically (maximal munch), while the generator has no such discipline — so generation is where
they bite today. Parsing also *verifies* the result: the certificate-coverage gate re-parses every
generated sample, so a faithfulness violation is caught immediately. Today: enforcer = the generator;
honourer + verifier = the parser.

## The shape of the solution (being designed)

The goal is a single invariant, handled generally and parser-agnostically — never as a per-case patch:

> `render(t)` must re-lex/re-parse to `t`.

Most of it can be **derived automatically** from the token definitions the grammar already contains
(the generator can tell, from two adjacent tokens' regexes, whether they would fuse or whether a
comment needs a real newline, and insert the minimal separator). A small **declarative follow-
restriction** annotation will cover the rare cases derivation cannot infer — that declarative surface is
"lexical annotations" proper. The existing `enforce_word_boundary_spacing` behaviour is an early,
single-case prototype of this pillar and will be subsumed by it.

This is grounded in established work — maximal-munch lexical disambiguation and SDF2 *follow
restrictions* on the parsing side, and Oppen/Wadler unparsing (pretty-printing) on the generation side;
see the tree's [SOTA research synthesis](../../tasks/LEXICAL-ANNOTATIONS-research-synthesis.md).

## Notation

When derivation can't infer a boundary rule, you declare it. A lexical annotation sits **above the
rule** (like `@…` directives) and reads:

- `[> LIST ]` — the rule's token **must be followed by** one of `LIST`.
- `[>! LIST ]` — the rule's token **must not be followed by** any of `LIST`.

`LIST` is one or more **items**, each a `/regex/` or a `"string"`, freely mixed and separated by
whitespace and/or commas; the list is a **union** ("any of these"). The enclosing `[ … ]` bounds the
list. (`[< … ]` / `[<! … ]` are reserved for "preceded by", should a grammar ever need lookbehind.)

```ebnf
[>! /\w/]                        # an identifier must not be followed by another word char
identifier := /[A-Za-z_]\w*/

[> /\n|$/]                       # a line comment must be followed by newline-or-EOF
line_comment := /\/\/[^\n]*(\n|$)/

[>! "(", "[", /\d/]              # this token must not be directly followed by ( or [ or a digit
some_token := /.../
```

Although `[ … ]` is also "optional" inside a rule *body*, `[>` / `[>!` is unambiguous: no rule
expression can begin with `>`, so `[>` is never an optional. Most grammars need **no** lexical
annotations at all — the regex-derived rules cover the common cases; this is the explicit escape hatch
for the rest.

## What the generator does with it

A before-rule directive binds the **rule that immediately follows it** (exactly like a `@…` directive —
see [Annotation reference][annot-binds]). The directive is recorded per-rule, so the stimuli generator
can consume it (per-rule and per-branch annotations are generator-visible; per-element ones are not).

- **`[>! LIST ]` (forbid)** is enforced during generation. Whenever the generator emits the rule's
  surface, it **self-terminates** that surface with the *minimal* separator the forbidden set cannot
  absorb — a single space, escalating to a newline only if a space would itself be a forbidden follow.
  Because the separator is baked into the rule's rendered text before anything is appended after it, the
  rule's last token can never fuse with whatever comes next, no matter how the surrounding rules
  concatenate. This is what lets a grammar forbid a *distinct-longer-token* fusion that derivation
  cannot infer — e.g. a fixed literal `<` immediately followed by another `<` becoming `<<`:

  ```ebnf
  [>! "<"]            # the `<` token must never be directly followed by another `<`
  lt := "<"
  #  doc := lt lt   →  "< <"  (faithful)   rather than   "<<"  (a different token)
  ```

  A real consumer: every SystemVerilog-preprocessor directive keyword regex ends in `\b` (so the
  keyword is one token), and each keyword rule carries `[>! /\w/]` to stop the generator fusing
  the keyword with the following `macro_name` — the emitted directive keeps a separator and still
  re-lexes as the directive it was meant to be:

  ```ebnf
  [>! /\w/]
  kw_define := /`define\b/      # emit  `define FOO   — never  `defineFOO
  [>! /\w/]
  kw_ifndef := /`ifndef\b/
  ```

  Consecutive before-rule directives like these each bind their **own** following rule — a
  directive line never folds into the previous rule's body — so adjacent rules can be annotated
  independently.

  **A forbid restriction costs the parse nothing** (since `ENGINE-UNIVERSAL-SERVICES.121` L6,
  2026-11-10). The parser generator does not read it, and the rule it sits on is planned exactly as
  the same rule without it. Before that change the planner kept such a rule out of the fused graph,
  and the SystemVerilog preprocessor's parse does 6 % to 10 % less work now that its 37
  restrictions no longer do that. So declare one wherever generation needs it; there is no parse-speed reason to
  avoid it.

- **`[> LIST ]` (require)** is recorded for the **parsing** direction (follow restrictions also
  disambiguate scannerless parsing). Generation performs no insertion for it: faithfulness violations
  come from *fusion* (which `forbid` prevents), and the generator cannot force a *successor* token
  locally. So `require` is carried and available, but a documented generation no-op today. The
  planner still keeps a rule with a `require` restriction out of the fused graph, as it did before
  L6: no parser enforces one yet and no shipped grammar declares one, so that choice is unmeasured.

### Atomic lexical tokens stay fused (no internal spacing)

Word-boundary spacing exists to keep two *separate* tokens from fusing (`endprogram` + `module` →
`endprogrammodule`). But some rules **are themselves a single lexical token** assembled from
character-level pieces — a `name`, a run of `digits`, a hex/octal escape payload. Those must **not**
have their own characters separated, and must **not** be split from an adjacent character of the same
token. The generator reads this straight from the rule's **declared return shape** — no extra
annotation. A rule is treated as **one atomic lexical token** when either:

- its return is **`$text` / `$0`** (the whole matched span returned as one string), or
- it carries a **`@transform`** directive (the matched span parsed into a scalar).

While such a rule is generated, every internal word-boundary separator is suppressed; and a token that
*references* such a rule fuses with a preceding word character instead of being separated from it:

```ebnf
name = ( letter | '_' )( letter | digit | '_' )*  -> $text   # one token → "abc", never "a b c"

@transform: str::parse::<usize>().unwrap_or(0)
digits = digit+                                              # one token → "12", never "1 2"

hex_escape = "x" hex_escape_short_payload  -> { kind: "hex" }  #        → "x41", never "x 41"
```

This is what makes the regex stimuli generator emit PCRE2-faithful constructs like `(?P=name)`,
`(?(R1)…)`, and `\xAB` rather than the space-broken `(?P=na me)` / `(?(R 1)…)` / `\x AB` that the
parser would reject. It needs no notation — a rule that already declares `$text`/`$0`/`@transform`
declares, by that very fact, that it is one token.

**When the grammar itself writes a token's terminator, declare the token.** A terminal whose pattern
could absorb more characters (it ends in an open class such as `[^ \t\r\n]+`) gets a separating space
from the generator, so that the next token cannot fuse onto it. If the grammar's next element *is* the
terminating white space, the text then holds two, and in a grammar where white space is a token two
can mean something else. The SystemVerilog preprocessor grammar had this: an escaped macro name, then
a rule that is exactly one white-space character, then `(`. With two spaces the grammar reads a macro
without a parameter list. The remedy is the declaration above: the name's text became a rule returning
`$text`, and the generator writes nothing after it.

```ebnf
name_then_list := name_text one_space "(" …
name_text      := /\\[^ \t\r\n]+/ -> $text     # one token: no separator is added after it
one_space      := /[ \t]/
```

The generator's own rule here is under review (`ENGINE-UNIVERSAL-SERVICES.124`): it adds that space
without looking at what the grammar writes next whenever the token ends in a character other than a
letter, a digit or `_`.

### Literal steering hints participate in boundary tracking

Literal steering hints (`@sample` / `@probe_sample`, both rule-level and branch-local) short-circuit
ordinary generation and return their text directly — bypassing the terminal-render paths that track the
emitted tail's word-shape. Until 2026-06-10 that left the boundary tracker consulting **stale** state
after every hint render, so two adjacent hint-emitted items could fuse their boundary keywords even with
faithfulness ON:

```text
# two `source_text_item`s, each emitted via a branch-local @sample:
program p; endprogramprogram p; endprogram   # ✗ `endprogram`+`program` fused — the parser rejects it
program p; endprogram program p; endprogram  # ✓ what faithfulness must produce
```

This is fixed: a hint render now records its **tail word-shape** like any other emitted terminal, so the
join rule separates a fusable tail keyword from a following word character. Because a hint can span
several tokens (`"program p; endprogram"`), the tail terminal is approximated as the trailing maximal
word-character run: a hint ending in a non-word character (`"wire a;"`) is not fusable; a trailing word
run that is the whole hint (`"endprogram"`) or is preceded by whitespace (`"… ; endprogram"`) is a free
token that separates; a word run glued to a structural character (`"(?(R"`) is treated as a fragment of a
structural literal and stays adjacent to its argument — the same convention the join rule already uses
for quoted-string literals.

### Multi-token regex terminals participate the same way

Hints are not the only renders that span several lexical tokens: a grammar can model a whole multi-token
construct as **one regex terminal**. The canonical case is the VHDL physical literal,
`/[0-9][0-9_]*…[ \t\r\n]+(?:fs|ps|ns|us|ms|sec|min|hr)\b/`, which renders text like `8 min` — a number,
whitespace, and a unit name in a single terminal. Until 2026-06-10 the tail word-shape of such a render
was recorded with a whole-string check, which read `8 min` (it contains a space) as non-fusable — so the
join rule never fired and a following keyword fused with the unit:

```text
signal x : t range 8 minto 5;    # ✗ `min`+`to` fused — the parser rejects it
signal x : t range 8 min to 5;   # ✓ what faithfulness must produce
```

This is fixed with the same trailing-word-run approximation used for hints: a multi-token terminal render
whose trailing word run is preceded by whitespace has a **free, fusable tail token**, and the join rule
separates it from a following word character. The whole VHDL keyword family that follows physical
literals (`to`, `downto`, `then`, `and`, `or`, …) became generator-reachable in one step from this fix.

### Discarded render attempts are transactional

The boundary tracker's state (the emitted tail's word-shape) is a per-render record — and like every
per-render record in PGEN, it must be **transactional across speculative work**. The generator tries
alternatives: an ordered-choice branch that fails deeper, a repeat count whose iteration fails, a
relational attempt that violates its constraint. Each discarded attempt may have rendered partial text
before failing, and until 2026-06-11 that partial's tail state **leaked** into the kept derivation. The
visible failure shape was a skipped separator before a keyword that follows an identifier — the
discarded partial (say, a lone `.` from an abandoned `(dot identifier)*` iteration) said "non-fusable
tail" while the *kept* tail was a fusable identifier, so the join rule stayed silent:

```text
function f return pkg.typis    # ✗ `typ`+`is` fused — the kept tail was `typ`, but a discarded
                               #    iteration's `.` had overwritten the tracker state
function f return pkg.typ is   # ✓ what faithfulness must produce
```

A 16-seed VHDL certificate-coverage sweep measured this class at 14 failing samples / 16 seeds — 13 of
the 15 fusion sites being exactly `<identifier>`+`is`, the other two `<identifier>`+`generate` — and a
single inserted space flipped every sample to PASS. The fix mirrors the engine's standing
transactional-record rule (semantic facts, coverage records, now the boundary tracker): the tracker
state is captured when a choice point is entered and restored whenever an attempt is discarded, so the
kept derivation's tail is always what the tracker describes. Winning attempts keep their own state;
grammars without discarded attempts are byte-identical.

### Whitespace runs need no separator

A greedy run of a **whitespace-only** class (e.g. inline trivia `[ \t]+`) is never given a trailing
anti-fusion separator: whitespace already separates whatever token follows, so there is nothing to fuse.
This matters for **line-oriented grammars** — in the SystemVerilog preprocessor, `\n` terminates a
`` `define NAME … `` directive and is excluded from the inline-trivia rule, so injecting a newline after a
`[ \t]+` run would push the macro name onto the next line and break the directive (a sample the parser then
rejects). Whitespace classes that already include `\n` (e.g. `[ \t\r\n]+`) and content-bearing open classes
(e.g. a `[^\n]*` line-comment body, which still needs a real newline to self-terminate) are unaffected.
The exemption holds for a whitespace-only run of **any shape**, not only a character class: a
single-character class such as `[ ]+` (which the regex library reads as a literal), `(?: |\t)+`,
`(?:\r?\n)+`. The compound-tail rule below asks its first-set question only after this exemption
(`ENGINE-UNIVERSAL-SERVICES.98` correction, 2026-09-30 — the CI mirror caught `[ ]+` receiving a newline).

### A class is sampled from its printable characters

When the generator writes a character for a class (`[a-z]`, `[^*]`, `.`), it draws from the class's
characters between `0x20` (space) and `0x7E` (`~`), the printable ASCII range. A class that holds at
least one of those never yields a newline, a tab, another control character or a non-ASCII character,
even where the class admits them, as `[^*]` does. Only a class with no printable character at all
(`[\r\n]`) is sampled from its first range.

Two consequences for a grammar author:

- **Inside a token, a newline appears only where the grammar writes one**: as a literal of the
  pattern (`\\\r?\n`) or in a declared `@sample`. A rule whose pattern merely *admits* a newline is
  never generated with one. (*After* a token the generator may still write a newline of its own, as
  the separator of an open tail that a space would not stop; see *Whitespace runs need no separator*
  above.)
- **The generated samples do not exercise the non-printable part of a class.** If a rule's reading
  depends on a newline or a tab inside a token, declare a sample that holds it, or test it by hand.

The SystemVerilog preprocessor grammar relies on the first: under IEEE 1800-2023 a block comment in
macro text may hold a newline with no backslash before it, and one written after a `//` comment on the
same line would be read as that `//` comment's text and end the directive early. The rule's pattern
admits the newline; the generator never writes it (7,691 such comments in 48,000 samples, none holding
one; `SV-CORPUS-GRAD.13c.2v.34`). The library test `regex_negated_class_avoids_control_character_samples`
pins the behaviour.

### A token's first character never decides its right boundary; a `/` never spells a comment

Two holes in the boundary tracking were measured on three-rule grammars and closed together
(`ENGINE-UNIVERSAL-SERVICES.98`, 2026-09-30; found through SystemVerilog's compiler directives):

- **Punctuation-led open-tail tokens.** A regex token that *begins* with a non-word character and
  ends in `\b` (or a greedy open class) — `` /`celldefine\b/ `` — had its separator deferred to the
  join rule and then recorded as *not fusable*, because the word-shape check saw a backtick before the
  trailing word run (the rule that keeps a structural literal like `(?C` glued to its argument). So
  `` `abc `` + `def` rendered `` `abcdef `` while `abc` + `def` rendered `abc def`, and fourteen
  directive keywords needed a hand-written `` @sample: "`name " `` each. The regex's own trailing
  assertion now marks the tail fusable, whatever precedes the run; fixed literals never take that
  path, so `(?C1` is unchanged.
- **Comment introducers across a boundary.** The join rule separated word-char boundaries only, so a
  `/` literal followed by a token beginning with `/` or `*` rendered `///x` / `a/*b`, which every
  parser that treats `//` and `/*` as layout reads as one comment — the SystemVerilog
  `timeunit_separator_slash` lost its `/` to the grammar's own trivia. The join rule now inserts a
  space there, gated by the **same two facts the code generator derives its layout skipper's comment
  arms from**: the grammar declares no `@whitespace_sensitive` facet, and it does not claim `//` /
  `/*` as a non-comment token (a grammar that does — a literal `"//x"` — keeps `///x`, which its
  parser re-lexes as `/` + `//x` exactly as rendered). The generator and the parser it feeds agree by
  construction, not by a second opinion.

### A greedy tail over an alternation is open too — where the grammar skips layout

A regex token whose tail is a greedy unbounded repetition over a **compound** sub-pattern — an
alternation, a concatenation, a group, anything but a plain character class — is as open as one over a
class: the repetition can absorb whatever is rendered next. The generator asks of it the question it
asks of a class — *which separator can this repetition NOT begin one more iteration with?* — and reads
the answer off the sub-pattern's **first set** (the characters a match of the sub-pattern can begin
with): a space if no branch can begin with a space, otherwise a newline if no branch can begin with a
newline, otherwise nothing. SystemVerilog's opaque directive line,
`` `(?:[^\\\r\n]|\\\r?\n|\\[^\r\n])* ``, is the founding case: its first branch absorbs any text and its
second a backslash-newline continuation, so every token rendered after it was swallowed until a bare
newline was baked (`ENGINE-UNIVERSAL-SERVICES.98`, 2026-09-30).

**The rule is offered only where the grammar skips layout** (`ENGINE-UNIVERSAL-SERVICES.119`,
2026-10-01). A grammar that declares `@whitespace_sensitive` reads whitespace as a *token* its rules
must derive, and there a newline can be structure. The SystemVerilog preprocessor's three
comment-aware text tokens end in exactly such a tail (a block comment, or a run of characters that
excludes the newline); the generator baked a newline after them, and that newline ended the
`` `define `` the token sat in — five generated samples the family's own parser rejected, and the
family's computed status down a tier until it was found. In a layout-sensitive grammar the
compound-tail rule is therefore not applied at all; the character-class rule and the `\b` rule above
are unchanged in every grammar. To know which side your grammar is on, look for
`@whitespace_sensitive` in it.

**The blank between two word-shaped tokens is written only where the parser skips it**
(`ENGINE-UNIVERSAL-SERVICES.131`, 2026-11-23). The generator separates two adjacent word-shaped tokens with a
blank, so that `module` and `automatic` are read as two tokens. In a grammar that declares
`@whitespace_sensitive: true` no terminal skips layout, and that blank is a character the grammar did not
derive: the regex grammar's modifier group was drawn `(?x a:)`, which its own parser and PCRE2 refuse. There the
generator now writes `(?xa:)`. A grammar that declares some facets and not others keeps the blank (the
SystemVerilog preprocessor: a literal of it still skips layout). Measured on the regex grammar: of 2,000 samples
per seed its parser refused 21, 24 and 22 before and 14, 14 and 17 after, and none was newly refused.

Enforcement is part of the **lexical-faithfulness mode**, which is **on by default**. Negative-test
generation — which deliberately produces malformed lexical surface — opts out, and then follow
restrictions (and all other faithfulness guards) are not applied. The certificate-coverage gate
re-parses every generated sample, so any faithfulness gap surfaces as a parse failure.

On the command line, `ast_pipeline … --generate-stimuli` (and `--generate-stimuli-module`) is now
**faithful by default** — you no longer pass a flag to get faithful output. To opt out (for negative-test
generation), pass `--no-word-boundary-spacing`:

```bash
# faithful by default — generated samples re-lex to their intended tokens
ast_pipeline grammar.ebnf --generate-stimuli --output samples.txt

# opt out — allow malformed lexical surface (negative-test generation)
ast_pipeline grammar.ebnf --generate-stimuli --no-word-boundary-spacing --output samples.txt
```

The legacy `--enforce-word-boundary-spacing` flag is still accepted (it now just forces the default on)
and is redundant; prefer relying on the default and using `--no-word-boundary-spacing` only when you
deliberately want malformed output.

[annot-binds]: ./annotation-system.md
