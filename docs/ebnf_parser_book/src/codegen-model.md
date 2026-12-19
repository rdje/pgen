# Codegen Mental Model

A correct mental model of what the generators do with your grammar makes surprising parses and shapes
debuggable. This chapter sketches the path from EBNF construct to generated Rust, without requiring you to
read the codegen source. The generators are `rust/src/ast_based_generator.rs` (parser) and
`rust/src/ast_return_transform.rs` (return shaping).

## The generated parser is a recursive-descent PEG

Each rule becomes a function that tries to match at the current input position and either succeeds
(advancing the position and returning a value) or backtracks. The semantics are PEG-*style* recursive
descent with one deliberate departure from classical PEG:

- **choice** `|` runs a **branch tournament** governed by the rule's `@branch_policy` — the default
  `longest_match` tries every alternative and keeps the longest match; `ordered` gives classical
  PEG first-match commit; `priority_first` ranks by `@priority` (see
  [Rules and Expressions](rules-and-expressions.md));
- **sequences** match elements in order, backtracking the whole sequence if any element fails;
- **lookaheads** `&` / `!` test without consuming (see [Lookaheads](lookaheads.md));
- a **packrat memo** caches per-rule, per-position results so repeated work is avoided; the memo also
  replays semantic-store side effects on a cache hit, so context-aware gating stays correct under
  backtracking.

Alternative ordering still matters — it breaks longest-match ties, it *is* the selection order under
`ordered`, and it is what `@priority` indexes — but under the default policy a shared prefix does not
strand a later, longer alternative.

## The parser's name comes from the file's name

The generated parser is a type named after the grammar file: `foolang.ebnf` gives `FoolangParser`, `repair_base.ebnf`
gives `RepairBaseParser`, and the constant `GRAMMAR_NAME` holds the file's stem as written. A stem that is no Rust
identifier is read, not refused (`ENGINE-UNIVERSAL-SERVICES.175`, since 2026-12-18; generation panicked before):
`repair-base.ebnf` gives `RepairBaseParser` with `GRAMMAR_NAME` `"repair-base"`, the words split at every character that
is neither a letter nor a digit; a stem that begins with a digit gets `Grammar` in front, `2023-sv.ebnf` giving
`Grammar2023SvParser`. Every stem that generated a parser before keeps its type name byte for byte.

## Terminals → matchers

| EBNF construct | Generated matcher (conceptually) |
| --- | --- |
| `"lit"` / `'lit'` | `match_string("lit")` |
| `r"lit"` | `match_string` with no escape decoding |
| `/regex/` | `match_regex(/regex/)` (the embedded Rust regex engine) |
| `builtin_any_char` | `match_any_char()` — a native UTF-8 char matcher, no regex engine |
| `builtin_ascii_char` | a native ASCII char matcher |
| `builtin_unicode_<CATEGORY>` | a native matcher of one Unicode general category: a constant below U+0080, a search in the category's ranges above |
| rule reference | a call to that rule's function |

The `builtin_any_char` built-ins are what let a grammar be regex-engine-independent (the
`REGEX-SELF-HOSTING` property of `grammars/regex.ebnf`). The `builtin_` prefix is part of the name —
see [Terminals](terminals.md) for why the un-prefixed spelling is an ordinary rule reference.

## Quantifiers → the unified loop

Every quantifier (`?` `*` `+` `{n}` `{n,m}` `{n,}` `{,m}`) compiles to **one** loop shape with
per-iteration atomicity (the Layer-0 engine, [Quantifiers](quantifiers.md)). A quantified element yields a
list of iteration results, which the return annotation then collects/flattens.

## Optionals and grouping → normalization

`[ expr ]` is normalized to `( expr )?` by the frontend before codegen (see [Terminals](terminals.md)).
Left-recursion is eliminated as a normalization pass when requested. To **see** the post-normalization IR
the generators consume, dump it:

```bash
./rust/target/debug/ast_pipeline grammars/foolang.ebnf --generate-parser \
    --dump-gen-ast gen_ast.json --dump-gen-ast-pretty --eliminate-left-recursion --output /tmp/p.rs
```

## Return annotations → tree construction

After a rule's body matches, the captured positionals (`$1`, `$2`, …) feed the return transform, which
builds the literal / object / array / reference result. With no `-> …`, the
[implicit / passthrough policy](return-policy.md) applies.

## Semantic annotations → runtime guards and store ops

`@…` directives compile into runtime hooks around the rule: a `@predicate` becomes an accept/reject guard
evaluated against the semantic store; `@emit_fact` / `@open_scope` become store writes; `@profiles`
becomes a profile guard so a rule only participates under the selected grammar profile (e.g. `sv_2017` vs
`sv_2023`). See [Semantic Annotations](semantic-annotations.md).

## Well-formedness and trustworthiness

Two proofs back the codegen and are the grammar author's safety net:

- **`--lint-grammar`** — static well-formedness: left-recursion info and hard **ERRORS** for
  non-terminating rules, unreachable rules, undefined references, unbound fact-kinds, profile orphans,
  and ordered-choice **shadowing** — both forms conditioned on the rule's actual selection
  semantics: an exact-**duplicate** alternative only where the tie-break provably keeps the earlier
  twin (`ordered`, or a tournament where the earlier twin's `@priority` is higher or ties break its
  way under `left`; `@associativity: nonassoc` twins are a distinct "restructure deliberately"
  finding); a **fixed-terminal-prefix** pair only on an `@branch_policy: ordered` rule with no
  `@deterministic_group` rotation, where the earlier alternative genuinely always wins. Run it after
  every grammar edit.
- **`--report-certificate-coverage`** — for every rule, is it covered by a verified unreachability
  **PROOF** or a verified reachability **WITNESS**? `UNKNOWN=0` with no failures, deterministic at seeds
  `0/7/42`, is the objective "trustworthy on this grammar" number.

Both are detailed in `TOOLBOX.md` and the platform book's
[Grammar Well-Formedness](../../book/src/grammar-wellformedness.md) chapter. The doctrine: an unreachable
or non-terminating rule is a grammar **defect** to fix, not a residual to accept.
