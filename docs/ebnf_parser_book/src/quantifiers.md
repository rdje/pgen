# Quantifiers

A quantifier repeats the element immediately to its left. PGEN implements a **single, unified quantifier
engine** (the "Layer-0" engine, `rust/src/ast_pipeline/mod.rs::parse_quantifier_bounds` +
`rust/src/ast_based_generator.rs`), so every quantifier form has the same per-iteration semantics.

## The forms

| Form | Meaning | `(min, max)` |
| --- | --- | --- |
| `?` | zero or one (optional) | `(0, 1)` |
| `*` | zero or more | `(0, ∞)` |
| `+` | one or more | `(1, ∞)` |
| `{n}` | exactly `n` | `(n, n)` |
| `{n,m}` | between `n` and `m` | `(n, m)` |
| `{n,}` | at least `n` | `(n, ∞)` |
| `{,m}` | at most `m` | `(0, m)` |

All seven are first-class and consumed by the codegen, and each form is differentially proven: the
parse-harness structural combinator suite (`make -C rust parse_harness_combinator_gate`) runs an
isolating grammar per form through both the grammar-AST interpreter and the real generated parser and
asserts byte-identical behavior — including the exact accept windows of the four bounded forms
(`item{2}` accepts `xx` and nothing else; `item{2,3}` accepts the 2..=3 window; …).

> Historical note: before `BOUNDED-QUANT.1` (2026-07-07) the four bounded forms were *half-wired* —
> the stimuli generator honored them but parser codegen aborted with `Unknown quantifier`, so a
> grammar using `x{2,3}` could not be compiled. The fix unified the two quantifier-bounds decoders
> into one (`rust/src/ast_pipeline/mod.rs::parse_quantifier_bounds`), which now also decodes the
> brace-stripped spelling the EBNF frontend carries in the raw AST. (No shipped grammar used a
> bounded form at that date. Since then `grammars/regex.ebnf` holds twenty: eighteen `{1,1}`, the
> `digit{0,4}` of a group number and the `{0,127}` of a name. The other `{n,m}`-looking text of that
> grammar lives inside *regex literals*, i.e. the regex language's own quantifiers.)

### A bounded form that starts at zero may be absent

`X{0,m}` and `X{,m}` match the empty text, exactly as `X?` and `X*` do. Every analysis of the generator
reads it so: a rule whose body is `item{0,1}` may match nothing, and a rule that opens with a reference
to it may open with whatever follows that reference. This matters where the generator emits a
*first-byte guard*, the one-byte test in front of an optional element that skips the element when the
next byte cannot open it.

> Historical note: until `BOUNDED-QUANT.2` (2026-12-15) the analysis that computes those guards read a
> bounded form through decoders of its own, which knew the braced spelling only. The raw AST carries
> `0,1`, so `item{0,1}` was "at least one item" to the guard, and to the guard alone: the matching code
> read the bounds correctly. In the grammar below the generated parser guarded `body?` with the letter
> `x` and refused `(|x)` and `(|)`, which the grammar accepts. No released parser held the shape (each
> released grammar regenerates byte-identical with the repaired generator); a candidate of the regex
> grammar did. The three decoders now call `parse_quantifier_bounds`, and the combinator suite holds
> the grammar as its case `quant_bounded_from_zero_behind_a_guard`.

```ebnf
@entry: true
@whitespace_sensitive: true
start := "(" body? ")"
body  := alt ( "|" alt )*
alt   := item{0,1}
item  := "x"
```

```ebnf
optional_sign  := ( "+" | "-" )?
zero_or_more   := digit*
one_or_more    := digit+
exactly_four   := hex_digit{4}
two_to_eight   := hex_digit{2,8}
at_least_two   := item{2,}
up_to_ten      := item{,10}
```

## Per-iteration atomicity (Layer-0)

The unified engine wraps **every** iteration of a quantifier in an atomic try: if an iteration fails
partway, the parser cleanly backtracks to the position just before that iteration. For the minimum-count
forms (`+`, `{n}`, `{n,…}`), the whole quantifier rolls back to before the quantifier on a min-count
failure. This makes the repetition forms behave uniformly — there is no asymmetry between the first and
subsequent iterations.

A zero-length guard prevents an inner rule that matches the empty string from looping forever, and a large
safety limit backstops pathological repetition.

## Repetition is POSSESSIVE — a quantifier never gives an iteration back

Per-iteration atomicity is about a **failed** iteration. It is *not* backtracking into the loop count.
Once an iteration has succeeded, nothing later in the sequence can make the quantifier hand it back:

```ebnf
# Measured: this rule rejects BOTH "ab" and "aaab".
bt := "a"* "ab"
```

On `"ab"`, `"a"*` consumes the `a`, the loop stops, and `"ab"` is then attempted against the leftover
`b` and fails. A regex engine (or a CFG parser) would retry with a shorter run; PGEN does not — the
emitted loop breaks on the first failing iteration and enforces only the *minimum* count. So:

> **Never write `body* closer` where `body` can also match `closer`.** The loop will swallow the
> closer and the rule can never complete.

Two idioms fix it, both proven to work, and a third extends the second to many instances in one parse:

```ebnf
# 1. STATIC closer — guard the loop element with a negative lookahead, so the loop
#    stops of its own accord and no give-back is needed.
quoted := "q" "/" ( !"/" builtin_any_char )* "/"

# 2. DYNAMIC closer (the closer is not known until parse time — a Raku-style
#    user-chosen delimiter, a here-document terminator). Register it in the semantic
#    store on the way in and gate the body against it. See The Semantic Store.
@emit_fact:  { kind: qdelim, name: $body, family: d }
open      := delim -> { body: $1 }
@predicate:  { name: lacks_fact, args: [qdelim, $body], phase: post }
body_char := builtin_any_char -> { body: $1 }
@predicate:  { name: has_fact, args: [qdelim, $body], phase: post }
close     := delim -> { body: $1 }
quoted    := "q" open body_char* close
```

⚠️ Idiom 2 as written holds for **one instance per parse**. Its fact kind has the default visibility,
`store`, under which a fact stays visible after its scope closes. A *second* quoted string in the same
input still sees the first one's delimiter fact.

**3. DYNAMIC closer, many instances per parse.** Declare the kind `visibility: lexical`. Open a scope
on the opener, emit the delimiter into that scope, and close the scope with the rule that reads the
closer. A lexical fact is visible only while its own scope is open, and a closed sibling scope's facts
are invisible (*The Semantic Store*, `visibility`). Lua's long comments close with the level their
opener chose, `--[==[ … ]==]`:

```ebnf
@fact_kind: { name: lb_level, attributes: [family], visibility: lexical, description: "The level of the long bracket open here." }
@whitespace_sensitive: true
@entry: true
chunk := sp* (comment sp*)*
sp := /[ \n]/
comment := lb_open lb_level lb_body lb_end
@open_scope: { kind: lb }
lb_open := "--["
@emit_fact: { kind: lb_level, name: $body, family: d }
lb_level := /=*/ "[" -> { body: $1 }
lb_body := (!lb_close builtin_any_char)*
@close_scope: { kind: lb }
lb_end := lb_close
@predicate: { name: has_fact, args: [lb_level, $body], phase: post }
lb_close := "]" /=*/ "]" -> { body: $2 }
```

`@open_scope` fires after its rule's body, so `lb_open` reads only `--[` and the level that follows is
emitted into the new scope. `lb_body` stops at a closer only when its level is a fact of that scope.

| Text | Verdict | The same grammar with `visibility: store` |
| --- | --- | --- |
| `--[=[a]=] --[==[b]==]` | accepted | accepted |
| `--[==[ ]] ]=] ]==]` | accepted | accepted |
| `--[==[a]==] --[=[ ]==] ]=]` | accepted | **refused**: the first comment's `]==]` closes the second one too early |
| `--[=[a]=] --[==[b]=]` | refused | **accepted**: the first comment's level closes the second |
| `--[[a]] --[=[b]]` | refused | **accepted** |

These rows come from GRAMORPH's 19 cases, each checked by GRAMORPH with Lua 5.4.9. Read with the
interpreter, the lexical grammar disagrees with Lua on 0 of 19, and the `store` form on 4
(`docs/tasks/artifacts/engine_universal_services/c195_opener_named_closer_probe.py`). The level of
`[[`, an empty run, works as a fact name. The generated parser's reading of these cases is owed
(`ENGINE-UNIVERSAL-SERVICES.195`); the parse-harness semantic suite pins the lexical idiom itself on
both backends (`sem_scope_lexical`).

> Such a comment in **layout**, between any two tokens, cannot be declared yet: an `@comments` form is
> fixed text, and the layout skipper calls no rule. `ENGINE-UNIVERSAL-SERVICES.195` adds a comment form
> whose closer repeats the run its opener chose. Until it lands, a grammar can write its layout as rules
> under `@whitespace_sensitive` and use idiom 3 there.

### ⛔ A stop-guard belongs to the CALL SITE, not to the rule

Idiom 1 is written inline for a reason. The guard encodes *"leave something for what comes after
me"* — which is a fact about **this** use of the loop, not about the loop. Factor the guarded loop
into its own rule and reuse it from a caller that wants the whole run, and you have broken that
caller:

```ebnf
# Reserve one `a` for the trailing `"a"`. Measured: ACCEPTS "aaa" and "a".
ok  := ( "a" &"a" )* "a"

# The SAME loop, reached from a holder with nothing after it.
# Measured: REJECTS "aaa" — the guard reserves an `a` that nobody claims,
# so the parse cannot consume the input. Delete the `&"a"` and it accepts.
run := ( "a" &"a" )*
top := run
```

So: **write the guard where the closer is**, and if two callers of one rule disagree about whether a
residual follows, they need two rules. This is the authoring-tier form of a constraint the engine hits
too — PGEN's automatic left-recursion elimination has to shear a separate clone for exactly this
reason (`docs/tasks/ENGINE-UNIVERSAL-SERVICES.md` `.17`).

## Quantifying a group

A quantifier binds to the single element on its left — use a group to repeat more than one element:

```ebnf
# repeat the (',' expression) pair — the classic comma-separated-list idiom
arg_list := expression ( "," expression )*

# WRONG: '+' binds only to 'b'
ab := a | b+        # == a, OR one-or-more b
# RIGHT:
ab := ( a | b )+    # == one-or-more of (a or b)
```

## Returning a quantified group

A quantified element produces a **list** of its iterations. The return-annotation language has dedicated
operators to collect, spread, and flatten those lists — `$N*`, `$N**`, and the extraction-spread `$N::n*`
— described in [Return Annotations](return-annotations.md). The common pattern:

```ebnf
items := item ( "," item )* -> [ $1, $2::2* ]      # [first, ...rest]
```

`$2::2*` takes the item of each iteration. A plain `$2*` would keep each iteration whole, comma included:
`[$1, $2*]` gives `["1", [",", "2"], [",", "3"]]` on `1,2,3` (the specification's *The Shape of a Rule's Result*,
item 4).

## The weight of an alternative: `@N%`

A weight is not a quantifier, but it is written with the same economy: `@N%` **before** an alternative says how often the
sample generator writes that alternative, in percent.

```ebnf
greeting := @70% "hello" | @20% "hi" | "good morning"
```

The weights of one rule or group add up to 100, or less when an alternative has none: those share what is left, so `"good
morning"` above is written in 10 % of the samples. `@0%` keeps an alternative out of the samples. The percent sign may be left out.
A weight steers samples and nothing else: the parser reads the three greetings alike.

A weight anywhere else is refused. `item := "a" @30%` is no grammar:

```text
the weight `@30%` at byte 4 of the rule body does not stand at the start of an alternative: `@30% a | @70% b`
```

> **Changed on 2026-12-16.** The notation's own definition, `grammars/ebnf.ebnf`, read `@30%` behind an element, where it had no
> effect, and refused it before an alternative, where it had one. Both readers now read the one place
> (`LANG-CAPABILITY-AUDIT.10.20`).
