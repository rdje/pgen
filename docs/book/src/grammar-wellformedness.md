# Grammar Well-Formedness & Well-Definedness

> **Part II · Inside PGEN.** For contributors. This chapter explains what it means for a PGEN
> grammar to be *correct as a grammar* — and why that is the foundation under exhaustive stimuli
> coverage. It is the normative contract the grammar linter exists to prove.

## The principle

The grammar linter's purpose is **not** to emit a bag of warnings. Its purpose is to **prove that
an EBNF is well-formed and well-defined.** A grammar that passes the linter is a clean, well-defined
object; a grammar that doesn't has a *defect to fix at the source* — never a wart to tolerate.

This matters because of a consequence: **a well-formed, well-defined grammar has no unreachable
rules or branches** — every rule and every alternative has some input that exercises it. So
exhaustive stimuli coverage (every grammar branch witnessed) is not a separate mountain to climb;
it is the *observable consequence* of "the grammar is clean" plus "the generator is complete."

## The contract (what "well-formed / well-defined" means)

PGEN's grammars are a specific class — **stateful, data-dependent PEGs with attribute-style
annotations** — so the contract draws on four established theories, each contributing one
independent axis. (This is literature-grounded, not invented; sources at the end.)

### Well-formed (syntactic)

1. **Reduced — no useless symbols.** Every rule must be both *productive* (it can derive a finite
   terminal string) and *reachable* (from the start symbol). A rule that is neither is dead weight.
   *(Hopcroft–Ullman.)*
2. **Complete — it terminates on every input.** A PEG is well-formed when it has no direct or
   indirect left recursion and no repetition over an empty-matching body (which would loop without
   consuming). *(Ford, PEG, 2004.)* ⭐ PGEN **eliminates** the wrapper shape and — since `A2.5` — the
   inline direct shape, so those you never think about. An **indirect** cycle is a different matter:
   nothing eliminates it, the runtime guard *rejects* rather than handles it, and the lint reports it
   as `left_recursion_unhandled` (see *the left-recursion verdict is derived, not asserted*, below).
3. **No dead branches.** In an ordered choice `a | b | …`, a later alternative is *shadowed* if an
   earlier one always matches first — it can never be selected, so it is unreachable. This is the
   branch-level form of "useless symbol." Exact-duplicate is detected as a hard gate.
   Fixed-terminal-prefix is a hard gate **only where its premise holds** — a rule whose effective
   `@branch_policy` is `ordered` (first-success commit) with no branch-phase predicates; under the
   default `longest_match` (and `priority_first`) the engine runs the full tournament and the later
   alternative is *live*, so no finding is emitted (**A2.3**, live-proven on the parse harness). A
   third form, *earlier-always-succeeds*, was once staged as a warning for promotion —
   but a 2026-07-05 tools-first audit found it **unsound for PGEN's backtracking engine** (it flagged
   a *live* branch as dead; see the correction under the worked example), so as of **A2.2** its
   shadowing *verdict* was removed: it survives only as a non-gating, non-verdict `[note]`
   (`always_succeeds_alternatives`), and its planned promotion to a hard gate is **retired**. The
   general FIRST-set-domination heuristic is *deliberately omitted* as unsound for PEG (see "Where
   PGEN stands").
4. **No dangling references, no profile orphans.** Every referenced rule is defined, and every rule
   present under a language profile (e.g. `sv_2017` vs `sv_2023`) is actually satisfiable under it.
4a. **No two rule names that differ only by case.** The generator names every rule's `RuleId`
   constant `RULE_<NAME>` with the name uppercased, so `udp_sym_x` and `udp_sym_X` collapse onto one
   identifier and the generated parser does not compile (`error[E0592]`) — after a green lint, which
   is how `SV-CORPUS-GRAD.3.30` met it on 2026-09-03 with fourteen IEEE 1800-2017 A.5.3 table
   symbols. Since `ENGINE-UNIVERSAL-SERVICES.91` (2026-09-30) `--lint-grammar` reports
   `case_colliding_rule_names` as an ERROR naming the rules, and codegen refuses the grammar by rule
   name before emitting a byte; both read the same key definition (`rule_constant_key`), so they
   cannot disagree. The convention for a legitimate pair is `<name>_upper`.
4b. **Profile narrowing is MONOTONIC — gating a rule out of a profile only ever REMOVES strings from
   the language, never ADDS them.** This is the axis a profiled grammar lives or dies on. PGEN
   **violated it at one construct** until `ENGINE-UNIVERSAL-SERVICES.46`: a `@profiles` gate made
   every negative lookahead on the gated rule succeed vacuously, so the *narrower* profile accepted
   more. Repaired — a negative lookahead's body is evaluated with gating ignored under exactly the
   profiles in which it would otherwise be unsatisfiable — and held by a standing probe. Reported for
   grammar authors under
   [Annotation System § a `@profiles` gate and a negative lookahead](annotation-system.md), and
   reported by `--lint-grammar`'s `profile_gated_*_lookaheads` counters (below).

### Well-defined (semantic)

PGEN's return annotations (`-> {a: $1, b: $2}`) and `@semantic_value` form an **attribute
grammar**, and its `@predicate`/`@emit_fact` store makes it **data-dependent** — so two more axes
apply:

5. **Attribute non-circularity.** No annotation value may depend, transitively, on itself. A
   circular attribute definition makes the grammar's *meaning* undefined. *(Knuth, 1968 — the
   circularity test is famously expensive in the worst case but cheap on real grammars.)* **PGEN
   satisfies this by construction:** its return annotations are purely *synthesized* (`$N` refers
   only to a rule's own children, bottom-up) — there is no inherited (top-down) attribute construct,
   and a synthesized-only attribute grammar cannot be circular. So this needs no runtime check; the
   proof is the annotation language's design. (The store-based `@predicate`/`@emit_fact` flow is a
   *separate*, data-dependent axis — see requirement 7.)
6. **Attribute completeness.** Every attribute or binding a rule reads (`$N`, a consulted fact) has
   a defining source — no "use of an undefined value." The synthesized-attribute half is enforced
   today: a return annotation that references a positional capture `$N` with no defining child is a
   hard validation error (`E_RET_POS_OUT_OF_RANGE`) that blocks parser generation under strict mode
   (the CI default). The consulted-*fact* half is requirement 7 below.
7. **Binding before use.** Every `@predicate` may only consult facts that *can be established
   earlier* in some parse. A rule gated on a fact that nothing can ever emit before it is, in
   effect, dead. *(Jim, Mandelbaum, Walker — data-dependent grammars, 2010.)*

A grammar satisfying 1–4 is **well-formed**; satisfying 5–7 as well is **well-defined**.

### The profile-gated lookahead arm (`profile_gated_*_lookaheads`)

`--lint-grammar` reports two counters for lookaheads whose subject `@profiles` gates out of a profile
the **referring rule is still live in**:

| counter | class | why |
|---|---|---|
| `profile_gated_negative_lookaheads` | note | the guard is **still enforced** under that profile since the `.46` repair, which is the non-obvious part — a reader seeing `!X` with `X` gated out will assume it vanishes |
| `profile_gated_positive_lookaheads` | note | `&X` on a gated `X` always **fails** — the path is dead, so the profile gets strictly narrower. Deliberately NOT bypassed: both behaviours are monotonic, so there is no invariant to repair |

Neither gates. The negative counter uses **satisfiability** of the lookahead body, not reachability
of a gated rule from it: a gate that *selects* between sibling per-dialect rules leaves the body
satisfiable and is not a finding, while a gate that *narrows* leaves nothing to match and is.

Nothing else in the linter finds these. Every other arm asks whether a rule can still be **derived**;
a lookahead derives nothing, so a constraint whose subject was gated away is invisible to all of
them. On the reproducing grammar `--lint-grammar` reports `profile_orphans=0`, `unreachable_rules=0`,
`ordered_choice_shadowing=0` — every counter zero.

**Two things about this arm are worth copying if you write another one.**

First, it derives its profile context from the **unfiltered** grammar. The lint's shared
`rule_profiles` / profile-universe are read off the grammar *after* the load-time profile filter,
and a grammar declaring `@default_profile` has its gated rules — and their `@profiles` annotations —
removed by then. Measured: a five-rule grammar with `@default_profile: pcre2` and a rule gated to
`["relaxed"]` linted as `profiles=[]`, an empty universe, on a grammar that visibly has the defect at
runtime. A detector handed an empty universe reports zero and looks clean.

Second, the profile **universe** is widened by `@default_profile`. It is built from `@profiles` lists,
and a gated rule's list names the profiles it is *present* in — never the one it is absent from. For
`grammars/regex.ebnf` that universe is `{relaxed}`: the single profile in which the gate is inactive,
while every parse that does not request a profile runs under `pcre2`.

Both corrections are held by a control the census refuses to run without — a grammar whose only route
to the defect is a profile appearing in no `@profiles` list. Without it, "regex reports 0" and "the
instrument never tested regex's shipping profile" are the same output.

⭐ **Since `ENGINE-UNIVERSAL-SERVICES.47` (2026-09-30) that corrected context is the linter's ONE
profile context**, built by `extract_profile_context_with_default` on the unfiltered grammar and read
by every cross-profile arm — the `profile_orphans` arm (ERROR-class, gating), the lookahead arm,
`--report-sample-parity` and `--dump-rule-profiles`. Until then the orphan arm was the one reader
left on the filtered context: `grammars/regex.ebnf` linted `profile_orphans=0 (error; profiles=[])`,
an empty universe under which the arm's own `>= 2` guard skipped it on every commit, and the same
five-rule control read the same. Sized before the counter was moved, because it blocks: over every
tracked grammar the correction changed exactly one reading — regex, evaluated for the first time over
`profiles=["pcre2", "relaxed"]`, **0 orphans** — while SystemVerilog stays 0 over its three profiles
and VHDL, whose only declared profile is its default, is skipped honestly on a universe of one. The
orphan arm has its own control now (`default_profile_orphan_control.ebnf`, driven by
`probe_orphan_context.sh` beside it): a universal rule whose only production is a `["relaxed"]`-gated
rule reads `profile_orphans=1 (error; profiles=["pcre2", "relaxed"])` at rc 1, where the old context
read 0 at rc 0. The `>= 2` guard is kept — a profile orphan needs an "elsewhere" — re-derived from the
corrected universe rather than deleted.

### The lookahead-slot arm (`template_binds_lookahead_child`)

A lookahead (`!x`, `&x`, `!( … )`) is a **child** of the sequence it stands in. It derives nothing —
it consumes no input — but it **occupies a positional slot** and binds an empty node. So `$1` on

```ebnf
type_assignment_sv_2017 := !kw_type declaration_identifier assign data_type
                        -> {name: $1, value: $2}
```

is the *guard*, not the name: every `parameter type T = int` parsed correctly and returned
`name: []`, `value: T` — the default type simply gone. That shipped from release `1.0.79` to
`1.0.229`, **150 releases**, with every gate in this repository green, and it was not alone: ten
templates in `grammars/systemverilog.ebnf` bound a lookahead, one of them filling an argument list
with the guard's empty nodes and another with commas.

⛔ **Nothing could see it, and the reason is worth stating plainly: the accept set never moved.**
The parser is *right* — it parses exactly the strings the grammar declares. Only the **tree** is
wrong. A corpus sweep compares verdicts; an AST-identity sweep compares one release with the one
before, and a consistently wrong tree is byte-identical to itself release after release; the
certificate reads *reachability*, not *bindings*. The one check that came closest,
`W_RET_POS_RULE_BOUND`, compares a template's **maximum index** against the branch's **slot count** —
a question every one of the ten sites answers correctly.

`--lint-grammar` now reports the class as an **error**, with four kinds, each decidable from the
engine's own child numbering:

| kind | shape | what the template gets |
|---|---|---|
| `la_slot` | `$N` and child *N* is a lookahead | an empty node |
| `slice_child` | `$N::K*` and child *K* of the repeated group at slot *N* is a lookahead | an empty node per repetition |
| `slice_arity` | `$N::K*` past the group's arity | nothing |
| `raw_guarded` | `$N`, no extraction, on a group that **opens** with a lookahead | the guard's empty node beside every item |

⭐ **Two instruments, complementary by construction.** The doctrine `LOOKAHEAD-SLOT-TEMPLATES`
(`scripts/lookahead_slot_audit.py`) re-tokenizes the grammar's *spelling*, so it declares a
twelve-grammar scope list and cannot read the bootstrap-chain grammars, whose `'('` token style its
tokenizer misreads. The lint arm reads the **frontend's own** child numbering, so it covers every
grammar the engine can load — those five included — and it gates. What it deliberately does **not**
decide is the auditor's fifth reading, an extraction that lands on a *separator* after a guard
shifted the numbering: that is an inference about intent, and the corrected
`list_of_type_assignments` ships `$2::3*` over a group that *still* opens with a lookahead, so a
structural rule of that shape would fire on the shipped grammar. Measured on the founding population
(release `1.0.229`): the auditor reads **10**, the lint reads **8**, and the two it cannot reach are
exactly those separator rows. Each instrument's blind spot is the other's population, which is why
both stay.

⚠️ And a note on reading a detector's own output: the first cut of this arm treated
`ExtractionTarget::Index` as 1-based when the frontend stores it **zero-based**. It still printed
findings — eight became seven and the set shifted — and its message quoted `$2::1*` for a template
whose author had written `$2::2*`. A count that looks plausible is not evidence; **a detector that
names a slot must print the author's own spelling, because that is the only part of its output a
reader can check against the grammar.**


## The duality: two proofs of the same property

Reachability is provable two independent ways, and PGEN uses **both**:

- the **linter** proves it *statically* — "a witness *exists* for every rule/branch";
- the **stimuli generator** proves it *constructively* — "here *is* the witness for every one."

They must agree, and the disagreement localizes the bug:

| Linter says | Generator says | Meaning |
|---|---|---|
| reachable | witnessed | ✅ proven twice |
| reachable | can't witness | a **generator/constructor** gap (never an accepted dead end) |
| unreachable | covers it | a **linter** bug |

Both green on the same grammar = reachability proven statically *and* constructively = signoff-grade.
**Exhaustive coverage ("literal-0" uncovered branches) is exactly the point where these two proofs
meet.**

## The attribution rule (no unexplained residual)

The duality has a sharp operational consequence. When the stimuli generator **fails to reach** a
target — a branch, a rule, or any EBNF fragment — there are exactly **two** possible causes, and the
failure must be attributed to one of them. It is **never** silently accepted as a "residual":

1. **Generator deficiency** (a constructor gap) — the target genuinely *is* reachable, so the
   generator must be improved to witness it; **or**
2. **EBNF not well-formed** — the target is genuinely *unreachable* (a dead branch or rule), so the
   fix belongs in the *grammar*, not the generator.

The **linter is the adjudicator**: for the decidable cases it *proves* which of the two it is. The
undecidable remainder is flagged loudly on that exact target for manual adjudication — still never
silently accepted.

A subtlety worth stating explicitly, because it inverts the natural instinct: **an unreachable target
is first and foremost a signal that the *grammar* is ill-formed — not that the generator is weak.**
So the correct order of suspicion is *grammar-first*: when the generator can't reach something, run
the linter **before** adding generator machinery. If the linter proves the target unreachable, chasing
it in the generator would be wasted effort that could never succeed — the dead branch must be fixed at
the source. Only once the linter confirms the target really *is* reachable is it a generator gap.

This turns "literal-0 coverage" from a number to drive down into a **theorem**: coverage is complete
exactly when, for every target, the two proofs agree — every reachable target witnessed, every
unreachable target removed at the source. And it makes every uncovered target a *ticket* assigned to
either the grammar or the generator, rather than a shrug.

### `no_path` is a producer-flaw signal — deletion is the last resort (LRM-proven-absent only)

There is one more inversion of instinct, and it is a **standing rule**: when the linter reports a
rule as `no_path` (no reach path from the chosen entry), the *first* reading is **not** "this rule is
dead, delete it" — it is **"the rule that is supposed to *lead* to it is flawed."** A genuine grammar
rule is stranded far more often by a mis-wired *producer* (a missing reference, an un-eliminated PEG
left-recursion, a mis-encoded delimiter, a wrongly-gated branch) than by being truly useless. So:

> **No rule — `no_path` or otherwise — is ever deleted unless the language LRM *objectively proves*
> it has no business in the grammar. A `no_path` verdict is first read as a producer-wiring flaw to
> FIX (make the rule reachable), never as a removal license. Deletion is the last-last-last resort,
> LRM-proven-absent only.**

Concretely, a `no_path` rule resolves to one of: **(1)** rooted under a *different LRM start symbol*
(e.g. SystemVerilog's `library_text` is a separate start symbol per IEEE 1800-2017 Annex A.1.1 — the
library/config/include subtree is reachable from it, not from `source_text`); **(2)** *profile-relative*
(a later-edition feature, e.g. SV-2023 interface-classes, correctly inert under an earlier profile);
**(3)** an LRM-extraction *decomposition artifact* (a synthetic helper or keyword leaf, not a real
production); or **(4)** a *producer-wiring flaw* — **fix the producer.** Only when none of these hold
*and* the LRM has no production for the rule does the "delete the orphan" path below apply.

A worked re-audit makes this concrete. The SystemVerilog `UNKNOWN` set carried **20 `no_path` rules**.
Cross-checked against the IEEE 1800 LRM, **19 of 20 were legitimate and stay untouched**: 10 are rooted
under the `library_text` start symbol (proven by re-running cert-coverage from the `sv_multi_entry_root`
umbrella entry, which collapses `no_path` from 20 to 9), 6 are genuine 1800-2023 features (proven by
re-running under the `sv_2023` profile, where they witness), and 3 are LRM-decomposition artifacts.
**Exactly one** — `module_path_conditional_expression` (an LRM rule, Annex A.8.3) — was a genuine
producer-wiring flaw: it was stranded by an un-eliminated *conditional* left-recursion in its producer
`module_path_expression` (mpce's condition referenced `module_path_expression`, whose first branch was
mpce). The left-recursion eliminator rewrote the producer into `…_lr_base`/`…_lr_suffix` and left
`module_path_conditional_expression` as an *unreferenced* rewritten seed — its generated parse function
*defined but never called* — so the named rule could never positively witness, and the suffix
reconstruction even leaked raw internal `wrapper_specs` metadata into the ternary module-path AST. The
resolution was to **fix the producer** (the standard non-left-recursive conditional-suffix
transformation — mpce's condition is now the operand chain, same accepted language per A.8.3), never to
delete the rule. That fix has since **landed** (`PGEN-GRAMMAR-WELLFORMED-0111`, release `1.0.143`, ledger
`SV-0005`): `module_path_expression` is now natively non-left-recursive (the LR-elimination synthetic
rules vanish), `module_path_conditional_expression` is positively **witnessed**, the `wrapper_specs` leak
is gone, and the syntax-closure contract's `max_unreachable_rules` budget drops to **0** — so the
linter's headline *"no unreachable rules"* is now literally true for SystemVerilog. SystemVerilog
`UNKNOWN` `86 → 84` (mpce plus the now-eliminated `…_lr_suffix` both leave; witness `1204`, deterministic
at seeds 0/7/42, `spf=0`), `no_path` `20 → 19`, external corpus still `14/14`. **Zero rules were deletion
candidates.**

So when the sections below describe "delete the orphan" as a resolution, read it strictly: it applies
*only* to rules the LRM proves absent — number-infrastructure decomposition artifacts and
engine-shadowed-dead lexical rules with no LRM production and no functional value — never to a genuine
LRM rule that a producer fix can make reachable.

## Worked example: a real bug the linter caught

This is not hypothetical. The always-succeeds shadowing check found a genuine defect in the
SystemVerilog grammar — a cluster of sequence "boolean abbreviation" rules written like this:

```
consecutive_repetition := ( star const_or_range_expression )?   -> {kind: "star_range", range: $1}
                        | ( star )?                              -> {kind: "star"}
                        | ( plus )?                              -> {kind: "plus"}
```

Every alternative is individually wrapped `( … )?`. Because an optional can never fail, the **first**
alternative always succeeds. (The linter originally called the `[*]`/`[+]` forms *unreachable* on the
"PEG commits to the first success" reasoning — a claim the 2026-07-05 Correction below **retracts** for
PGEN's backtracking engine; read this paragraph as the historical framing.) The real, engine-independent
defect stands regardless: the rule silently emits an empty `star_range` node on every sequence expression
even when there is no repetition at all. The signature is too regular to be
hand-written; it looks like an extraction artifact from translating the IEEE 1800 grammar out of the
LRM PDF, where an "optional" marker was attached to each alternative instead of to the construct as a
whole. The same shape recurs across several rule families (covergroup value-ranges, randsequence
productions, …).

The stimuli generator had been quietly failing to cover these branches — they were part of the
coverage residual we kept attributing to "the generator needs to try harder." The attribution rule
resolves it cleanly: the linter *proved* the branches unreachable, so the blame is **EBNF
well-formedness**, and the fix is a one-character-per-arm grammar correction (drop the spurious `?`;
the optionality already lives correctly at the caller, `( boolean_abbrev )?`). After the fix the
`[*]`/`[+]`/`[=n]`/`[->n]` forms parse, the junk empty nodes disappear, and the branches become
genuinely reachable — so the generator can witness them. Two proofs, made to agree.

**This was not a one-off.** Run across the whole SystemVerilog grammar, the always-succeeds check
surfaced **52** dead branches, and they cluster into a *systematic* class: the LRM-to-`.ebnf`
extraction repeatedly **dropped delimiters**, leaving wrapper rules that can match nothing and
therefore always succeed:

- `[ ]` dropped → `consecutive_repetition`, `covergroup_value_range` (the range forms `[lo:hi]`)
- `{ }` dropped → `rs_code_block` (`{ … }` randsequence block — one fix cleared **11** shadow
  sites), `module_path_concatenation` and `module_path_multiple_concatenation` (the cascade
  through them resolved the whole module-path family)

Restoring the delimiter is the LRM-grounded fix and frequently *also* closes a real parse gap (the
delimiter-less form couldn't accept real SystemVerilog). A second, smaller class was *lost ordering*:
the LRM grammar is an order-independent CFG, but a PEG must try the specific form before a nullable
general one — so a handful of rules (`let_formal_type`, `port`, the argument lists, …) just needed
their alternatives reordered specific-before-general. Together these cleared 44 of the 52.

### ⚠️ Correction (2026-07-05): the always-succeeds check is unsound for a backtracking engine

The fixes above **stand** — they are LRM-grounded (restored delimiters, removed spurious optionals) and
they eliminate real junk-node emission and parse gaps, independent of any reachability argument. But a
later tools-first audit found the *always-succeeds shadowing check itself* to be **unsound** for PGEN's
engine, which **backtracks** rather than committing to the first matching alternative the way a pure PEG
would.

Counter-example, on the shipped parser: for `module m(interconnect p);` the check reports
`net_port_type_sv_2017` alternative #2 (the `interconnect` form) *unreachable* because alternative #0
always succeeds. Yet an AST dump shows the `interconnect` node in the **final** parse tree, and a rule
trace shows the parser **enters all three alternatives** and selects #2 — alternative #0 "always
succeeds" only by matching **empty**, then fails downstream, and the engine **backtracks** to #2. The
flagged branch is **live**.

So "an earlier alternative always succeeds" does *not* imply "later alternatives are unreachable" under
backtracking. The sound question — *can this alternative ever win?* — is a language-difference question,
undecidable in general (exactly the class this chapter excludes). This is the chapter's own principle
turned on itself — a complete-but-unsound check "would 'fix' branches that were never broken", so PGEN
keeps it honest by demoting it.

**As implemented (A2.2, 2026-07-05).** The shadowing *verdict* was removed outright: the linter no
longer produces an "earlier-always-succeeds ⇒ later-alternative-unreachable" shadowing finding, and the
matching unreachability *certificate* variant is gone (a certificate is a *proof* of deadness, which
always-succeeds cannot honestly supply). There was no sound sub-case worth keeping — every
always-succeeds form, empty-match or not, is defeated by the same backtracking argument, and the only
truly-redundant case (an exact *duplicate* alternative) is already its own sound reason. The underlying
observation survives as a **non-verdict note**: `--lint-grammar` now reports
`always_succeeds_alternatives=N (note)` and prints each as a `[note]` worded to make *no* reachability
claim — kept because a nullable earlier alternative is still a useful smell (it was the tool that found
the dropped-delimiter bugs above). Concretely, SystemVerilog's former **8** always-matches *warnings*
became **6** informational *notes* (the count reframes from "one per shadowed victim" to "one per
always-succeeding source"), `ordered_choice_shadowing` stays a hard gate at `0`, and the proven-live
`interconnect` port branch is no longer flagged at all.

The residual handful is the *honest* part of the picture: a few rules (`net_port_type`, the
port-headers) are genuinely ambiguous on a bare identifier — "is this name a net type, or a data
type?" — which no amount of reordering can settle. Those are flagged for **semantic store-gating**
(consult the fact store: *is this identifier a declared nettype?*), not silently dropped. That is the
attribution rule doing its job: every one of the 52 became a ticket — most "fix the grammar," a few
"needs a semantic gate" — and none a shrug.

## Trusting the linter: certificates, not faith

The linter is the **fulcrum** of the whole sign-off model — it is the *prover* of well-formedness, the
*adjudicator* of every generator reach-failure, and the thing that turns "literal-0 coverage" from a
number you chase into a property you prove. A tool with that much riding on it must be one you
**never have to doubt.** This section explains how that trust is *earned* — not asserted.

### Why "always give a definite yes/no" is impossible

For PGEN's grammar class — stateful, data-dependent PEGs with `@predicate`s — deciding whether an
arbitrary fragment is reachable is, in general, **undecidable.** This is a mathematical wall, not a
PGEN limitation:

- The purely *structural* question (which rules are reachable from the start symbol, as a graph) *is*
  decidable — classic reduced-grammar analysis (Hopcroft–Ullman), and PGEN's reachability check is
  complete there.
- But "is this *ordered-choice arm* ever selected" depends on whether some input makes the earlier
  arms fail and this one match — a PEG language-difference question, undecidable in general.
- And `@predicate`s make it strictly worse: "can this predicate ever be true" is asking whether a
  program state is reachable — Rice's-theorem territory, provably undecidable.

So no tool — ours or anyone's — can be **complete** (catch every dead fragment, always, with a
guaranteed definite answer). Any tool that *claims* to is lying.

### Sound, not complete — the right trade for a judge

The property we actually need, and *can* guarantee, is **soundness**: when the linter commits to a
verdict, that verdict is correct. It never declares a live fragment dead, and never declares a dead
fragment live. The price of soundness is an honest third answer — **`UNKNOWN`** — for the fragments
it cannot settle. That is not a wrong answer; it is the linter refusing to guess. A judge that never
convicts the innocent (even if it sometimes returns "not proven") is exactly what you want; the
opposite trade — a complete judge that sometimes convicts the innocent — would be worse than useless,
because you would "fix" branches that were never broken.

This is why every *gating* check PGEN ships is a *sound decidable subset* and why the unsound heuristics
(general FIRST-set domination, parse-order predicate reachability, and — as of the 2026-07-05 audit —
earlier-always-succeeds shadowing under backtracking) are excluded from the gates: they would buy
completeness at the cost of soundness — the wrong direction. (Earlier-always-succeeds remains available
as a non-gating anti-pattern *hint*, not a verdict.)

### The mechanism: a certifying algorithm

Soundness on its own is a promise. To make it something you *verify* rather than *trust*, the linter
is built as a **certifying algorithm** (Mehlhorn, McConnell et al.): every verdict ships with a
checkable **certificate**, and a second, deliberately tiny program validates the certificate. You
then trust the small checker — which you can read in an afternoon — instead of the linter's complex
internals.

| Verdict | Certificate | How you check it |
|---|---|---|
| **reachable** | a **witness** — a concrete derivation *and* an input string that exercises the fragment | replay the input through the real parser; watch it hit the fragment |
| **unreachable** *(or positively-unreachable)* | a **proof** — the exact decidable argument (which sound rule fired, and the chain) | a small checker re-validates the argument |
| **`UNKNOWN`** | *(none — by design)* | it is an honest "I cannot prove this either way," never a guess |

The witness producer for the "reachable" case is the **stimuli generator** — this is the duality made
operational: the linter claims reachability, the generator *demonstrates* it. And the binding
discipline is: **no definite verdict without a certificate.** It is precisely because the linter
refuses to speak without a proof that you never have to doubt it when it does.

The **proof** verdict covers two *sound, decidable* whole-rule forms, both re-checked by a tiny
independent validator. The first is **structural unreachability** — a rule not reachable from any
root at all (a dead "useless symbol"). The second is **positive-unreachability** — a rule that *is*
structurally reachable but only ever through a `!`/`&` **lookahead** edge, never positively. This
second form matters because the witness side records *positive rule entry* (see the next section), and
a lookahead is a parser assertion that consumes no input and emits nothing — so a rule reached only
inside a lookahead can *never* be positively entered, and *can never be witnessed by construction*.
That non-witnessing is therefore **correct, not a coverage gap**, and it earns a `proof` (re-derived as
"the rule is reachable but not *positively* reachable") rather than languishing in `UNKNOWN`. The
canonical case is a guard token used only in a negative lookahead — the synthesizable-RTL grammar's
`port_direction_token`, referenced solely inside `( comma !port_direction_token port_item )*` to stop
the inner port-iteration at a direction keyword. It does real parse work, so it is *not* dead (removing
it would be wrong); it is simply un-witnessable, and the proof says so soundly.

### "Watch it hit the fragment" — how a witness is checked, rigorously

The witness check reads "replay the input through the real parser; watch it hit the fragment." That
last clause hides a subtlety worth being precise about, because the obvious way to do it is **wrong**.

The naive approach is to parse the input and then *walk the output AST*, collecting the rule name of
every node. On a grammar with **return annotations** this silently fails. A rule written
`r := … -> { … }` does not return a structural subtree — its annotation *folds the whole subtree into
a single typed value* (`ParseContent::Shaped`), which has no child nodes. So an AST walk stops at the
first annotated rule and never sees anything beneath it. On a heavily-annotated grammar like
SystemVerilog the walk collapses to **one** rule for an entire file — it would report almost
everything as un-witnessed, even though the parse genuinely exercised hundreds of rules. (The other
naive option — per-rule *call counters* — fails the opposite way: a PEG tries and backtracks
alternatives, so a counter **over-counts**, crediting rules whose match was thrown away.)

The correct source is to make the **parser itself testify** to what it parsed. PGEN's generated
parsers carry an opt-in, **transactional coverage record**: each rule, on entry, pushes its id onto a
coverage stack; the universal speculation wrapper (`try_parse`, which backs every `|`, `?`, `*`, `+`,
and lookahead) snapshots the stack's length and, on backtrack, truncates back to it — exactly as it
already rolls back the input position and the semantic state. One more piece is required for that
guarantee to actually hold: **packrat memoization composes with this record exactly the way it
composes with the semantic store.** A memo *hit* reuses a cached parse result without re-entering the
rule body — so the entry-push never fires for the cached subtree. A subtree first parsed inside a
speculation that later fails (its coverage entries truncated by the rollback) and then memo-hit on the
committed path would silently vanish from the record, even though the accepted parse genuinely
exercised it. The memo entry therefore stores the **coverage delta** its body pushed, and every cache
hit replays that delta onto the live stack — mirroring how the cached *semantic* delta is replayed on
hits. (This was found live, not hypothetically: on the regex grammar, `\Q\A\E*` parses its `\A`
through an inner speculation that fails a lookahead and is then memo-hit by the committed alternative
— pre-fix, the witness record permanently lacked the escape-tail rules, which sat in the
cert-coverage `UNKNOWN` bucket for exactly that reason.) The replay happens *inside* the current
speculation, so a later rollback still truncates it — transactionality is preserved. After a
*successful* parse, every failed attempt necessarily occurred inside some rolled-back speculation, so
the entries that survive are **exactly the rules of the accepted parse**:

- **sound** — no backtracked, thrown-away attempts (the call-counter failure mode), and
- **complete** — annotation folding cannot hide a rule, because we record the *entry*, not the
  output node (the AST-walk failure mode).

This is "verified, not trusted" applied to the witness side: the certificate is checked by the real
parser reporting its own behaviour, independent of whatever the generator *believed* it had covered.
The record is off by default (ordinary parsing pays nothing) and the mechanism is parser-agnostic —
every grammar PGEN compiles gets the same instrumentation for free.

One corollary: a witness only counts if it actually *parses*. A sample the generator believes covers a
rule, but which the real parser rejects, contributes nothing — and is reported as a labelled
sample-parse failure rather than silently dropped. This is also how generator defects surface: the
witness side of the gate doubles as a parseability check on the generator's own output (for example, it
caught the generator fusing adjacent keywords — `endprogram`+`module` → `endprogrammodule` — when
mandatory word-boundary spacing was off).

### Undecidability lives in `UNKNOWN` — and we drain it on the grammar we ship

The undecidability theorem is about *all possible grammars*. It does **not** stop us from fully
certifying the *one* grammar we sign off. The two proofs close the gap:

- For the actual grammar, we drive the `UNKNOWN` bucket to **zero** — every fragment is either
  witnessed-reachable or proven-unreachable.
- Anything stuck in `UNKNOWN` (the linter can't prove it dead *and* the generator can't witness it)
  is the flagged ticket from the attribution rule. A human adjudicates it once: the resolution either
  *produces a witness* (the grammar/generator is fixed so it becomes reachable) or *produces a proof*
  (it really is dead → removed at the source). Either way it leaves `UNKNOWN`.

When that bucket reaches zero with every certificate checking, **the shipped grammar is fully
certified**: you have not *trusted* the linter — you have *verified* every claim it made. That
certificate-coverage number, at zero `UNKNOWN`, is the objective, demonstrable statement that the
linter is trustworthy *on this grammar*.

> **The bottom line.** We do not aim for "100% complete" — that is provably impossible. We aim for
> **100% sound, with the unknown region driven to zero and never hidden.** That is achievable, it is
> provable, and it replaces *trust* with *verification* — which is stronger.

**First worked example — `json` is fully certified.** The `json` grammar is the first PGEN grammar to
reach `UNKNOWN = 0` end-to-end through the gate. Running
`ast_pipeline grammars/json.ebnf --report-certificate-coverage --entry-rule json` reports
`total=9 proof=0 witness=9 UNKNOWN=0 fully_certified=true (sample_parse_failures=0)`, identically across
seeds and sample counts: every one of the nine rules the grammar then had carried a checked reachability *witness*, none was
left unknown, and every witness re-parsed. That is the internal **well-formedness / coverage** property, not a statement about the
language: the grammar was a small subset of JSON at the time, and certified all the same. Since release `1.0.0` it is the whole
standard, held by two banks of texts from outside the grammar, and the same command reports
`total=15 proof=0 witness=15 UNKNOWN=0 fully_certified=true (sample_parse_failures=0)`.

**Rolling the gate out per grammar (Phase H).** The certificate-coverage gate is parser-agnostic, so it is
being wired to run for every PGEN grammar in turn (each grammar needs a small `parse_and_cover_<grammar>`
adapter so the witness side can replay samples through that grammar's real parser). It now runs for
`json` (fully certified), `regex` (now fully certified — see the drive arc below),
`rtl_const_expr` (fully certified), `systemverilog_preprocessor` (fully certified), `vhdl` (now fully
certified — see the drive arc below), `rtl_frontend`
(the ~5.5 MB synthesizable-RTL frontend parser, **now fully certified** — its initial wiring reported
`total=170 witness=37 UNKNOWN=133`, driven across the `.5.*` arc to `total=169 proof=1 witness=168
UNKNOWN=0` (deterministic at seeds 0/7/42, zero sample-parse failures): the last two fragments closed by
*adjudication, not reclassification* — `port_direction_token` (lookahead-only) earned a `proof` and the
engine-shadowed-dead `white_space` was removed at the source, exactly as `vhdl`'s was), `systemverilog`, and
`vhdl` (the last shipped grammar to be wired — it runs at the default depth on its flat `design_unit*`
entry and reports `total=217 witness=148 UNKNOWN=69 (sample_parse_failures=0)` at seed 0, every witness
re-parsing cleanly). With `vhdl` wired, **every shipped parser grammar now runs under the
certificate-coverage gate** — and since 2026-08-22 so do the three internal meta/annotation grammars
(`ebnf`, `return_annotation`, `semantic_annotation`), so **every one of the ten grammar families in the
DONE-BAR register is now measurable**. See *[Every family is now measurable — and what that
revealed](#every-family-is-now-measurable--and-what-that-revealed)* below for the tuples, because the
first measurement is not the comfortable one. The other grammars carry an *honest, openly
reported* `UNKNOWN` backlog still being driven toward zero — a *loud, specific* list of fragments still
awaiting a witness, never hidden, because the gate never pretends a grammar is fully certified until every
fragment carries a checked certificate. The per-grammar drives keep shrinking it: `regex` has now been
driven all the way — `98 → 19 → 7 → 5 → 3 → 2 → 0`, making **`regex` the fourth fully-certified grammar**
(after `json`, `rtl_const_expr`, and `systemverilog_preprocessor`), deterministic across seeds with zero
sample-parse failures. The arc's slices, in order: the `19→7` slice removed twelve rules proven dead by two
independent oracles; the `7→5` slice was a declarative grammar fix — all-branch `-> $text` on two
single-char alternation rules so the generator renders them fused to their prefix, `\pC`/`aD`, exactly the
lexical-annotations atomic-token rule; the `5→3` slice was the memo-hit coverage-delta replay described
above — the two rules were *already witnessed by the accepted parses*, the record just failed to say so on
memo hits; the `3→2` slice was a declarative `@sample` witnessing literal on a rule the generator
structurally could not materialize — its body references a parser-side builtin primitive with no grammar
definition; and the final `2→0` slice was the **semantic-prelude reach** described in the next section —
the last two rules were gated by a semantic-store predicate no minimal derivation could satisfy. The
memo-replay engine fix also moved every other backlog in one step with zero generation change: vhdl
`31→30`, rtl_frontend `75→73`, SystemVerilog `738→647`. For exact current per-grammar numbers, the gate's
own report is the authority.

The `vhdl` drive (`69 → 31 → 30 → 4 → 1`) then delivered the doctrine's sharpest payoff so far. After a
generator-side lexical-faithfulness fix closed the keyword-fusion family (`30 → 4`), the residual
(`based_literal`/`based_value`/`hash`/`white_space`) refused to witness for a reason no generator
improvement could cure: **the released vhdl parser was rejecting every valid based literal** (`2#1010#`).
The generated parsers' internal layout skipper hard-coded `#`-to-end-of-line comment skipping — an EBNF
meta-grammar convention, while in VHDL `#` is the based-literal delimiter — so it ate the very `#` token
the `hash := trivia /#/` rule was about to match, and `based_literal` failed on every input since the
family's first release. The engine fix gives the skipper's comment arms the same "don't swallow the token
you are matching" guard its string-terminal side always had; the three literal rules witness (`4 → 1`,
identical at seeds 0/7/42), and the same step moved `rtl_frontend` `73 → 71` and SystemVerilog
`647 → 645` (explicit comment-token rules becoming directly witnessable). This is the attribution rule
and the bug-finding-oracle role working exactly as designed: an unwitnessable fragment was *neither*
accepted as a residual *nor* chased with generator machinery — it was adjudicated, and the blame landed
on a real, shipped parser defect (ledger row `VHDL-0002`, vhdl release `1.0.4`).

The drive's final two steps (`1 → 0`) closed the same way — by adjudication, never by reclassification.
The last `UNKNOWN`, `white_space`, was proven **engine-shadowed-dead**: the generated parsers' layout
skipper consumes whitespace before any non-empty-matchable regex executes, so a pure-whitespace-class
rule can never match its own bytes on any input — reach probes parse but never witness it. The
accept-identical removal of that dead branch was deliberately **parked** when a 16-seed sweep showed it
would double the exposure of a then-open over-generation class: organic samples were failing to re-parse
at 14 of 16 seeds. Per-sample bisection proved all fourteen failures were ONE generator engine bug — the
boundary tracker's word-shape state was not transactional across discarded render attempts (see the
lexical-annotations chapter), fusing `<identifier>`+`is` thirteen times across the sweep. With that
fixed at the root (sweep `14 → 0`), the parked removal landed: **`vhdl` is the fifth fully-certified
grammar** (`total=216 witness=216 UNKNOWN=0 fully_certified=true`, zero sample-parse failures,
deterministic at seeds 0/7/42, with the 16-seed sweep staying all-zero and the external corpus still
parsing 8/8).

The skipper-comment-arm defect had a second instance — and a sharper ending. The lone SystemVerilog
cert-coverage sample-parse failure left behind by the `VHDL-0002` fix had been adjudicated as generator
over-generation ("the parser is right to reject those bytes"). A tools-first re-investigation refuted
that: bisecting the failing sample down to
`interface i #  (  ) ;timeunit 09 ns//>Mg` ⏎ `//QF.` ⏎ `/633 s;endinterface` and reading the full trace
showed the parser rejecting **grammar-valid SV** — the *dual case* the `VHDL-0002` guard cannot cover.
That guard stands a comment arm down when the *active* token's own pattern matches at the introducer;
here the parser was speculatively attempting `line_comment` (`//…`) when the skipper's `#` arm fired at
the `#` of a real ANSI `#( )` header, swallowed the rest of the line as a "comment", matched the second
comment, and **memoized** the bogus trivia span — so the true header path later died on the poisoned
memo. The fix closes the class at the root: comment arms are now suppressed **statically at parser-emit
time**, per introducer, whenever the grammar assigns that introducer a *non-comment meaning* (a terminal
whose every match mandatorily starts with it and that is not itself comment-defining — a regex-HIR
analysis over the grammar's token inventory). SV defines `#` as a real token, so its `#` arm is simply
never emitted; SV's `line_comment`/`block_comment` tokens *agree* with the `//`/`/*` arms, so those stay.
The criterion itself was sharpened by a decisive stash A/B: a first cut that suppressed arms on mere
prefix *overlap* silently regressed the generated **ebnf** parser (whose `("#" | "//") comment_content`
tokens are comment-*defining*, and whose real grammar files carry mid-rule comments the meta-grammar does
not yet structurally own) — the refined non-comment-meaning criterion leaves every such surface
byte-identical. The released SV parser bug is ledger row `SV-0001` (SV release `1.0.139`); SV
cert-coverage now reports `sample_parse_failures=0` at the canonical seeds with the witness landscape
unchanged, and vhdl/rtl_frontend lose the same theft window with every measured surface identical. This
is the attribution rule compounding: the same oracle that exposed `VHDL-0002` exposed its dual, and the
"never silently accept a residual" discipline turned a shrugged-off generator ticket into a real,
shipped-parser fix.

SystemVerilog's own `UNKNOWN`→0 drive then opened with the largest *structural* reduction available — a
textbook application of the attribution rule's second branch (the grammar is at fault, so fix the
grammar). The certificate-coverage report flagged a whole family of number-literal fragments —
`binary_number`, `octal_number`, `decimal_number`, `hex_number`, `size`, `fixed_point_number`, and their
decomposed `*_base`/`*_digit`/`*_value` helpers plus the private single-character `kw_*` tokens those
helpers consumed — as having *no reach path at all* from the real entry. Reading the grammar explained
why: an earlier cleanup (`PGEN-SV-EXH-PROOF-0021`) had consolidated `integral_number` / `real_number` /
`unsigned_number` into single clean regexes, which **severed the reference chain** that used to reach the
decomposed sub-tree, leaving the whole subgraph as orphans that did no parse work. An independent
reference-graph dead-closure from the three real entries reproduced *exactly* the 48 rules the
syntax-closure contract had already *blessed* as intentional orphans — and that contract's own drift
policy spells out the right resolution: **delete the orphan**. Removing all 48 at the source dropped
SystemVerilog's `UNKNOWN` backlog by 48 with the witness count **byte-identical** (the rules were never
reached, so no accepted parse changed), the external corpus still parsing 14/14, and no release or schema
bump — the Hopcroft–Ullman *reduced-grammar* requirement turning into an honest block of dead code
removed, exactly as `regex` (`19→7`), `systemverilog_preprocessor` (`trivia`), and `vhdl` (`white_space`)
had each done.

The next SystemVerilog step was a **reach-honesty** fix that paid off out of all proportion to its
size — the largest single `UNKNOWN` drop the gate has seen. The certificate-coverage report's reach
pass kept reporting a huge `parsed-but-routed-elsewhere` residual: hundreds of reachable rules whose
reach probe *parsed* but routed through other rules. Capturing the probes showed the dominant shape
was a fallback to a **canonical empty shell** — `module m; endmodule` or `program p; endprogram` —
for 112 of the 130 unwitnessed keyword-token rules. The cause was a collision between two mechanisms
that had never been made to compose: a rule's `@sample` *literal-override* hint (which lets the
generator emit a rule as one canonical literal instead of expanding its body) and the reach plan's
*forced descent* (which steers generation through a rule's body to witness a deeper target). When the
reach plan forced `module_declaration`'s branch — whose `@sample` is `"module m; endmodule"` — the
literal override fired *first* and emitted the shell, so the body where every gate-instantiation,
specify-block, statement and assertion keyword lives was never generated. The fix makes the two
compose: a branch-level `@sample` override stands down for exactly the branch the active reach plan is
forcing (and only then — off-reach generation is byte-identical, and a grammar with no `@sample` on a
forced branch is unaffected). That one change descended into the module/program bodies and witnessed
not just the 130 keywords but every construct and intermediate rule along those paths —
SystemVerilog `UNKNOWN` `567 → 123` in a single step (witness `726 → 1170`), deterministic with the
diverse certification pass and every other grammar byte-identical (the fully-certified roster never
runs the reach pass, and `rtl_const_expr`/`rtl_frontend`/`vhdl`/`json` carry no `@sample` at all).
SystemVerilog remains the one shipped grammar not yet fully certified, its remaining backlog (the
profile/alternate-entry `no_path` rules and a smaller constraint/sequence keyword cluster) openly
reported and still being driven toward zero.

The next SystemVerilog step drained two more with the **engine-shadowed-dead** removal first proven on
`vhdl`. `white_space` (`/[ \t\r\n]+/`) and `comment_only_source_region` were both *reachable* — the
former via `trivia`, the latter via a `source_text_item` branch — yet could never witness, because the
generated layout skipper consumes whitespace *and* comments as leading trivia before any non-empty
regex or `source_text_item` branch is tried. The reach probe confirmed it directly (both `parsed=true` /
`witnessed=false`; a comment-only file parses to an empty `source_text` with no
`comment_only_source_region` node in *any* AST), so by the attribution rule they are genuinely dead and
the resolution is the literal-0 **delete the orphan** path — exactly `vhdl`'s `white_space` again, one
level up for `comment_only_source_region`. Removing both, with their dead references (the `trivia`
whitespace arm and the `source_text_item` branch), dropped SystemVerilog `UNKNOWN` `123 → 121` with the
witness count **byte-identical** (`1170`, no collateral), `spf=0` at seeds 0/7/42, the external corpus
still 14/14, and no release or schema bump — neither rule ever appeared in an accepted parse, so the
wire shape is unchanged and the declared `source_text_item` union simply narrows to the seven kinds that
can actually occur.

The next SystemVerilog step was the **rule-level twin** of the reach-honesty `@sample` stand-down that
delivered `567 → 123`. After that branch-level fix descended into the module/program *bodies*, a cluster
of expression-context rules — `cast`, `concatenation`, `conditional_expression`, `cond_pattern`,
`assignment_pattern_entry`, the `inside_expression` family, and the intermediate rules beneath them —
*still* would not witness. The reach pass routes a deep expression target through the module's **ANSI
port list** (`module_ansi_header → list_of_port_declarations → ansi_port_declaration`, whose named-port
form `.p(expression)` is the shallowest place an `expression` is reachable), and the generated witness was
always the fixed shell `module m(input logic a);endmodule`. That string is the tell: it is exactly the
*rule-level* `@sample` literal on `module_ansi_header`. The earlier fix taught a **branch-level** `@sample`
override (the one attached to a specific ordered-choice arm) to stand down for the arm a reach plan is
forcing — but `module_ansi_header`'s hint is attached to the **whole rule**, and a rule-level override
fires at rule *entry*, before any of the body (and its forced descent into the port list) is generated. So
the plan steered correctly all the way to `module_ansi_header` and was then short-circuited one level
above the port. The fix is the rule-level analogue: a rule-level `@sample`/`@probe_sample` override now
stands down whenever the active reach plan forces *any* decision **inside that rule's body** (an
ordered-choice branch or a quantifier the path crosses) — i.e. when the plan must descend *through* the
rule to reach its target. Off-reach generation, and any rule the plan does not steer into, keep the
literal exactly as before (byte-identical), and grammars with no such hint — the entire fully-certified
roster — are untouched. The criterion is keyed purely on the plan's own forced-decision set, never a rule
name, so it is parser-agnostic. With it, the whole M1a expression cluster descends through a real port and
witnesses: SystemVerilog `UNKNOWN` `121 → 93` in one step (witness `1170 → 1198`), deterministic across
seeds 0/7/42 with zero sample-parse failures, every other grammar byte-identical. The residual is the
honest remainder — the adjudicated alternate-entry/profile `no_path` rules, a second expression cluster
that reaches its context but routes through a *sibling* rule, the constraint/sequence over-generation and
store-gated identifier classes, and the property/sequence temporal operators — each openly reported and
still being driven toward zero.

The next SystemVerilog step closed part of that *"reaches its context but routes through a sibling"*
cluster. Those rules (`bit_select_expression`, `array_range_expression`, `context_member_method_call`,
…) reach the right parse context, but the witness pass steered the reach path only to the target rule
`R`'s **reference site** — never `R`'s *own* internal structure — so under minimal generation `R`
rendered its shallowest form (root `Or`→first alternative, `?`/`*`→zero), which is *sibling-ambiguous*:
a degenerate first alternative that is a bare pass-through an earlier sibling also accepts, or a
distinguishing token sitting behind a not-taken optional. The PEG then re-attributes `R`'s bytes to that
earlier sibling, and `R` never witnesses. The fix is a **target-own-structure reach pass**: for each
still-`UNKNOWN` rule it *also* forces `R`'s own top-level ordered choice to a non-degenerate alternative
(trying the distinguishing arms before the degenerate one) and every optional inside `R`'s body to expand
once — on top of the base reach plan — so `R` renders a *distinguishing* form the parser attributes to
`R` itself. Two properties keep it honest and grammar-neutral. It is keyed purely on the rule's `ASTNode`
structure (`(rule, node-path)`), never a rule or grammar name. And it runs as a final pass over **only**
the rules still `UNKNOWN` after the diverse / recursive-reach / plannable passes — so a grammar those
passes already fully certify has an empty residual and this pass never generates a probe at all (it is
*truly inert* for the certified roster, not merely cheap; this matters because the pass is parser-agnostic
and would otherwise add cost to a deep-recursive grammar like `rtl_const_expr` that gains nothing from
it). It moved SystemVerilog `UNKNOWN` `93 → 90` (witness `1198 → 1201`), deterministic across seeds 0/7/42
with every other grammar byte-identical. The residual cluster it could *not* close is the honest next
ticket: a handful of carriers whose distinguishing form is still absorbed by an earlier sibling at the
**parent** ordered choice, regardless of `R`'s own shape — a *parent-commit* problem the reach plan must
solve one level up.

The next SystemVerilog step extended the target-own-structure pass *one level deeper* — forcing not just a
rule `R`'s own ordered choice and optionals, but the **distinguishing structure of a mandatory child
rule** `R` references. Some carriers render a non-degenerate top-level form yet still fail to witness
because the bytes that distinguish them live in a *separate* mandatory sub-rule the original walker never
descended into (the generation-input AST stores a rule reference as a leaf token, so the child's body is
not inlined). A bounded mandatory-reference walker (sequence elements, min-1 `+`-group elements, `Atom::Node`
groups, and `rule_reference` tokens — skipping min-0 quantifiers, un-forced `Or` branches, and lookaheads)
now installs the child's own forcing on top of `R`'s plan, keyed purely on `(child, node-path)`, and runs
only over the rules still `UNKNOWN` after the earlier passes (so it is inert for the certified roster). It
moved SystemVerilog `UNKNOWN` `90 → 89` (witness `1201 → 1202`, deterministic at seeds 0/7/42) — closing
`sequence_method_call`, whose distinguishing call form needed its mandatory child forced. The residual it
could *not* close sharpened the next ticket: a few carriers whose forced distinguishing form is *still*
re-attributed to a sibling at the parent ordered choice — the parent-commit-hard class named above.

A later step added the pass's **third** tier, and it is worth stating what makes it a *different* lever
rather than more of the same. The first tier forces the target rule's own body; the second forces the
target's mandatory children. Both look *downward* from the target. But a target reached through a
**min-0 quantified** reference — the shape left-recursion elimination synthesizes for every recursive
rule, `X := X_lr_base ( X_lr_suffix )*` — has a third dependency the plan never decides: the mandatory
**sibling** rendered immediately before it, its *seed*. A min-0 continuation commits only if the seed's
derivation stops short of the continuation's own leading token; when the seed's choice carries a
catch-all alternative that spans that token, longest-match hands the seed the whole operand, the
quantifier matches zero times, and the target is **entered but never committed**. The probe is
structurally correct and still reports `parsed=true witnessed_target=false`, which is exactly the
reading that makes this class so easy to misdiagnose as a routing failure. It is measurable in one line
with `--dump-rule-outcome-counts-json`: on an isolating grammar whose recursive rule has both a
discriminating arm and a catch-all, the suffix rule is `entries=1 committed=0` on the catch-all seed and
`entries=3 committed=1` on the discriminating one. The **seed-diversification** tier enumerates the
alternatives of every mandatory rule-reference sibling preceding the quantified site at the reach path's
final hop, keyed — like the other two tiers — purely on `ASTNode` structure and the hop chain the plan
actually installed, never on a rule name and never on the eliminator's `_lr_` spelling. It gates on
min-0 deliberately: a min-1 continuation must be committed or the parse rejects, so it has no
zero-iteration escape and therefore no shadowing hazard. On the isolating grammar it moves
`UNKNOWN 1 → 0` (`fully_certified=true`) at every combination of `--count 1/2/3` × `--seed 0/7/42`, with
every other grammar's certificate line byte-identical and the generated parsers byte-identical — this is
a stimuli-generation change and cannot reach a shipped parser. Its honest bound is stated rather than
implied: only the final hop is scanned, so a seed shadowing an *intermediate* hop is outside the axis.

The next SystemVerilog step was the second branch of the attribution rule again — **the grammar is at
fault, so fix the grammar** — and it is a textbook instance of the *delimiter-drop* class the
SystemVerilog grammar's LRM extraction keeps producing. The streaming-concatenation family
(`{ >> {a, b} }`, `{ << 4 {a with [3:0]} }`) had two delimiters dropped: `stream_concatenation` lost the
literal `{ }` that wrap its stream-expression list, and `stream_expression` lost the literal `[ ]` around
its `with`-clause range — so `array_range_expression` (which lives only inside that bracketed range) was
**unreachable**, and the cert-coverage gate could never witness it (a reach probe entered it `0` times
versus `110` for the witnessing two-expression form). Restoring the delimiters per IEEE 1800 §A.8.1
(`stream_concatenation := lbrace stream_expression ( comma stream_expression )* rbrace`,
`stream_expression := expression ( kw_with lbrack array_range_expression rbrack )?`) makes the fragment
reachable — and, exactly as the delimiter-drop class so often does, *also closes a real parse gap*: the
LRM with-bracket form `{<< 4 {a with [3:0]}}` was rejected on every prior release (released-parser bug
`SV-0002`, SV release `1.0.140`). Restoring the mandatory inner brace then surfaced a second, subtler
defect — a PEG greediness in `streaming_concatenation`'s optional `( slice_size )?`, whose
`constant_expression` branch would consume the very brace-concatenation that *is* the mandatory
stream-concatenation and then fail without backtracking (which would have regressed the canonical
`{>> {data}}` forms real UVM uses). The fix is the idiomatic PEG guard: `( slice_size &lbrace )?`, encoding
the LRM structural fact that a slice-size is always followed by the stream-concatenation's `{`. This is the
duality and the bug-finding-oracle role compounding once more: a single unwitnessable fragment was neither
accepted as a residual nor chased in the generator — it was adjudicated to the grammar, the fix restored
LRM fidelity, and the restoration exposed (and the tools then caught, before it shipped) a downstream
greediness regression. It moved SystemVerilog `UNKNOWN` `89 → 88` (witness `1202 → 1203`, deterministic at
seeds 0/7/42, `spf=0`, every other grammar byte-identical), with the SV external corpus still parsing
14/14. Because the restructure also changed `stream_concatenation`'s `body` from a raw quantified node to a
clean array, it is the family's first shape-changing release in a while (AST-dump schema `3 → 4`).

The SystemVerilog drive's next payoff was a *cert-neutral* one — and it shows the bug-finding-oracle
role does not depend on the `UNKNOWN` number moving at all. Two adjudication slices on the residual
carrier `context_member_method_call` (the store-gated `head.member[idx].method()` rule) first **refuted a
mis-diagnosis**: an earlier note had called the rule a "real parser bug — `a.b[0].c()` is rejected", but a
tools-first re-check showed the rule's `@predicate: { name: has_fact, args: [variable_binding, $head], phase: post }`
is live (`$head` names the `head` key of the rule's own template) and the form
*parses and witnesses* with a declared head (`int a; … a.b[0].c()`) — the rule's cert `UNKNOWN` is a
store-gated **witness-reach gap** (the generator can't yet synthesise the name-coupled binding prelude the
gate needs), not a parser defect. But *chasing why a class-handle head would not witness* then surfaced a
genuine, separate released-parser bug: a module-scope class-handle declaration `C a;` (with `C` a declared
class) was mis-parsed as a **`net_declaration`**, because the `net_declaration` user-nettype branch's
`checked_nettype_identifier` was gated by the under-specified `has_fact(type_name, $body)` — and a class is
*also* a `type_name`, so a class name satisfied the nettype gate. The mis-route emitted no `variable_binding`
fact, so class-handle member-method chains were rejected. This is the store-consultation discipline applied
to a gate that *was* consulting the store but with too weak a predicate: the fix tightens it to
`fact_attribute_equals(type_name, $body, declaration_family, nettype)` (the proven
`known_unscoped_block_class_type` pattern), so a class no longer passes for a nettype and `C a;` routes to
`data_declaration` (the LRM-correct categorisation — a class is not a net type). It moved SystemVerilog's
cert `UNKNOWN` not at all (`88`, byte-identical at seeds 0/7/42, witness set unchanged) — the fix is a
correctness re-route, and closing `context_member_method_call`'s witness is the separate generator pass — but
it fixed a real bug shipped in every prior release (ledger `SV-0003`, SV release `1.0.141`), with the SV
external corpus still `14/14` and a new shape-contract lock pinning that `C a;` binds as a variable. The
attribution rule compounding once more: the same drive that drained the structural residual also turns a
*non-witness* into a real, shipped-parser fix — even when the coverage number itself does not move.

The next SystemVerilog step is the attribution rule's *third* outcome — neither a generator-reach fix nor
a grammar parse-gap repair, but the clean removal of a genuinely **dead branch at its source**.
`bit_select_expression` (the `[ … ]` select content) carried four alternatives, the first being
`direct_index_method_call` — a `head.method()` form inside a bit-select. But that branch never wins: its
sibling `method_call` (whose `( dot method_call_body )*` chains at least as far) subsumes every input it
could match, and a tools-first sweep confirmed it — the rule sat in the never-witnessed `UNKNOWN` set,
produced **zero** committed AST nodes on six inputs shaped exactly for it (`b[c.d()]`, `b[this.d()]`,
`b[pkg::c.d()]`, …, all routing to `method`), and no test fixture or corpus parse ever committed it. By the
attribution rule, a rule that is neither linter-provably-unreachable nor generator-witnessable *and* is
structurally subsumed is a **dead branch the grammar should not carry**, so the fix is to delete it at the
source (along with its now-orphan rule). The decisive proof is the A/B: regenerating the parser without it
left the witness set **byte-identical** (`witness 1203` unchanged, `spf=0`, the SV external corpus still
parsing `14/14`, deterministic at seeds 0/7/42) while the rule itself left the set — `UNKNOWN 88 → 87`.
Because no accepted input's parse or AST changes, the wire behaviour is identical and the release/schema do
not move: a pure, verified subtraction of dead weight.

The next SystemVerilog step was the attribution rule's *second* branch once more — **the grammar is at fault,
fix the grammar** — and a textbook instance of the *delimiter-drop* class the SV LRM extraction keeps
producing (the same family as the `SV-0002` streaming fix). The certificate-coverage report flagged
`goto_repetition` as a reachable-but-unwitnessed `UNKNOWN`. Its rule was `goto_repetition := ( implies
const_or_range_expression )` — a bare `-> const_or_range_expression`; but `->` is *also* the implication
operator, so the generator's bare `-> N` was always re-attributed to an expression and `goto_repetition`
never positively witnessed. Reading the grammar showed the defect was *family-wide*: the entire
`boolean_abbrev` sequence-repetition family had dropped the literal `[ ]` brackets the LRM mandates —
`consecutive_repetition` (`[* N]` / `[*]` / `[+]`), `goto_repetition` (`[-> N]`), and
`non_consecutive_repetition` (`[= N]`, both profiles) — and the call site `expression_or_dist ( boolean_abbrev
)?` added none. Tools-first confirmed the dual symptom this delimiter-drop always carries: every LRM-valid
bracketed form (`a[*3]`, `a[*]`, `a[+]`, `a[->2]`, `a[=2]`) was **rejected** — the grammar refused valid
IEEE 1800 §A.8.1 SystemVerilog — while the bracket-less spellings `a*3` / `a=2` were wrongly *accepted*. The
LRM ground truth (the extracted `goto_repetition ::= [-> const_or_range_expression ]`,
`non_consecutive_repetition ::= [= const_or_range_expression ]`, and §A.8.1's bracketed
`consecutive_repetition`) is unambiguous, so the fix restores the `[ ]` across the family using the proven
in-grammar bracket idiom (`lbrack op const_or_range_expression rbrack`, the `range` captured at `$3`). The
emitted `{kind, range}` / `{range}` shape is byte-identical — the brackets are parsed then folded away by the
return annotation — so the release does **not** change the AST-dump schema. Post-fix the bracketed forms parse,
the bare spellings are correctly rejected (a bare `a*3` still parses as a *multiplication expression*, so
nothing valid regresses), and `goto_repetition` becomes distinguishable and witnesses: SystemVerilog `UNKNOWN
88 → 87 → 86` (witness `1203 → 1204`, deterministic at seeds 0/7/42, `spf=0`, zero newly-unknown), with the SV
external corpus still parsing `14/14` and the shape-contract green. This is the delimiter-drop class and the
bug-finding-oracle role compounding yet again: an unwitnessable fragment was neither accepted as a residual
nor chased in the generator — it was adjudicated grammar-first, the fix restored LRM fidelity, and the
restoration closed a real, shipped parse bug (ledger row `SV-0004`, SV release `1.0.142`).

### Every family is now measurable — and what that revealed

For most of Phase H the roll-out sentence was *"every **shipped** parser grammar now runs under the
certificate-coverage gate."* That sentence was true, and it is exactly how three families spent two
months outside the instrument. `ebnf` (the meta-grammar PGEN reads grammars with), `return_annotation`
and `semantic_annotation` (the annotation pair) are not shipped parser families in the delivery sense,
so they were never in the enumeration — but they **are** three of the ten families in the DONE-BAR
register, each with a live status row.

They were not unmeasured because something was missing. All three were registered under their own
names with a working parser, and their generated artifacts already exported the whole coverage API
(`enable_coverage`, `exercised_rule_names`, `parse_full_from`) — codegen emits that instrumentation
unconditionally. The only thing absent was the registry table's `parse_and_cover` field, which the
report checks before it will run. Wiring it is three small adapter functions, identical in shape to
`parse_and_cover_json`; no grammar, codegen or generated artifact changed.

The first measurement (2026-08-22, `--count 40`, canonical entry, byte-identical at seeds 0/7/42 —
tuple *and* `UNKNOWN` set):

| grammar | entry | total | proof | witness | `UNKNOWN` | `fully_certified` |
|---|---|---|---|---|---|---|
| `ebnf` | `grammar_file` | 144 | 0 | 109 | **35** | `false` |
| `return_annotation` | `return_annotation` | 35 | 0 | 33 | **2** | `false` |
| `semantic_annotation` | `semantic_annotation` | 114 | 0 | 80 | **34** | `false` |

**71 uncertified rules that no report could previously have shown, because every report refused before
it started.** These three lanes are also the cheapest in the repository — 0.06 s to 0.38 s each — so
the cost of not measuring them was never runtime; it was that nobody had asked.

Two things follow, and both are worth stating plainly because the comfortable reading of them is wrong:

- **`UNKNOWN=0` across the project is not met, and was not met before.** SystemVerilog reached
  `UNKNOWN=0` the same day, and it is tempting to read that as the last blocker falling. It removed the
  last *known* blocker. A family outside the instrument reports nothing, and nothing is not zero.
- **64 of the 71 are dead-rule *candidates*, not reach gaps.** The pass reports no reach path from the
  entry for 31 of `ebnf`'s 35, 31 of `semantic_annotation`'s 34, and both of `return_annotation`'s. That
  makes the follow-on work a linter adjudication — *is this rule genuinely dead, entry-relative, or a
  real gap?* — rather than the witness-generation drives the shipped families needed. It is also why
  the residual must not be closed by deleting rules: a dead-rule candidate is a verdict to adjudicate,
  and where a rule is legitimately entry-relative the answer is an entry-union certificate, exactly as
  SystemVerilog's was.

A third observation came free with the wiring, and it is the one with the widest blast radius.
`ebnf` reports 11–13 of its 40 generated samples as `sample_parse_failures`, and `semantic_annotation`
2–4 — while all seven previously-wired families report zero. A generated sample its own family's parser
rejects is a disagreement between the generator and the parser about what `grammars/<g>.ebnf` means,
and PGEN ships both halves.

Diagnosing it was, briefly, impossible — and for a reason worth recording, because the defect was in
the *report*, not the parser. Every such failure was labelled `(no detail-capable parser registered)`,
which was **false**: a working detail parser existed for nine of the thirteen registry rows, reachable
through a *different* dispatch that the label path did not consult. Two independently-authored tables
answered one question — *is there a detail-capable parser for this grammar?* — and disagreed, and the
one that printed was the one that knew less. The fix was not to fill in the nine missing entries but to
**delete the duplicate table**: it had exactly one reader, so `parse_error` now delegates to the single
surviving dispatch and the two answers can no longer drift apart. The cert tuples are byte-identical
across that change — a label must never move a classification — and the failures now read like
failures:

```text
[1] error: Parser did not consume full input at position 0 [furthest_position=3, +3 bytes deeper …]
[1] sample (5 bytes): /***/
```

That first line was worth pausing on, and following it produced the sharpest finding of the whole
sequence.

### The `ebnf` meta-grammar cannot parse a block comment

`/***/` is a block comment in the very language `ebnf.ebnf` describes. So is `/* x */` — and that one
is rejected too. Every block-comment and documentation-comment form the grammar defines fails, while
line comments parse normally:

| input | verdict |
|---|---|
| `/**/` · `/***/` · `/* x */` · `/** d */` | **reject** |
| `# line` | accept |

> ⭐ **The dialect has TWO line-comment spellings, and until 2026-09-03 the hand-written frontend knew
> one of them.** `grammars/ebnf.ebnf:583-586` reads `line_comment := ("#" | "//") comment_content` — so
> a `//` line is valid EBNF by the project's own meta-grammar. `pgen::ebnf_frontend` recognised only
> `#`: a `//` line at top level was dropped as an unrecognised line, one at column 0 inside a rule
> body was swallowed into the preceding return-annotation payload, and one mid-line would have been
> read as a regex literal. The shipped SystemVerilog grammar carries 77 such lines (35 top-level runs,
> 2 inside payloads, 0 mid-body), which is why nothing broke and nothing was noticed.
> `EBNF-FRONTEND-SILENT-TRUNCATION.6` (`PGEN-EBNF-FRONTEND-SILENT-TRUNCATION-0002`) made `//` a line
> comment everywhere the meta-grammar says it is — top-level scanner, body collector, tokenizer,
> delimiter tracker — and, the leaf's own subject, **excluded both comment spellings from inline
> return-annotation payloads**: an indented `#` comment on the line after `-> {kind: "x"}` used to ride
> inside the token, so `classify_return_annotation` filed it as `return_scalar` (14 tokens in 11
> shipped rules) and a one-word comment edit at those sites moved the `ebnf_raw_ast` digest that
> `BASELINE-IDENTITY`, `SV-CONTRACT-CURRENCY` and `PARSE-COST-RATCHET` key on. The generated parser
> never saw the difference — the code generator re-reads the balanced payload — so this is a fix to
> the *envelope* three doctrines hash, not to any parser: the SV digest moves exactly once, with the
> fix, and a comment-only edit no longer moves it. A column-0 `//` still terminates a rule body
> exactly as a column-0 `#` did — until `.2` (`PGEN-EBNF-FRONTEND-SILENT-TRUNCATION-0005`, the same day) retired that
> terminator too. **What ends a rule body is what the meta-grammar says ends it**: `grammar_file :=
> (include_directive | semantic_annotation | grammar_rule | comment | whitespace)*` — a rule runs to the next rule
> header, `@` annotation, `[>` directive or include directive, and a blank line or a comment line at *any* column
> is trivia inside it. The worked pair is the tree's founding experiment: `a := b\n   # note\n   | c\n   | d` and
> `a := b\n# note\n   | c\n   | d` differ only in the leading whitespace of the comment line and both declare THREE
> alternatives — the old frontend read 3 and 1. The hand-written frontend had ended the body at a column-0 blank or comment line as well,
> which is how `SV-CORPUS-GRAD.3.19` lost two `use_clause` alternatives to a comment and how doctrine **36**,
> `EBNF-ALTERNATIVE-PARITY` (`.1`), measured both shapes as live *source 2 vs IR 1* the day it was registered:
> on every commit the parser generated from `ebnf.ebnf` and the hand-written frontend must agree on how many
> alternatives every rule of every tracked grammar has (14 grammars, 4 075 rules, 4 s) — the count that reads
> the `.6` phantom as 1 vs 4 where the token-positional differential had filed it as unverified tail. Measured
> before `.2` landed: exactly one tracked site changed its reading, a dead `-> $2` after a blank line in
> `grammars/return_annotation.ebnf` that the old frontend had dropped for seven months; it is removed with an
> explanation so the shipped return-annotation parser is byte-identical, and the language question it raises
> is routed, not decided by a frontend fix.

> ⭐ **One construct the meta-grammar allows and the frontend now refuses out loud** (`EBNF-FRONTEND-SILENT-TRUNCATION.4`,
> `-0006`): an inline `->` return annotation *inside* a parenthesized or optional group — `( b -> {kind: "x"} | c )`.
> `ebnf.ebnf` derives it (`grouped_expression := "(" rule_expression ")"`, and an alternation may carry a per-branch
> `return_annotation`), but the generator's IR attaches return annotations per top-level branch only, and the
> hand-written frontend used to skip the `->` and read the `{…}` that followed as a **braced quantifier** of the
> preceding element — a misread into a different syntactic category, surfacing (if at all) as an "Unknown quantifier"
> with no location. It is now refused at the byte, naming the rule and the workaround: lift the group into a named
> rule and annotate its alternatives there (AST-transparent). No tracked grammar uses the shape; implementing it is
> `.4b`.

> ⭐ **A grammar file is decoded like every other user source** (`EBNF-FRONTEND-SILENT-TRUNCATION.5`, `-0007`): UTF-8
> with or without a BOM, UTF-16 with a BOM, and otherwise ISO-8859-1 byte-per-character — through the same
> `pgen::source_text` decoder the corpus probes use (`SV-CORPUS-GRAD.12c.1`). Until then all four grammar readers
> called `fs::read_to_string`, so a `©` in a Latin-1 header comment refused the whole file with *"stream did not
> contain valid UTF-8"*. A non-UTF-8 grammar now reads to the *same* `raw_ast` as its UTF-8 twin (so its semantic
> digest is the same), a one-line `source-encoding:` notice goes to stderr, and corruption — a BOM over invalid
> bytes, an odd-length UTF-16 body — is still refused, with the file offset.

Two independent engines — the grammar interpreter and the generated parser — return identical
verdicts down to the same `furthest_position`, so this is a property of the grammar, not an artefact
of one tool.

The cause is not the generator, which was the natural suspect: the grammar contains regex terminals
that **cannot compile**.

```ebnf
block_comment_content := /((?:[^*]|\*(?!\/))*)/
```

Rust's `regex` crate does not support look-around — deliberately, because it is what buys linear-time
matching. So this pattern fails to compile *on every invocation*, and the rule matches nothing on any
input, forever. Bisecting the construct with controls confirms it precisely: `([^*]*)`, `((?:[^*])*)`,
`((?:[^*]|x)*)` and `(a(?:b)?)` all work; every arm carrying `(?!…)` or `(?=…)` fails, including
`(a(?!b))` against the single byte `a`, where the assertion is trivially satisfied.

### Why it stayed hidden, and why that is the transferable part

The engine does report it. It reports it at `[PGEN][LOW]`, through the ordinary **speculative-parse
failure** channel — the same channel a healthy *"this alternative didn't match, try the next one"*
uses, and which a PEG engine exists to swallow. At default verbosity the message appears **zero**
times.

That puts two facts with completely different lifetimes on one wire:

| | a branch that didn't match | a terminal that cannot compile |
|---|---|---|
| depends on the input | yes | **no** |
| will differ next run | yes | **no** |
| means the grammar is wrong | no | **yes** |
| how it is reported | rule-exit error, swallowed | *identical* |

The diagnostic tell is a rule returning `furthest_position=0` on an input that exercises none of the
suspicious syntax. A branch that merely failed to match matches *something*, somewhere;
`block_comment_content` reached byte 0 on `abc`, which is a rule that never ran.

### It had already been fixed — in the wrong layer

SystemVerilog hit this same construct twice and was repaired for it, with the reasoning committed into
`grammars/systemverilog.ebnf` as a comment. There it was not merely a dead rule: every failed compile
forced a backtrack, and the retries concentrated into 96 invocations at a single byte offset in a
five-second window, making it the dominant source of catastrophic backtracking behind a **>180 s
hang**. So the class costs speed as well as correctness. The repair was to move the assertion out of
the regex and into a grammar-level `!rule` negative lookahead, which the PEG engine supports natively
as a zero-width assertion.

None of that reached the other grammars, because the fix landed as an *edit* rather than as a *check*.
A live census finds six uses across three grammars still carrying it. And `--lint-grammar` — which
already refuses grammars for undefined references and non-terminating rules, both of them "this rule
can never match" verdicts — reports this one zero times, even though *"does this regex terminal
compile?"* is decidable from the grammar text alone, with no input, no parse and no generated parser.

⭐ A defect class that has already been fixed once and is still live elsewhere is evidence about the
*layer* the fix landed in, not about the diligence of whoever fixed it. That is why the follow-up work
is split in two: repairing the six instances, and adding the static check that makes a seventh
un-landable.

### The check: `uncompilable_regex_terminals`

The static half landed first. `--lint-grammar` now carries an error class beside
`undefined_references` — its structural dual, since both describe a rule that can never match:

```text
grammar lint: 'ebnf' (144 rules) — … undefined_references=0 (error),
  uncompilable_regex_terminals=3 (error), …
  [error] grammar well-formedness ERROR: rule 'block_comment_content' has a regex terminal at root
  that does NOT COMPILE — the rule can never match anything, on any input.
  Pattern: /((?:[^*]|\*(?!\/))*)/ — look-around, including look-ahead and look-behind, is not supported.
Error: grammar 'ebnf' has 3 uncompilable regex terminal(s)
```

Two decisions in it are worth stating, because the obvious implementation gets both wrong.

**It checks whether the terminal compiles — not whether it contains `(?`.** The defect was found as
"look-around", so the tempting check is to reject that spelling. It is wrong in both directions at
once: *unsound*, because `(?i)`, `(?s:.)` and `(?:…)` share the prefix, are perfectly valid, and are
used across the shipped grammars; and *incomplete*, because `(a)\1` fails to compile too and a
look-around-shaped check never sees it. Compiling the pattern is the only formulation exactly as
strict as the runtime — no more, no less. When a defect is discovered through one instance of a
property, check the property, not the instance's spelling.

**It compiles the pattern the way the runtime does** — `\A(?:{pattern})`, the exact wrapping the
generator uses. A bare `Regex::new(pattern)` would be a re-implementation of the thing under test,
free to disagree with the parser in either direction, and would agree with a *model* of the runtime
rather than the runtime.

There is a bonus in this that is worth more than the check itself. The census in the previous section
was produced by reading grammar text; this class produces the same census by *compiling every
terminal*. The two share no code, and across all twelve authored grammars they agree exactly —
`ebnf` 3, `semantic_annotation` 2, every other grammar 0. That independently confirms two judgements
that had until then been made by hand: that `regex.ebnf`'s look-around tokens really are string
literals rather than uses, and that SystemVerilog's earlier repair really did take.

An error class that fires on real defects the day it lands is not a broken gate — it is the tool
working. The exposure was measured before landing rather than assumed: exactly one tracked gate reads
a `--lint-grammar` exit code, its contract names `grammars/systemverilog.ebnf`, and that grammar reads
zero.

### The repair: what replaces a look-around, and what it costs

A regex terminal in PGEN is **atomic**. It matches maximally, once, and never gives characters back
when the element after it fails. One command shows this, and it is worth running before believing it:

```text
probe := /a*/ "ab"        on input 'aaab'
#   backtracking  => /a*/ gives back to 'aa', then "ab" matches => ACCEPT
#   atomic-greedy => /a*/ eats 'aaa', then "ab" sees 'b'        => REJECT
INTERPRET-PARSE: … accepted=false furthest_position=0           ⇒ ATOMIC
```

That single measurement closes what looks like an open design question. The classic C-comment
pattern — `(?:[^*]|\*+[^*/])*\**` — and every lazy variant depend on give-back, so **no pure-regex
spelling of "run up to but not including `*/`" exists here**. Which is precisely why the original
author reached for look-around: with nothing to give back, the terminator test has to happen *inside*
the pattern, and Rust's `regex` will not do that. The assertion has to leave the regex entirely.

Where it goes is a grammar-level negative lookahead, which the PEG engine supports as a zero-width
assertion:

```ebnf
block_comment_content := ( !"*/" builtin_any_char )*
    -> $text
```

**This was a lookup, not a design.** `grammars/regex.ebnf` already solves the same problem eleven
times — `comment_text = ( !")" builtin_any_char )* -> $text`, plus seven `callout_*_payload` rules —
and its own comment records the contract that matters to a consumer: *"Consumers always read a string
`text`."* Reading the shipped prior art first replaced an argument about spellings with a citation.

**`$text` is what `$1` already meant, when the capture spanned the whole pattern.** Three of the five
repaired rules carried a group wrapping the entire regex, so `$1` was the whole match, and `$text` is
the whole match — the annotation changes spelling, not meaning.

**But when the capture was a *sub*-span, a named helper rule is mandatory.** This is the part that is
easy to get wrong, and the cheaper-looking spelling is the wrong one. `multiline_string` kept its
`"""` delimiters inside the old pattern, so `$1` was the body alone. Inlining the run keeps the
delimiters as terminals but binds the annotation to a **repetition**, not a string:

```text
'"""' ( !'"""' builtin_any_char )* '"""'  -> {…, value: $2}
  value = [ [[], "a"], [[], "b"], [[], "\""], [[], "c"] ]     ← nested per-iteration array
'"""' multiline_string_content '"""'      -> {…, value: $2}
  value = "ab\"c"                                             ← the flat body string, as before
```

The second form — a named helper carrying `-> $text` — is the one that preserves the consumer's type.
An inline group silently changes an AST field from a string to a nested array, and nothing about the
grammar text warns you.

**What the repair moved, measured.** Every one of these rules was inert beforehand, so each accept set
moves *from the empty set*: the transition is a widening on every axis and a narrowing on none, by
construction rather than by sampling. On the certificate axis:

| grammar | before | after |
|---|---|---|
| `ebnf` | `total=144 witness=109 UNKNOWN=35`, `spf=13` | `total=144 witness=111 UNKNOWN=33`, `spf=8` |
| `semantic_annotation` | `total=114 witness=80 UNKNOWN=34` | `total=115 witness=82 UNKNOWN=33` |

The counts are the uninteresting half. Set-differencing the dumped `UNKNOWN` lists shows `ebnf` lost
**exactly** `block_comment` and `block_comment_content` and gained nothing, and `semantic_annotation`
lost **exactly** `multiline_string` — the `total` rising by one because the new helper rule is
certified on arrival. A count can move for reasons a fix did not cause; naming the rules is what makes
the before/after a claim rather than a coincidence.

**Three of the five repaired rules are still `UNKNOWN`, and that is the correct outcome.** Their
parents — `semantic_predicate`, `action_block`, and `semantic_annotation`'s lexical `block_comment` —
are referenced by no rule at all, so they sit in the certificate pass's *"no reach path from the
entry"* set. Repairing a terminal cannot make its rule reachable. The repair could only move the
reachable half, and it moved all of it; the rest is a dead-rule adjudication, and one that can only
now be made honestly, because before the repair these rules were inert for a reason that had nothing
to do with whether anyone referenced them.

### A second way a terminal never matches: the layout skipper reaches it first

The look-around class above is one mechanism. Here is another, found the moment the certificate
residual of the same three grammars was adjudicated rule by rule — and it is worth its own section
because the symptom is *identical* and the cause is in a different subsystem entirely.

`grammars/semantic_annotation.ebnf` declares a set literal:

```ebnf
set_value   := "#{" /\s*/ (set_element (/\s*/ "," /\s*/ set_element)*)? /\s*/ "}"
set_element := annotation_value
```

Neither rule could match on any input. The reproducer needs its control to be readable at all:

```text
@type: #{"a", "b"}    ->  REJECT   Backtrack at position 7
@type: {"a": 1}       ->  PASS     (the object control — same shape, no '#')
```

Position 7 is the `#`. The trace names the mechanism as a **position jump**, and it is the whole
diagnosis in three lines:

```text
🚪 Entering branch 4/5 for rule 'structured_value' at position 7   <- set_value, standing on the '#'
💾 Memo miss for rule 39 at position 7 - computing fresh result
🔤 Attempting to match terminal '#{' at position 18 (end: 20)      <- its FIRST terminal, at EOF
❌ Terminal '#{' failed at position 18 - found '<EOF>'
```

The rule is entered at 7 and its own first terminal is attempted at 18. Something consumed the rest
of the input between rule entry and the first match attempt: the **layout skipper**, treating `#` as
a line-comment introducer and running to end of line.

> **Superseded on 2026-12-16 (`ENGINE-UNIVERSAL-SERVICES.161`).** The three comment marks below were the engine's own, and no
> rule for suppressing them could make that right: the grammar file is the only definition of a language. They are gone.
> A grammar declares its comments with [`@comments`](annotation-system.md#grammar-level-comments-comments-engine-universal-services161), and a parser
> skips what is declared and nothing else. The history stays because its lessons hold: ask for the property and not for the
> spelling, and count shipped artifacts rather than grammar text.

#### PGEN already had the right mechanism — it just asked the wrong question

The engine's comment convention (`#`-to-EOL, `//`-to-EOL, `/* */`) is an EBNF meta-grammar
convenience, and codegen already knows a grammar may claim those bytes for itself. When a grammar
assigns an introducer a **non-comment meaning** — SystemVerilog's `#` delays, VHDL's `#` based-literal
delimiters — the corresponding arm is not emitted at all. That suppression is real and it works:

| generated parser | emits the `#`-comment arm? |
|---|---|
| `systemverilog`, `vhdl`, `rtl_frontend`, `regex` | no — each claims `#` |
| `json`, `return_annotation`, `ebnf` | yes — none of them claims `#` |

`semantic_annotation` was in the second row, and should not have been: `"#{"` *is* a non-comment
claim on `#`, and the grammar defines no `#` comment rule anywhere.

The claim was dropped by one predicate. An introducer-prefixed literal is treated as *comment-defining*
— i.e. not a claim — when an **unbounded content terminal** follows it, which is what makes
`("#" | "//") comment_content` in the meta-grammar read as a comment rather than as two tokens. The
test for "unbounded content terminal" was *does its regex contain an unbounded repetition?*

`set_value`'s follower is `/\s*/`. That has an unbounded repetition. So `"#{" /\s*/ …` was read as
*"an introducer followed by a comment tail"*, the claim was dropped, the arm was emitted, and `#{`
became trivia on every input.

#### A separator is not a tail

`\s*` is **layout**, not content. It cannot swallow a `}`, cannot run to end of line, and cannot
carry the arbitrary text that makes an introducer-plus-tail *mean* "comment". The fix is to say so:
an unbounded repetition whose language is whitespace-only is a separator, and an introducer-prefixed
literal in front of one is a real claim.

⛔ **This is the same error as the look-around check, one layer down.** That check earned its design
by asking *does the pattern COMPILE* rather than *does it contain `(?`* — the property, not the
spelling. Here the analysis asked *is there an unbounded repetition* when the property that matters
is *can it carry non-whitespace text*. A defect class fixed at one layer is worth grepping for at the
others before it is assumed to have been local.

#### What moved, and the arm that narrowed

The suppression decision is pinned for all ten registered grammars, so the blast radius is a
measurement rather than an argument: **exactly one row moved** — `semantic_annotation`'s `#` claim,
`false → true` — and nine were unchanged. One generated parser changed; `json_parser.rs` regenerates
**byte-identically** through the same changed generator, which matters because the annotation parsers
are what codegen links to generate every other parser.

```text
semantic_annotation cert:  115/0/82/33  spf=2   ->   115/0/84/31  spf=0
UNKNOWN delta, by name:    set_value and set_element left; nothing newly UNKNOWN
```

The accept set moves in **both** directions, and the honest report says so:

```text
@type: #{"a", "b"}    REJECT -> PASS      (widen — from the empty set; the rule matched nothing before)
@type: 1 # trailing   PASS   -> REJECT    (narrow — '#' is no longer a comment in this language)
@type: 1 // trailing  PASS   -> PASS      (unchanged — a different arm, untouched)
```

The narrow is the correct reading of the grammar, which defines `line_comment := "//"` and no `#`
comment at all. Its live reach was measured rather than assumed: across all seventeen tracked
grammars, **zero** annotation lines contain a `#`, so nothing in the repository was relying on the
behaviour that changed.

#### The dynamic backstop had the same shape, one layer out

The fix above is static: codegen decides, per introducer, whether to emit a comment arm at all. There
is also a *dynamic* backstop inside the emitted skipper — a terminal that IS a comment introducer
must not have those bytes eaten as trivia while it is the token being matched — and it asked the
question by exact equality over six spellings:

```rust
let allow_comment_skip = expected != "#" && expected != "//" && expected != "/*"
    && expected != "/**" && expected != "///" && expected != "/";
```

A terminal that merely *starts with* an introducer — `#{`, `##` — is equal to none of them, so
skipping stayed enabled in front of it. That is the same spelling-versus-property error twice more:
the look-around check earned its design by asking *does the pattern COMPILE*; the separator check by
asking *can it carry non-whitespace text*; this one asks *is this terminal AN introducer* when the
property is *does it BEGIN with one*. The repair is a prefix test, and it is a strict superset of the
six spellings it replaces, so the accept set can only narrow and can never silently widen.

Sizing it is where the interesting part is. The class had been counted over **grammar text** at 11
sites; counted over the **shipped artifacts** — the literals that can actually reach the guard, in
parsers that actually emit it — it is **6**, and only **one** of those is behavioural:
SystemVerilog's `##`. The five that drop belong to two grammars that ship no parser at all, and two
of the remaining six sit in parsers that emit no comment arms, so the guard does not exist there in
either direction. A text census cannot make that distinction; an artifact census cannot miss it.

The behavioural site was then measured rather than argued — and the measurement refuted a concrete
prediction. Because SystemVerilog claims `#` but still emits `//` and `/*` arms, the prefix test
should have stopped a comment sitting directly in front of a `##` from being skipped, so
`a // c ⏎ ##1 b` should have started failing. It does not: accept and `furthest_position` are
identical in both arms.

Three reproducers cannot license *"the accept set does not move"*, though, and the corpus-wide answer
came from a technique worth stealing. The guard is implemented twice — in codegen and in the
parse-harness interpreter — and a gate holds the two byte-identical over a deterministic corpus. So
the change was applied to **one side only**, and the differential re-run: with the symmetry broken on
purpose, *every divergence the gate reports is an input on which the change matters*. It reported
none. And because a clean sweep proves nothing until the sweep is shown able to fail, the same line
was then replaced with `allow_comment_skip = false` — at which point the gate named three grammars
and ten divergences. That is what turns "no divergences" from an absence of evidence into a
measurement.

### The skipper ate a comment that was never there

`GRAMMAR-WELLFORMED.H.11.5` and `H.16.2b` above both ask *which* introducers the skipper may treat as
layout. `ENGINE-UNIVERSAL-SERVICES.107` asks a different question about the same arm — *when has it
finished?* — and the answer had been "never, if the input runs out first":

```rust
self.position += 2;                                  // past the `/*`
while self.position + 1 < bytes.len()
    && !(bytes[self.position] == b'*' && bytes[self.position + 1] == b'/')
{ self.position += 1; }
if self.position + 1 < bytes.len() { self.position += 2; }   // past the `*/` — if there was one
continue;                                            // ⛔ and if there was not?
```

When the scan reaches the end without a closer the `if` simply does not fire, and the bytes stay
consumed. An unterminated block comment was therefore *layout*: a file whose entire text is `/*`
parsed, and so did any file that ended inside a comment. IEEE 1800-2017 §5.4 is one sentence —
*"A block comment shall start with /\* and end with \*/"* — and every grammar in the tree that spells
its own comment token agrees, requiring the closer in the regex. The parser's own rule was right; it
never got to see the bytes.

⭐ **The tell was a verdict that was RIGHT for the wrong reason.** `/*` parsed and `/* x` did not,
which reads like a rule that mostly works. It is the opposite: `/* x` failed because the skipper left
the `x` behind and the parse died at end of input, one byte past the real defect. A refusal whose
`furthest_position` sits *after* the construct is a hint that something upstream already consumed it.

The repair is to REWIND — capture the opener, and on reaching the end without a closer put the
position back and stop skipping, so the grammar's own comment terminal refuses the text where it
stands. It makes the skipper consume strictly **less**, so the accept set can only narrow: a file
whose verdict is unchanged never reached the rewind, and therefore took the identical path.

Sizing it is again where the interest is. The arm is emitted for every grammar that does *not* claim
`/*` as a token of its own, so the defect was **engine-wide**, and the population is the artifacts,
not the grammars: re-emitting all eleven moved **seven** — `json`, `return_annotation`,
`rtl_const_expr`, `rtl_frontend`, `systemverilog`, `systemverilog_preprocessor`, `vhdl` — and left
four byte-identical, each for a reason that is a property rather than a coincidence: `regex` is
`@whitespace_sensitive` and emits no layout skipper at all, and `ebnf`, `scratch` and
`semantic_annotation` declare `"/*"` as their own literal token, which suppresses the engine's arm
(`H.11.5`) and hands the job to a grammar rule that already requires the closer.

### A third way: the terminal IS the layout, and the skipper eats it first

The two mechanisms above share a shape — a terminal that can never match — and there is a third,
found in the same adjudication and closed by `GRAMMAR-WELLFORMED.H.16.4a`. It is the sharpest of the
three, because the rule is perfectly well-formed and the engine is doing exactly what it was told.

`grammars/ebnf.ebnf` declares whitespace as a first-class element of a grammar file:

```ebnf
grammar_file := (include_directive | semantic_annotation | grammar_rule | comment | whitespace)*
whitespace   := /(\s+)/
    -> {type: "whitespace", content: $1}
```

`comment` sits in that same alternation and **is** witnessed. `whitespace` never was. Feeding the
meta-parser an input of four spaces shows why in one line — the alternation ran **zero** iterations:

```text
INTERPRET-PARSE: grammar='ebnf' entry='grammar_file' input_bytes=4 accepted=true furthest_position=0
typed AST: {"elements": [], "type": "grammar_file"}          span 0..0
```

Nothing was routed anywhere and nothing was rejected. The bytes were simply **gone** before the
alternation was offered them, consumed by the emitted layout skipper:

```rust
fn consume_layout_for_regex(&mut self, can_match_empty: bool, pattern: &str) {
    // …
    loop {
        let before = self.position;
        self.consume_optional_whitespace();                     // <- UNCONDITIONAL
        // …
        if bytes[self.position] == b'#' {
            if self.regex_token_matches_at_cursor(pattern) { break; }   // <- GUARDED
```

Every **comment** arm asks *"would the token I am about to match consume these bytes itself?"*. The
**whitespace** skip never asks. That asymmetry is the entire difference between `comment`, which
survives, and `whitespace`, which cannot.

#### The declarative tier exists, and it is refuted by measurement

PGEN already has a grammar-level layout directive, and a sibling grammar ships the exact shape
(`grammars/systemverilog_preprocessor.ebnf` declares `@whitespace_sensitive: { regex_tokens: true }`
and its `space_or_tab := /[ \t]+/` **is** witnessed). So this looked like a one-line lookup. It is
not, and the population of settings is closed — three boolean facets, all four meaningful
combinations, each measured against two arms:

| `@whitespace_sensitive:` | `whitespace` commits? | `grammars/json.ebnf` still parses? |
|---|---|---|
| *(none — the shipped baseline)* | no | **yes** |
| `{ regex_tokens: true }` | **yes** | no |
| `{ terminals: true }` | no | no |
| `{ trailing: true }` | no — and the whitespace-only input stops parsing | no |
| `true` (all three) | **yes** | no |

**No setting satisfies both arms.** The reason is a property, not an accident: the directive is
**grammar-wide**, and disabling the layout skip before *every* regex terminal breaks
`rule_name := /([a-zA-Z_][a-zA-Z0-9_]*)/` and its neighbours, which rely on preceding layout being
skipped. A preprocessor grammar can afford that because it structurally owns all of its whitespace.
A meta-grammar cannot.

#### The property a layout-owning rule needs is per-TERMINAL

The guard is one predicate, applied to each regex terminal at generation time:

> **every match of this pattern is whitespace, and the pattern cannot match empty.**

A terminal with that property does not get a pre-match layout skip — codegen emits
`match_regex(pattern, false)` and the terminal is handed its own bytes. Nothing is added to the parse
path: the decision is a codegen-time constant, so a grammar with no such terminal regenerates
**byte-identically** and pays nothing.

The empty-match half is what keeps the change small. `/\s*/` is whitespace-only too, but an
empty-matching regex takes `consume_layout_for_regex`'s early return and never reaches the
unconditional skip — suppressing *its* skip would change layout handling almost everywhere while
fixing nothing. Over the fourteen grammars the frontend can load there are **121** whitespace-only
regex terminals and only **7** are layout-owning; the other 114 are separators.

You can re-derive that population yourself, and it is HIR-derived rather than text-matched:

```bash
./rust/target/debug/ast_pipeline grammars/ebnf.ebnf --report-layout-owning-terminals
#   [layout-owning] rule='whitespace' pattern='(\s+)' can_match_empty=false compiles=true
# LAYOUT-OWNING-TERMINALS: grammar='ebnf' rules=144 regex_atoms=32 whitespace_only=1
#                          layout_owning=1 separators=0 uncompilable=0
```

⛔ **Do not answer this question by grepping the grammar text.** The first census of this class was a
text sweep and it was wrong in both directions: it invented a row that does not exist, and it missed
`systemverilog_preprocessor`'s `newline := /\r?\n/` — whitespace-only, non-empty-matching, and
invisible to any search for `\s`. The report above calls the *same* predicate codegen uses, so the
census and the emitted parser cannot disagree about what is in the class.

#### What moved

```text
ebnf cert:  144/0/112/32  ->  144/0/113/31     at seeds 0/7/42, spf unchanged (4/5/3)
UNKNOWN delta, by name:  exactly `whitespace` left; nothing newly UNKNOWN
four spaces:  elements: [] span 0..0  ->  [{"content":"    ","type":"whitespace"}] span 0..4
```

Three of eleven generated artifacts moved — `ebnf`, `semantic_annotation` and
`systemverilog_preprocessor` — and the other eight, `systemverilog_parser.rs` included, regenerate
byte-identically. The `grammars/json.ebnf` control that refuted all four directive settings still
parses. And the improvement is visible on a surface that has nothing to do with certificates: in the
frontend⟷meta-parser differential the meta-parser's consumed share goes from 99.98–99.99 % to
**100.00 %** on every grammar, because the trailing newline is now matched structurally instead of
swallowed as trailing layout — with every divergence count unchanged.

#### The transferable part: one decision, six spellings

The first version of this fix changed the layout decision at **one** codegen site. The certificate
moved anyway — to the correct post-fix number, at all three seeds, with the delta attributable by
rule name — and the parse a real consumer runs was **completely untouched**.

The reason is worth internalising before trusting any before→after on an emission change.
`certificate_coverage` verifies a witness through the generated parser, but its hook must call
`parser.enable_coverage()` to read the committed-rule set, and every generated parser computes
`bare_parse = !self.coverage_enabled && !self.logger_enabled && …`. Enabling coverage therefore
routes the parse onto the **protocol** graph, while an ordinary parse is `bare_parse` and runs the
**fused `cascade_*`** graph — emitted from a different codegen site. One site fixed happened to be
exactly the site the certificate observes.

What caught it was the differential-equivalence gate, whose generated-parser side is a bare parse:

```text
ebnf   DIVERGE samples=81 agree=60 diverge=8
       interp …"elements":[{"content":"   ","type":"whitespace"}]…
       oracle …"elements":[]…
```

The decision was spelled six times across four modules — the protocol emitter, the fused
`cascade_match_*` **and** `cascade_build_*` pair, the two direct-value builders, and the derived
`scan_*` emitter. Fixing three of six made the cascade pair disagree with each other, and codegen
produced a parser that panicked on its own derivation tape rather than mis-parsing quietly. The
repair is not "remember all six": it is **one predicate with six callers**, plus a test that pins the
caller count at six and fails if any site re-spells the decision by hand.

### A fourth way: the terminal matches too much, and eats the delimiter that must follow it

The three mechanisms above share a symptom — a terminal that can **never** match. The fourth,
found by `GRAMMAR-WELLFORMED.H.16.6c`, has the opposite symptom and is harder to attribute for
exactly that reason: the terminal matches **too much**, and what it swallows is the byte its own
*enclosing* rule was waiting for.

`grammars/semantic_annotation.ebnf` **spelled** four value terminals as *any run of
non-whitespace* — the form below is the defect, and the repair is at the end of this section:

```ebnf
absolute_path := /\/[^\s]*/
relative_path := /\.\.?\/[^\s]*/
home_path     := /~\/[^\s]*/
url_reference := /(https?|ftp|file):\/\/[^\s]+/
```

`]`, `}`, `)` and `,` are not whitespace. So a path or URL written immediately before a collection's
closing delimiter consumes it, and the collection can never close. The whole diagnosis is four
`--interpret-parse` runs at `--interpret-entry-rule annotation_value`:

| input | verdict |
|---|---|
| `../x3N` | **accept** — the literal is fine on its own |
| `[ x3N]` | **accept** — the array is fine on its own |
| `[ ../x3N]` | **reject** |
| `[ ../x3N ]` — one added space | **accept** |

and one that names the mechanism outright: `ftp://98eS]` — bracket included — parses as a *whole*
`annotation_value`. The terminal really did take the `]`.

#### Why reading the input cannot attribute this, and what can

These rows arrived as residual **self-rejected stimuli** — inputs the grammar's own generator emitted
that the same grammar refuses — sitting beside an unrelated, genuine `=>` ambiguity. Eight rows, and
the obvious move is to read them and sort them into *arrow* and *not-arrow*. That reading was made,
and it was wrong: it split them 4/4 where the true split is **5 delimiter-swallowing · 3 arrow**, and
it mis-assigned rows in both directions. A row like `@public : J7Pc_ => { … ";" => ../3|z}` reads as
an arrow problem and is a path problem; the arrow next to it is innocent bystander text.

A text search is not much better. Asking *"does the minimal failing fragment contain `=>`"* is a
question about the **text**; it answered 6/2 and was also wrong. Only a question about the
**mechanism** attributes correctly — a scratch copy of the grammar with the four character classes
narrowed, re-scored input by input against the unmodified control:

```text
ACCEPT-SET-LEDGER: arm=arm1_close.ebnf widen=5 narrow=7
```

Five rows newly accepted, by name, and nothing else moved. That *is* the attribution.

#### A net count hides the direction, and a derived corpus moves under you

Two traps sit on top of this measurement, and both are general.

The containment arm rejects **10** of the fixed corpus where the control rejects **8**, which reads
as *"the fix is worse"*. It is not: the per-input ledger says `widen=5 narrow=7`, and every one of
those seven narrowed rows is an input whose path literal *contains* a delimiter — a row the narrowed
generator can no longer emit. Scoring a narrowing fix against a corpus its own predecessor generated
charges it for inputs that would cease to exist. Against stimuli each grammar generates *itself*, the
same arms read **15 → 1** and **15 → 0** over 3 200 samples.

And the corpus is derived from the artifact under test. Re-running the recorded recipe
(`--generate-stimuli --count 200 --seed {0,7,42,123,999}`, deduped) at a later commit reproduced the
row count exactly — 1 000 unique — and was still a *different* 1 000, because an intervening grammar
change had moved the generator's choice structure. ⇒ **when a corpus is generated from the grammar,
the corpus vintage is part of the measurement's identity**; a regenerated corpus is a new experiment,
not a re-run of the old one.

#### The linter is blind to this, and says so with a zero

`--lint-grammar` reports `left_recursion_unhandled=0`, `non_terminating=0`,
`ordered_choice_shadowing=0` — byte-identically on the grammar whose terminal provably eats its
enclosing collection's closer and on both arms that fix it. That is the same fail-open the `=>`
ambiguity exposed: the two readings never compete at a single choice point, so no choice-point
analysis can see them. The static class that would catch both is tracked as
`GRAMMAR-WELLFORMED.H.21`, and it must be measured against **both** witnesses — a shared token at
different depths, and a character class that quietly contains a structural delimiter — or it will
close one and fail open on the other.

#### The repair, and why the obvious guard cannot work

The instinct is to leave the greedy class alone and add a guard after it — *"match non-whitespace,
but not if an arrow follows"*. **That cannot work, and measuring it is quicker than arguing it.** A
guard placed after a greedy regex atom cannot make the atom give bytes back; it can only reject the
whole alternative. On a scratch arm the guard left `http://PYJ=>http://aFC` accepted — the regex had
already eaten the arrow, so the guard saw nothing after it to object to — while
`{ http://PYJ => http://aFC }` now failed outright, because there the guard *did* fire and a URL
could no longer be a map key at all. Strictly worse than the defect.

The constraint has to live **inside** the class. Four formulations were scored against four corpora
rather than chosen by argument, and they differ only in what they *cost* — every one of them fixes
exactly the same five inputs:

| formulation | self-contradictions (3 200 samples) | legitimate values broken (of 33) |
|---|---|---|
| the defect | 15 | 0 |
| exclude `, ] } )` | 1 | 7 |
| also exclude `= >` | **0** | 13 — including ordinary query strings |
| exclude `, ] } ) >`, no trailing `=` | **0** | 9 |
| **…plus a backslash escape** | **0** | **4** ⭐ shipped |

The shipped rule excludes the value language's own delimiters and `>` (RFC 3986 §2 excludes `<` and
`>` from a URI outright), forbids a *trailing* `=` — which is what stops `http://x=>y` swallowing the
map arrow while leaving `=` legal *inside* a value, so `?a=1&b=2` still parses — and lets a delimiter
be written in place with a backslash:

```ebnf
url_reference := /(https?|ftp|file):\/\/([^\s,\]\}\)>\\]|\\.)*([^\s,\]\}\)>=\\]|\\.)/
```

⭐ **That escape is not a new convention, and noticing so is what settled the design.** The same file
already spells `double_quoted_string := /"([^"\\]|\\.)*"/` — *not the delimiter, or a backslash
followed by anything* — five lines above. The four path/URL terminals were the odd ones out; the fix
makes them consistent with the six string terminals beside them. A design question that looks like a
trade-off is often a consistency question that has already been answered elsewhere in the same
artifact.


### Reaching deep recursive branches: the constructive-reach witness pass

`rtl_const_expr` was the first grammar to expose a structural gap in the witness side, and the way it was
closed is worth stating because it is a *general* capability now, not a one-off. Its operator-precedence
chain is ~14 rules deep (`conditional_expr → … → primary_expr`), and one of `primary_expr`'s alternatives is
the *parenthesised primary* `( conditional_expr )`, which **re-enters the whole chain**. So a single `( … )`
needs roughly twice the chain's depth. Ordinary clean generation spends its entire depth budget just
*reaching* `primary_expr`, leaving none for the nested expression — so the parenthesised branch is reached
only on the deepest descents, where it cannot complete, and `lparen`/`rparen` are never witnessed
(`total=48 witness=45 UNKNOWN=3`). The linter confirms the branch is genuinely reachable (`( 1 )` is valid),
so by the attribution rule this is a *generator-reach deficiency*, not a dead branch — the fix belongs in the
generator. Simply raising `--max-depth` is **not** a fix: with more depth the repetition (`*`) and ternary
(`?:`) fan-out explodes super-linearly (eight samples time out), so a bigger budget makes generation
intractable long before it makes the branch reachable.

The certificate-coverage report instead runs a **second, auxiliary witness pass** when (and only when) the
ordinary diverse pass leaves `UNKNOWN` rules. This *constructive-reach* pass tries each still-unwitnessed
branch that re-enters an active construct at its **shallowest** reach and builds its **minimal** derivation
with a fresh budget (minimum repetitions, shortest alternatives) — yielding a small, valid `( 1 )` that
re-parses and witnesses `lparen`/`rparen`. With it, `rtl_const_expr` reaches
`total=48 witness=48 UNKNOWN=0 fully_certified=true`, deterministically across seeds, with zero
sample-parse failures.

That canonical baseline — the **default** entry rule, `--max-depth 32`, `--count 40`, the default
diverse generation step-budget, seeds 0/7/42 — is now regression-locked by a standing oracle:
`make -C rust SHELL=/bin/bash rtl_const_expr_cert_gate` re-runs the exact configuration for every
declared seed and asserts each headline field (total/proof/witness/`UNKNOWN`/`fully_certified`,
`sample_parse_failures=0`, `proof_reverify_failures=0`, plus cross-seed determinism) against the
tracked contract `rust/test_data/grammar_quality/rtl_const_expr_cert_contract.json`. So
`rtl_const_expr`'s membership in the fully-certified roster is machine-checked rather than
doc-asserted — the gate exists precisely because a diagnostic sub-entry probe configuration
(`--entry-rule conditional_expr`) was once mislabeled as the canonical lane, and only a pinned
oracle makes that class of wording confusion fail mechanically.

Two properties keep this honest and safe:

- **The diverse certification pass is untouched.** The reach pass is *separate* and *additive*: it only ever
  *unions* witnesses from samples that re-parse, so the reported `sample_parse_failures` (the certification
  number) comes entirely from the diverse pass and is byte-identical for every grammar — wiring the reach
  pass cannot make any grammar's certification *worse*, only its coverage better. The reach pass probes the
  hardest-to-reach branches, so some of its own samples are *expected* not to re-parse; those are reported
  separately as an auxiliary count, never folded into the certification failures.
- **It is opt-in to certificate-coverage.** Ordinary stimuli generation (`--generate-stimuli`, the stimuli
  modules, the cross-family and oracle gates) is unaffected and byte-identical — the reach behaviour is a
  property of the witness pass alone.

### Reaching optional-gated rules: the plannable-rule reach pass

The recursive-depth case above is not the common shape of the residual `UNKNOWN`. Most never-witnessed
rules are *non*-recursive and perfectly shallow — they are simply gated by **un-taken optionals and
un-selected alternation branches** (the SystemVerilog-preprocessor `macro_default_text` is the canonical
example: two gating `?` optionals plus an 8-way choice). A bounded diverse pass can miss such a rule at
some seeds, and the recursive-reach pass above is structurally inapplicable (nothing depth-exhausts,
nothing recurses).

The certificate-coverage report therefore runs a **third pass** when `UNKNOWN` rules remain: for each
still-unwitnessed rule it computes the rule-reference path from the entry, installs a reach plan that
forces every ordered-choice decision **and every quantifier that path crosses to expand at least once**
(minimal generation alone would expand `?`/`*` to zero — the exact opposite of what an optional-gated
target needs), and generates a minimal candidate witness. The parser remains the judge: a probe only
counts when the sample **re-parses and the accepted parse actually entered the target rule**. A probe can
parse yet have its bytes routed through *other* rules — the report calls this `parsed-but-routed-elsewhere`
and retries a bounded number of times (terminal expansions vary per attempt while the structural skeleton
stays deterministic). Rules with **no path** in the rule-reference graph are flagged loudly as dead-rule
candidates for linter adjudication, and any rules beyond the pass's global attempt cap are reported as
left unattempted — never silently dropped.

#### The same capability, for *branch* targets — and the asymmetry that hid for a year

A reach plan can target two different things: a **rule** (witness this `UNKNOWN` rule) or a **branch**
(cover this ordered-choice alternative). Quantifier forcing was built for the rule-target installer and
given only to it. The branch-target installer built its plan from the ordered-choice directives alone,
so its `forced_quantifier_min` map was always empty — and the field's own doc-comment said so, in the
source, the whole time: *"EMPTY for every pre-H.7.2 caller."*

That asymmetry is invisible until a target sits **inside** an optional group:

```ebnf
nonrange_variable_lvalue :=
    ( implicit_class_handle dot | package_scope | class_scope )?   ← the target is one of these three
    hierarchical_variable_identifier nonrange_select
```

Minimal (`construct_mode`) generation renders the `?` **zero** times, so the inner choice is never
entered and every one of its alternatives reports `never_selected` — a witness *is* produced, it just
cannot possibly credit the target. In the SystemVerilog closed loop this was **43 of a 127-target
residual**, across two LRM profiles, and it looked like a generation-difficulty problem for several
slices because the count alone does not say *which way* a target failed.

The fix restores the symmetry rather than adding a mechanism: both installers now share one body, and
the crossed quantifier sites are derived from the **same walk** that builds the ordered-choice
directives, so the two can never describe different paths. The forcing is **opt-in per caller** — the
witness pass takes it; the primary/diverse target-drive pass does not, because its output must stay
byte-identical for the campaign's monotonicity guarantee. Measured effect: the residual fell
**127 → 83** with the target *universe* unchanged at 5,461 (coverage won, not denominator shrunk), and
the only non-timing line that moved in the entire gate summary was the residual itself.

**The transferable lesson:** when one capability is added to one of two sibling code paths, the gap is
not a bug you can see — it is an *absence*, and absences do not appear in traces. What surfaced this one
was classifying a residual by **failure shape** (`never_selected` vs `selected_but_failed` vs timeout)
instead of tracking its total. The shape named the mechanism; the mechanism named the missing line.

The first run of this pass moved the per-grammar `UNKNOWN` backlog substantially in one step — regex
98→19, VHDL 69→31, rtl_frontend 133→75, SystemVerilog 1134→738 — with every grammar's
`sample_parse_failures` untouched. It also demonstrated the duality working as designed in a second way:
on a handful of preprocessor seeds the probe *kept* parsing-but-routing-elsewhere, and chasing that
verdict exposed a genuine **parser bug** (a macro default argument on the *last* formal mis-parses into
the macro body — the grammar's default-text atoms can swallow the formals' closing parenthesis, where the
LRM requires a *balanced-parentheses* rule). The pass could not witness a shape the parser mis-parses —
exactly the attribution rule doing its job, with the defect routed to the grammar, not papered over in
the generator.

A later refinement made this pass **budget its generation depth per target** rather than by a fixed
multiple of the diverse default. Forcing a path to a correctly-reached target is only half the job: the
target's *own* minimal sub-derivation still has to complete, and for a grammar that nests a deep construct
inside a deep one — e.g. a synthesizable-RTL `generate if (…)` whose condition must descend a ~15-level
expression-precedence chain to a terminal — the combined depth (the path down to the nested target *plus*
its mandatory subtree) can exceed a one-size budget. When it does, the forced branch aborts with
"depth exceeded" and generation falls back to a shallow sibling, so the target re-parses-but-routes
elsewhere and never witnesses. The pass therefore sizes each target's budget as a reach-prefix allowance
**plus that target's own minimal-derivation depth**, computed by a small structural fixpoint (the depth
analogue of the shortest-terminal-length table — `Or` takes its shallowest alternative, `Sequence` its
deepest element, a `?`/`*` quantifier contributes nothing at its minimum). Deep targets get exactly the
room their minimal witness needs; shallow or genuinely-unwitnessable targets keep a tight budget and fail
*fast* (a construct that exhausts the per-attempt timeout is not retried — the same budget only reproduces
the timeout — and the redundant search fallback after a timeout is skipped). The effect is additive: a
deeper budget only ever witnesses *more*, never fewer, and grammars already certified clean never run this
pass at all. On the `rtl_frontend` subset this closed the dominant residual cluster (certificate-coverage
`UNKNOWN` 66 → 16, deterministic across seeds), and on SystemVerilog it both witnessed more rules and made
the pass markedly faster (the timeout guards turned slow run-to-timeout failures into fast ones).

A later, sharper refinement made the reach-path search itself **honest about lookaheads**. The path is
found by a breadth-first search over the grammar's rule-reference graph, and the original search descended
into *lookahead* sub-expressions (`&X` / `!X`) when collecting reference sites. But a lookahead is a parser
assertion that consumes no input — the generator materialises **nothing** for it (generation of a lookahead
node yields the empty string) — so a rule referenced *only* inside a lookahead is never positively emitted on
a path that crosses it, and the parser can never *enter* it there (and the witness primitive records rule
*entry*, not assertion). Treating such a reference as a reach edge **poisons** the search. On the
synthesizable-RTL subset every reserved keyword also appears in the identifier rule's negative-lookahead
exclusion list (`non_keyword_identifier := !kw_always … !kw_wire simple_identifier`), so a module-body
keyword like `always_latch` or `localparam` looked "reachable" through a *typedef name's* identifier — a
shorter, bogus path than its real one. The reach plan then forced the file's first choice to *typedef*, and
the construct could never witness the keyword: it fell back to the shortest declaration and routed elsewhere.
(A keyword such as `module`, whose *positive* reference sits on a shorter path than its lookahead reference,
escaped the trap — which is exactly why the symptom hit only the deeper-nested keywords.) The fix is to
follow only **positively-emitted** rule references — the reach search no longer descends into lookaheads — so
each keyword's real positive path (e.g. via the procedural block) is the one found. A rule referenced *only*
inside a lookahead then correctly has **no** reach path at all and is flagged as a dead-rule candidate for
linter adjudication — the same `!`/`&`-only class the attribution rule already names, now surfaced honestly
by the search instead of chased through a path that could never witness it. The change is additive and
parser-agnostic (keyed purely on the lookahead node shape): it only ever sharpens *which* path is taken,
never loosens the witness check. On `rtl_frontend` it moved the residual `UNKNOWN` 16 → 9 (deterministic
across seeds), with SystemVerilog byte-identical (the same rules, now correctly reported as no-reach-path).

That "dead-rule candidate — adjudicate via the linter" flag is no longer a *manual* TODO: the linter now
**adjudicates it automatically** at the proof layer. A rule that is structurally reachable but **not
positively reachable** — reachable only through `!`/`&` lookahead edges, the exact `!`/`&`-only class the
reach search now surfaces — is classified `covered_by_proof` via a sound `LookaheadOnlyRule` certificate
(re-derived independently as `reachable ∖ positively_reachable`, where `positively_reachable` repeats the
structural reachability walk but does *not* descend into lookahead nodes). So such a rule leaves the
`UNKNOWN` bucket with a *checkable proof that it is correctly un-witnessable*, exactly as the certifying
model intends — never silently, and never by removing a rule that does real parse work. On `rtl_frontend`
this closed `port_direction_token` (the sole lookahead-only rule, `UNKNOWN` → `proof`); on SystemVerilog it
was *additive* (one genuinely lookahead-only rule moved `UNKNOWN` → `proof`, every witness preserved).

A further refinement budgets for a target's **mandatory off-path siblings**, not just its own subtree. The
per-target budget above sizes depth as the reach-prefix allowance *plus the target's own minimal subtree* —
which under-budgets a **shallow** target whose forced construct must *also* complete a **deep mandatory
sibling that is not in the target's own subtree**. The synthesizable-RTL edge-control keyword is the
canonical case: to witness `negedge` the construct must build `always_ff @(negedge <expr>)`, and the
grammar's `event_control_item := event_edge? rtl_expr` makes the `rtl_expr` (a full ~15-level
expression) a *mandatory sibling* of the shallow `event_edge` that carries the keyword. The keyword's own
subtree is tiny, so the prior budget aborted the construct on depth and fell back to a shallower procedural
block. The fix is a **two-tier per-target budget**: tier 1 is the existing baseline (so every target that
already witnessed is **byte-identical**); tier 2 — a deeper budget that also covers the *deepest mandatory
off-path sibling along the reach path* — is tried **only when tier 1 did not witness**. This is the
careful part, because an unconditional deeper budget *regresses* coverage: ubiquitous rules like a numeric
literal or a binary operator are reach targets that get witnessed by a *shallow fallback sample* (any
expression contains one), and a deeper budget makes the forced construct attempt the full deep expression
(through, e.g., the conditional-expression ternary on its path) and time out instead of falling back. The
two-tier gating keeps those fallback-witnessed rules on tier 1 and pays the deep budget only for a genuinely
**rare** construct the fallback can never reach — so the change is *strictly additive* (no already-witnessed
rule can regress) and parser-agnostic. On `rtl_frontend` it moved the residual `UNKNOWN` 9 → 7 (the
edge-control keywords, deterministic across seeds), with SystemVerilog additive (it witnessed eight more
rules, none lost).

A last shape in this family is a forced branch that is itself **self-recursive**. The synthesizable-RTL
unary-operator rule is the canonical case —
`unary_expr := … | bang unary_expr | tilde unary_expr | primary_expr` — where the `bang`/`tilde`
alternatives carry the operator *and* a recursive operand. To witness `bang` the reach plan forces
`unary_expr`'s ordered choice to the `bang unary_expr` alternative; but the directive is keyed on the rule
and its OR-node position (`(unary_expr, root)`), and the operand re-enters `unary_expr` at exactly that
site, so the directive **re-fires** — it forces `bang` again, and again, building `!!!!…` until the depth/
visit budget exhausts and the construct fails. The deeper budget above cannot help here: it only buys more
recursion before the same failure, so `bang`/`tilde` produce no witness at all. The fix is to make a
self-recursive forced branch fire **once**. A reach path is a simple walk (each rule appears on it once), so
any *re-entry* of a rule already live on the generation stack is recursion *below* the directive's single
intended firing — the operator was already selected on the shallow entry, and the operand now only needs to
*terminate*. So when the forced branch references the very rule its directive is keyed on (a structural
self-reference) **and** that rule is already on the call stack, the directive is suppressed for the
re-entry: the operand falls through to the minimal-derivation ordering and takes its shortest terminating
alternative (`primary_expr`), yielding `!a`. The directive still fires on the shallow entry, so the operator
is selected and witnessed. The check is purely structural — the forced branch's self-reference plus the live
recursion count, never a rule name — so every non-self-recursive directive is byte-identical, and grammars
already certified clean never run the pass. On `rtl_frontend` it moved the residual `UNKNOWN` 7 → 3: it
witnessed `bang`/`tilde`, and — because the operator's reach path renders a full `bit[ … ]` range expression
— also `repetition_expr` and `concatenation_expr`, with SystemVerilog byte-identical.

A last refinement in this family is about *which branch a reach path travels through* when a rule offers
several routes to the same successor. The reach path is a breadth-first search over the rule-reference
graph, and when more than one reference site in a rule reaches the same next rule, the search originally
took whichever the structural walk enumerated first. For a self-recursive rule whose *earlier* alternative
is the recursive one, that first site lives inside the recursive branch. The synthesizable-RTL conditional
expression is the canonical case — `conditional_expr := logical_or_expr ? conditional_expr : conditional_expr
| logical_or_expr` — where the ternary (branch 0) precedes the plain pass-through (branch 1), so
`logical_or_expr` was discovered through the ternary and the installed directive forced `conditional_expr`
to its ternary branch. Because that directive is keyed on the rule and its ordered-choice position, it then
fired on *every* entry to `conditional_expr`, including the low and high bounds of an unrelated
`bit[ … : … ]` packed range. So a reach probe that only needed to witness a numeric literal deep under
`logical_or_expr` instead rendered a packed range full of nested `?:` ternaries — which the parser rejects,
compounded by the based-integer token class itself including `?`, so maximal munch fused the ternary marker
into the literal. The fix is reach-path *honesty*: when several sites reach the same target, prefer the one
whose enclosing top-level alternative does **not** reference the rule itself — the non-self-recursive branch
— so the directive forces the *plain* branch (`conditional_expr → logical_or_expr`) and every entry derives
a minimal expression (`bit[ 8'b1 : 8'b1 ]` witnesses the literal). The preference is a stable reordering
keyed purely on the rule's own top-level ordered-choice structure and a structural self-reference test, so a
rule with no top-level choice mixing self-recursive and non-self-recursive alternatives is byte-identical,
and grammars already certified clean never run the pass. On `rtl_frontend` it moved the residual `UNKNOWN`
3 → 2 (it witnessed `based_integer`, the last expression over-generation target), and on SystemVerilog it
was *additive* — its own self-recursive expression rules now reach plainer branches, witnessing three more
rules (`UNKNOWN` 619 → 616) with none lost.

#### The closed-loop witness pass's per-target depth budget

The two witness passes described so far are *different code*: the certificate-coverage pass witnesses
**rules**, the closed-loop stimuli pass witnesses the **coverage targets** a replay run still owes. The
per-target depth budget above was built for the first and given only to it. The second kept multiplying
the configured `--max-depth` by a flat two — and that single missing capability was, measurably, the
entire surviving SystemVerilog class-A residual.

The failure is not "the target is too deep". Three numbers, measured over every residual branch in both
LRM profiles, say where the budget actually sits:

| number | what it is | on the residual |
|---|---|---:|
| the witness budget | the gate's `--max-depth 20`, flatly doubled | **40** |
| the committed derivation | what minimal (`construct_mode`) generation actually builds | **42 – 54** |
| the shallowest derivation | the shortest one that exists at all | **18 – 36** |

**The budget sits between them.** Minimal generation orders each ordered choice by minimum *terminal
length* (Purdom SHORT) and then commits to that one alternative with no fallback inside the committed
path — and minimum terminal *length* is not minimum *depth*. The shortest-in-tokens derivation of a
SystemVerilog `property_expr` descends the property-operator ladder and then the expression precedence
cascade, 8–14 levels past a budget a shallower derivation would have fitted inside. The forced branch
then dies on depth, a shallow sibling rescues the enclosing rule, the rule returns success, and the
target is silently left uncredited — which is why every pass-level counter reported zero failures while
the per-branch record (see [Reading the residual](stimuli-and-quality.md)) carried one `depth exceeded`
entry per residual branch.

So the closed-loop pass now sizes each target the same way — with one correction that matters. The
certificate-coverage formula is `reach prefix + the minimal derivation depth of the target RULE`, and a
rule's minimal depth is the depth of its *shallowest alternative* — precisely the alternative a residual
**branch** target is not. Applied verbatim it under-budgets a container rule with a shallow minimum and a
deep residual branch. The closed-loop pass therefore scopes the addend to the **targeted alternative**:
`2 × --max-depth` (the reach-prefix allowance) plus the minimal derivation depth of that branch's own
subtree, falling back to the rule-scoped form for a rule target or an unresolvable branch. Measured over
the SystemVerilog class-A targets, the rule-scoped formula clears 37 of 40 and the branch-scoped one
clears 40 of 40.

Both addends are non-negative, so every budget only ever **grows** relative to the flat one: a target that
witnessed before witnesses identically now, which makes the change additive by construction rather than by
argument. Nothing outside this pass reads the per-target budget, so the diverse pass stays byte-identical
and the run stays deterministic. And a global `--max-depth` raise remains the *wrong* lever, now with a
number attached: raising it from 20 to 30 made the run at least 3.9× slower and it did not finish its
first phase in 40 minutes, because the raise is global — it reshapes the diverse and target-drive passes
too.

#### The closed-loop witness pass's raised entry for store-gated targets

Rooting each witness at the target's **own rule** is what makes the closed-loop pass work: the whole
depth budget goes to the target's subtree instead of being spent descending to it. For every target
whose acceptance depends only on *structure*, that policy is strictly better than starting from the
grammar entry. For one shape it is structurally fatal.

A rule can be gated by a **positive semantic-store predicate** — it is parser-accepted only if some
fact was emitted *earlier in the same sample*. If the only rule that emits that fact lives **above**
the target, then a witness rooted at the target starts from an **empty store**, the generation-side
store-aware prune refuses the rule, and the target reports `never_hit`. This is not a budget failure
and no budget can fix it: at every depth and every seed, the sample the policy can build is a sample
the predicate must reject. Nor can the semantic prelude help, because a prelude hosts its extra
producer iterations at an on-path quantifier site *earlier in the sample* — and when the entry **is**
the gated rule, there is no earlier.

The blocker is therefore the **entry policy**, and the sound policy already exists one pass over: the
certificate-coverage plannable pass generates from the grammar entry and steers *down* via reach hops,
quantifier forcing and exactly that producer prelude. So the closed-loop pass now uses it too — for
these targets only. A target is **store-entry-blocked** when its mandatory rendering forces a positive
store gate whose fact-kind no rule in the target rule's own reachable closure can emit; such a target
is generated from the run's entry rule with a rule-reach plan installed, and every other target keeps
the own-rule entry byte-for-byte.

Three scoping decisions carry the weight, and each has a failure it prevents:

- **Gates the generator actually prunes on.** A `lacks_fact` gate is *satisfied* by the empty store a
  standalone witness starts with. Counting it — as the reach-BFS edge-deprioritization deliberately
  does, because there over-counting only re-ranks two ways of generating the same thing — would raise
  the entry for targets that witness perfectly well today. ⛔ This scoping was first written as
  *"positive gates only"*, and that was one criterion short; see [What the verdict must actually ask
  about](#what-the-verdict-must-actually-ask-about-pruning-not-polarity).
- **Mandatory descent, not "a gate exists below here".** An ordered choice offering an ungated
  alternative is an escape the generator simply takes. A whole-closure scan calls the SystemVerilog
  net-declaration rule blocked; the mandatory walk correctly does not, because its first alternative
  is a plain `wire a;`.
- **Closure-relative, not absolute.** The same gate on the same rule is *not* blocking when a producer
  for its fact-kind lives inside the target's own subtree — the witness can then emit the fact itself.

The verdict is an over-approximation of what the subtree can emit (it ignores render order), which
biases it toward *not* raising: a missed raise leaves prior behaviour untouched, a spurious one would
replace a working generation. Measured on SystemVerilog, exactly **one** target in the whole run takes
the raised entry, and the witness pass reports it on its own summary line as `store_entry_raises=`.

One witness can settle more than one target, and here it does. The gated rule is referenced from
exactly one place — the net-declaration alternative that is *also* a residual coverage target — so the
raised-entry witness necessarily selects and succeeds that branch on its way to the rule. The gap
report had already recorded the dependency (`depends_on`), and closing the cause closed both effects:
per LRM profile, `rule::wildcard_escape_nettype_identifier` (`never_hit`) and
`branch::net_declaration_sv_…::root#2` (`selected_but_failed`) resolved together.

Measured on the gate's own closed-loop replay stage, single-variable (same depth, same seed, one code
change): residual **2 → 0** on both LRM profiles, each profile's two arms agreeing exactly.
List-diffed on `sv_2017`: **2 resolved, 0 new**, with `covered_rules` 1336 → 1337 and
`covered_branches` 1450 → 1451 and the unreachable debt unchanged — exactly the pair, nothing else
moved. The run also got marginally *faster* (447 s vs 455 s), because a target that can never succeed
had been paying a full construct attempt and then a full search fallback before giving up.

#### Raising the entry for a store-gated BRANCH target

The paragraph above closes a **branch** target as a side effect: the raise fired for the gated
*rule*, and because that rule is referenced from exactly one place, the witness selected the branch
on its way past. Both of those are coincidences of today's grammar, and the second one is not even
required — remove either and the branch is uncovered again with the rule still closed.

That is not hypothetical. Bounding the generator's depth-slack retry (see
[Stimuli and Quality](stimuli-and-quality.md)) makes the *target-drive* pass strictly better, so it
resolves the gated rule early; the rule is then no longer a residual target when the witness pass
runs, the raise never fires, and the branch reopens as `selected_but_failed`. A pure improvement
elsewhere in the generator took a covered target away.

So the raise applies to **branch** targets on the same verdict, with one addition that is the real
work. A branch plan already accepted an entry rule distinct from its target rule, and the blocked
verdict was already branch-aware — it judges the *targeted alternative* first. What was missing is
the **semantic prelude**: the rule-target installer attaches one, the branch-target installer never
did, so a raised branch witness would steer down correctly and still render the gated rule against
an empty store. Attaching it needs the prelude's gate discovery to be branch-aware too, for a
structural reason worth stating:

> A mandatory descent refuses an ordered choice that has an ungated escape — correctly, because the
> generator would simply take the escape and need no prelude. But a plan that **forces one
> alternative** has removed the escape. For that plan, the targeted alternative's mandatory render
> *is* the whole render, so discovery starts at the alternative node rather than at the rule.

Both the count-gate and the name-gate prelude builders gained that start, tried **last** so every
gate the existing legs already find is found identically, and the name-gate one keeps the same
"only when the render is unavoidably store-gated" guard that stops a prelude being armed on an
alternative which parses perfectly well from an empty store. The prelude-bearing branch installer is
a separate entry point that only the raised-entry arm calls — the plain branch installer, used by
every other target, is untouched.

Measured on the same replay stage. In the bounded-retry configuration — the only one where this is
observable, because at the default the branch is still closed transitively — `sv_2017` residual
**1 → 0** and the re-opened `branch::net_declaration_sv_2017::root#2` closes. The witness the fix
produces is `import\foo ::*;package\foo ;\foo \foo ;endpackage`: the real parser accepts it
(`parse_full passed`) and rejects the byte-identical sample with only the import removed
(`furthest_position=17`, the escaped net-type identifier) — so the prelude is doing the work the
gate needs, not merely appearing. At the default configuration the change is coverage-neutral and
slightly cheaper: identical `covered_rules`/`covered_branches` and identical debt lists on both
profiles, with **14 fewer witnesses** needed on `sv_2017` and 13 fewer on `sv_2023`, because a
raised-entry witness is a whole-file sample that settles more targets at once.

#### The attempt order is the guarantee

Both paragraphs above decide the raise from the **verdict alone**. That verdict is a deliberate
over-approximation — its own design note says the bias exists so that a *missed* raise leaves
behaviour untouched, while a *spurious* one would replace a working generation. Deciding from it and
then generating **only** from the raised entry puts the whole guarantee on the bias being right.

So the pass no longer does that. Every target — blocked or not — is attempted from its **own rule
first**, exactly as an unblocked target always was; the raised entry is installed only when that
attempt leaves the target **uncovered**. Three things follow, and the third is why this is worth a
section:

- a target that witnesses from its own rule keeps witnessing from its own rule, on **any** grammar,
  whatever the verdict says — the property is structural rather than measured;
- the only behaviour that can change is for targets whose own-rule attempt did not cover them, which
  is strictly more coverage, never less;
- the verdict's over-approximation becomes a **cost** knob instead of a correctness assumption.

The gate is *"is the target covered now"*, **not** *"did generation return an error"*. A forced
branch whose gated content prunes lets a sibling rescue the rule, so the attempt returns `Ok` with
the branch still uncredited — keying on the error would strand exactly the branch class the previous
section exists to close.

⭐ **And the hypothetical turned out to be the live case.** On the same replay stage, ordering the
attempts drops `store_entry_raises` from **16 to 1** on `sv_2017` and from **11 to 1** on `sv_2023`,
with residual `0`/`0`, every coverage figure identical and all four debt lists unchanged. That is
**15 of 16** and **10 of 11** raises that had been rerouting a target which witnesses perfectly well
from its own rule; the single survivor per profile is the genuine store-entry-blocked target the
raise was built for. The earlier measurement — *"15 and 14 targets take the raise and not one target
is lost"* — was true and could not see this, because replacing a working witness with another
working witness moves no coverage number. **A mechanism whose failure mode is invisible to the
metric you gate on is not validated by that metric being green.** Tightening the verdict itself is
tracked separately; it is now a cost question, not a correctness one.

The cost was measured rather than assumed, and it is not what the design predicted. The extra
own-rule attempts were expected to be provably wasted work for a correct verdict — instead
`sample_errors` is **unchanged** (50 and 97), so every one of them succeeds. What the run pays is
`+14` and `+6` witnesses, because the raised whole-file samples had been settling neighbouring
targets for free; stage elapsed moves `256 → 258 s` and `444 → 436 s`, inside run-to-run noise in
both directions.

#### What the verdict must actually ask about: pruning, not polarity

The section above leaves the verdict wrong 15 times in 16 and merely harmless. Fixing it turned out
not to need a cleverer walk — it needed a different **question**.

Naming the 25 spurious targets (the census, [Stimuli and Quality](stimuli-and-quality.md)) showed
they are separated perfectly by the **class of gate** the targeted alternative mandatorily reaches:

| class | predicate | census verdict |
|---|---|---|
| **count** | `fact_count_at_least` | 1 of 1 **genuine** |
| **name** | `has_fact`, `fact_attribute_equals` | 15 of 15 (`sv_2017`) and 10 of 10 (`sv_2023`) **spurious** |

One rule carries both, adjacent, with identical bodies: `net_declaration_sv_2017` branch `#2` leads
with a count-gated identifier and is genuine; branch `#1` leads with a name-gated one and is not.

The mechanism is a property of the generator that can be checked rather than argued: **there is
exactly one generation-side store prune, and it is count-only.** A rule whose `fact_count_at_least`
gate cannot be satisfied is refused before it renders (`STORE-AWARE-GEN: … predicate unsatisfiable
(zero source facts)`). A **name** gate has no analogue anywhere — it is consulted only when planning
a prelude, when replaying a declared name into a gated consumer, and when repairing a colliding free
name; never to refuse a render. So a name-gated rule renders a fresh identifier against an empty
store and its target is credited.

⇒ The verdict claims *"this target cannot be generated from its own rule."* Only the prune can make
that true, so the walk's scope is now exactly the map the prune reads — the count gates. Polarity was
the right *first* criterion (a negative gate is satisfied by an empty store) and one criterion short:
a positive gate that never prunes cannot block generation either.

Measured single-variable on the replay stage, census enabled on both arms: the blocked population
falls **16 → 1** on `sv_2017` and **11 → 1** on `sv_2023`, spurious **15 → 0** and **10 → 0**, the
genuine target unchanged on each — and `store_entry_raises` stays `1`/`1`, residual stays `0`/`0`,
and all **eight** stage artifacts are **byte-identical**.

⭐ That byte-neutrality was *predicted before it was measured*, which is what makes it evidence. The
raised arm is guarded `!covered && blocked`, and `&&` short-circuits — so for a spurious target,
covered by its own rule by definition, the verdict was never consulted at run time even before the
change. Ordering the attempts had already turned a correctness assumption into a cost knob; this
turns the knob to zero.

⚠️ What the narrowing gives up, stated rather than implied: the incidental benefit a raise might have
brought a name-gated target that the own-rule attempt left uncovered for some *other* reason. No such
target exists on either SystemVerilog profile, and a missed raise now costs coverage only where the
own-rule attempt also failed — but on another grammar one could exist.

### Reaching store-gated rules: the semantic-prelude reach

One last shape of unwitnessable rule remains after the recursive-depth and optional-gating passes: a rule
gated by a **semantic-store predicate** that no minimal derivation can satisfy. The regex grammar's
multi-digit numeric backreference is the canonical case: `\NN` (two or more digits, so `NN ≥ 10`) is
parser-accepted only when **at least `NN` capture groups appear earlier in the same pattern**
(at the time a `fact_count_at_least` predicate over `regex_capture_group`; the grammar now writes
`fact_number_at_least`). The generator's store-aware mode
correctly refuses to emit the backreference when zero groups exist — that is the round-trip-validity
guarantee — but it means the plannable-rule pass alone can never witness the rule: the witness needs a
**fact-emitting prelude** the minimal path does not contain.

The plannable-rule pass therefore carries a plan-scoped, two-phase extension for count-gated targets:

1. **Capture (phase 1).** With the count-prune bypassed *for the planned target only*, one probe
   generates the gated rule and records its rendered text plus the numeric reference value `v` it
   happened to produce (say `\37`). That probe is expected not to witness — it lacks the source facts —
   and lands in the pass's auxiliary probe-failure count, never in the certification number.
2. **Prelude + replay (phase 2).** The next probe injects exactly `v` extra iterations at the on-path
   quantifier site, each steered (by a nested reach plan) to a rule that **emits** the consulted fact —
   for regex, `v` capture groups, each rendering `()` — and then replays the captured text for the gated
   rule. The result, `()()…()\37`, is a grammar-valid sample whose post-predicate holds, so the real
   parser accepts it and the accepted parse enters the gated rules: witnessed.

Fitting the count to the captured value — rather than constraining the generated value to a pre-chosen
count — is what makes this work without any value-selection machinery: the prelude size is *derived from*
whatever the grammar rendered. The mechanism is keyed entirely on grammar structure (the predicate's
fact-kind, the `@emit_fact` producers, the rule-reference graph, the on-path quantifier sites), never on
grammar names; grammars with no count-gated rules attach no prelude and behave byte-identically. And as
everywhere in this gate, the parser stays the judge: a mis-fitted prelude can only fail loudly, never
manufacture a false witness.

### Reaching constraint bodies: store-free reach-honesty

A last shape of unwitnessable rule is a target reachable through **two carriers** — one store-gated,
one not — where the reach search picks the gated one. The canonical case is the SystemVerilog
constraint body. The `constraint_block` subtree (`constraint_block_item`, `constraint_expression`,
`constraint_primary`, `solve_before_list`, `uniqueness_constraint`, `loop_variables`, the
`solve`/`before`/`soft`/`foreach` keywords, …) is reachable BOTH through the in-class
`constraint_declaration` (`constraint c { … }`, which parses with no semantic state) AND through the
out-of-class `extern_constraint_declaration` (`constraint C::c { … }`, whose mandatory `class_scope`
is store-gated — it must name a *declared class*, which a minimal witness has not declared). The reach
search is a fewest-hops breadth-first walk with first-discovery-wins, and the out-of-class carrier is
the **shorter** path (a top-level item, versus descending `class_declaration → class_item` to reach
the in-class one). So the whole subtree was discovered through the gated carrier, the reach plan forced
that branch, the parser correctly rejected the undeclared-class form, and none of the body rules ever
witnessed — even though a perfectly good store-free witness exists through the other carrier.

The fix is a **store-free reach pass**. The general principle is the same attribution rule applied to
*path selection*: when a target is reachable without crossing a store-gate the path cannot satisfy,
prefer that route. The pass detects a "store-gated edge" structurally — descending into the edge's
target rule from a mandatory position is forced through a rule carrying a fact-query `@predicate`
(`has_fact` / `lacks_fact` / `fact_attribute_equals` / its dual / `fact_count_at_least`) whose
consulted fact-kind is not emitted anywhere earlier on the path (an ordered choice counts as gated only
when *every* alternative is gated; an optional/`*` quantifier never forces its body; a lookahead
renders nothing; the walk is cycle-guarded, transitive, and profile-aware). It then routes residual
targets through the store-free carrier when one exists.

Two properties keep it honest, and the second is the interesting one. First, the parser stays the
judge — a re-routed probe can only fail to witness, never manufacture a false witness. Second, the
pass is **strictly additive by construction**, and getting there took a discarded first design worth
recording. The natural implementation — make the reach search itself prefer store-free edges for
*every* target — did drop the SystemVerilog backlog (`UNKNOWN 84 → 67`) but also **de-witnessed one
unrelated rule**: a store-gated identifier that had only ever been witnessed *incidentally*, as a
bystander of some other target's probe whose path the re-routing changed. A coverage gate must never
trade one rule's witness for another's, so that design was rejected. The landed design instead leaves
the original reach search completely untouched (so every existing probe — and all its incidental
bystander coverage — is byte-identical) and runs the store-free routing as a **separate, final pass
over only the rules still unknown**, which can therefore only *union* new witnesses. The result is the
same headline number with no regression: SystemVerilog `UNKNOWN 84 → 67` (witness `1204 → 1221`),
deterministic across seeds, with zero newly-unknown rules and every other grammar — including the
fully-certified roster — byte-identical (the pass is structurally inert for any grammar with no
fact-query predicate). The constraint-body cluster now witnesses through the in-class carrier; the
genuinely store-gated remainder (`extern_constraint_declaration` itself, the declared-class-name
identifiers) correctly stays unknown, awaiting the semantic-store-aware generation that can synthesise
the declarations they require.

That synthesis is the next slice: **declare-then-use name coordination**. Many SystemVerilog rules are
*use-sites of a declared name* — `checked_type_identifier` (a type reference) is accepted only when a
`has_fact(type_name, …)` post-predicate holds, `known_unscoped_covergroup_type_identifier` only when a
fact of kind `type_name` with `declaration_family = covergroup` was emitted earlier. A minimal witness
generated in isolation writes a *fresh* identifier — `\foo` used as a type with no `typedef`/`class`/
`covergroup` declaring it — so the predicate is false and the sample does not re-parse. The earlier
"semantic prelude" already solved the analogous *counting* problem for regex backreferences (it
synthesises N capture groups upstream so `\N` is in range); this slice generalises it from counting to
*naming*. When the reach path crosses a name-gated rule, the witness pass now (1) hosts one extra
iteration of an upstream declaration whose `@emit_fact` registers a name — e.g. a real
`covergroup g; … endgroup` — choosing a producer whose `declaration_family` matches what the use-site
demands; (2) records the *actual rendered identifier* that declaration emitted into the generation-time
store; and (3) forces the use-site to render **that same name**, so the generated sample reads
declare-then-use (`covergroup g; … endgroup … g …`) and re-parses cleanly. The parser re-check stays the
only judge — a mis-coordinated name simply fails to witness, it can never manufacture a false one. A rule
that is *itself* a declaration (it emits the very fact it checks — the forward-declaration idiom) is left
out of this cohort, since forcing it to re-render an already-declared name would make it redeclare and
reject. The effect: the directly-reachable store-gated cohort — the `checked_*` and `known_unscoped_*`
type/covergroup/nettype/let/parameter identifier family — now witnesses, dropping SystemVerilog
`UNKNOWN 56 → 46` (witness `1232 → 1242`), deterministic across seeds, with zero newly-unknown rules and
every fully-certified grammar byte-identical (the path is capability-gated on the predicates' presence, so
it is structurally inert for any grammar without name-matching store gates).

A follow-up increment closed the **block-scoped carriers**. The gate that matters often lives one level
*inside* a use-site rule: `known_unscoped_block_type_identifier := checked_type_identifier packed_dimension*`
is not itself name-gated — its inner `checked_type_identifier` carries the `has_fact(type_name, …)` gate.
The first cut only armed the declare-then-use prelude when the witness *target* (or a rule on its reach
path) was *directly* gated, so these carriers got no prelude and their minimal witnesses still used an
undeclared `\foo`. The fix lets the prelude follow a rule's **mandatory-first prefix**: when the target is
not itself gated, it descends the leading mandatory rule reference (e.g. `→ checked_type_identifier`) and
arms on that inner gated rule — the one that actually renders — while a directly-gated rule still
short-circuits exactly as before (purely additive). The flat fact store means the existing top-level
declaration hosting satisfies the inner `has_fact` even when the use-site sits deep inside a procedural
block. This witnessed the block-scoped carriers (`known_unscoped_block_type_identifier`,
`known_unscoped_block_covergroup_identifier`, and a block-context class-type provisional), dropping
SystemVerilog `UNKNOWN 46 → 43` (witness `1242 → 1245`), again deterministic with zero newly-unknown rules
and every fully-certified grammar byte-identical. The deeper remainder that needs a *class scope* or
*class-member* context around the use-site (`extern_constraint_declaration`, the class-scoped call family)
is the next increment.

The next increment closed the **class-scope** carriers, and the way it was found is a small lesson in
*where* a constraint actually lives. A use-site like `known_unscoped_class_scope_class_identifier` needs
its name declared as a *class* specifically (`fact_attribute_equals(type_name, …, declaration_family,
class)`), so the prelude must host a producer whose declaration emits a `class`-family fact. Two such
producers exist — a *forward* declaration (`typedef class foo;`) and a *typedef alias*
(`typedef <existing-type> foo;`) — and the prelude was committing the alias, whose declaration **cannot
parse in isolation**: its source type is itself a `has_fact(type_name, …)` gate, so on an empty store
`typedef \foo \foo ;` is rejected at the source-type position and no class fact is ever recorded. The
instinct was that the *producer rule* was wrong, but the two producers share a byte-identical body — the
difference is one level up, in the **host branch** each is reached through: the alias is wrapped in
`kw_typedef class_type … ` (a gated mandatory *sibling*), the forward in `kw_typedef kw_class … ` (a clean
keyword). So the constraint is a property of the *path that renders the declaration*, not of the producer
rule. The fix makes producer selection **reach-path-aware**: a first pass walks each candidate producer's
forced reach path and skips any whose mandatory off-path siblings force a store-gate the empty-store
prelude cannot satisfy (reusing the same mandatory-descent store-gate analysis the store-free reach pass
uses), preferring a producer reached through a *self-contained* declaration; a second pass restores the
prior "first reachable producer" behaviour, so a candidate is never dropped and an already-witnessed
target — whose path is necessarily clean — keeps its exact prelude. With it, the forward declaration is
chosen, the class fact is recorded, and the class-scope use-sites witness:
SystemVerilog `UNKNOWN 43 → 41` (witness `1245 → 1247`), deterministic at seeds 0/7/42 with zero
newly-unknown rules and every fully-certified grammar byte-identical (the path is capability-gated on the
name-matching predicates, so it is structurally inert for any grammar without them).

A further increment widened *where* the declare-then-use prelude looks for its gate. The first version
only found a gate on a rule's mandatory-**first** element — but the out-of-class
`extern_constraint_declaration` family hides its gate behind a leading `constraint` keyword and *inside an
ordered choice* (`class_scope → class_scope_type := ( … | known_unscoped_class_scope_class_identifier |
… )`), so no prelude armed and the forced witness `constraint \foo :: \foo {}` was rejected (the class
`\foo` was never declared). The discovery now also scans past a leading run of optional/keyword elements
and descends an ordered choice — but only as far as the **first rendered position that is unavoidably
store-gated**, and only into a choice that has *no ungated escape*. That boundary matters: a first attempt
that scanned every element and every choice regressed six rules, because it reached a deep, dodgeable
`type_name` gate sitting *behind* a self-satisfying producer (a parameter declaration) and armed a
structurally-invalid prelude — a regression the deterministic strict-subset gate caught immediately. The
refined discovery, reusing the same mandatory-descent store-gate analysis, stops at the first genuinely
unavoidable gate and so arms a prelude only where one is both needed and safe:
SystemVerilog `UNKNOWN 41 → 38` (witness `1247 → 1250`), again deterministic at seeds 0/7/42 with zero
newly-unknown rules and every fully-certified grammar byte-identical.

The next increment was a subtler kind of generator⟷parser disagreement — not a missing declaration but a
*name collision*. A witness for `property_qualifier` (`rand`/`static`/… on a class property) wraps the
target in a class, and the witness generator names both the class and the property's variable with the same
canonical identifier `\foo`. Naming the class emits a `type_name` fact, so the parser then sees the
variable's `\foo` as a *known type* and — because a declaration's type slot
(`data_type_or_implicit := data_type | implicit_data_type`) tries the type branch first — greedily consumes
it as the type, leaving no variable name and rejecting the sample. The fix is the generation-side dual of
the parser's own type-vs-identifier disambiguation: **collide-aware free-name diversity** — when a free
declaring identifier would re-render a name already in the store under a fact kind some name-gate consumes,
the generator renders a distinct name instead (`\foo` → `\foo_0`). Keyed on the grammar's own name-gate
kinds (never a rule name) and active only inside the witness pass, it is byte-identical everywhere else:
SystemVerilog `UNKNOWN 38 → 37` (witness `1250 → 1251`), deterministic at seeds 0/7/42 with zero
newly-unknown rules and every fully-certified grammar still green.

The next increment reached the declare-then-use prelude to a gate carried by a mandatory **off-path
sibling**. The first two prelude-discovery legs look only at the directly-gated reach *hops* and at the
*target's own* mandatory prefix. But some targets are reached *through* a host whose store-gate is a
mandatory sibling of the on-path element — rendered alongside the path, yet on neither place the legs
inspect. The canonical case is the SystemVerilog constraint body `constraint_set`, reached via the
out-of-class `extern_constraint_declaration_sv_2017 := ( kw_static )? kw_constraint class_scope
constraint_identifier constraint_block`: the reach path forces the last element (`constraint_block`, to
descend into the body), but the `class_scope` two elements earlier is a *mandatory* sibling the forced
derivation must also render — and it is store-gated on naming a *declared class*. So the forced witness
`constraint\foo ::\foo {…}` rejected on the undeclared class `\foo`, and no prelude armed because neither
the hops nor `constraint_set`'s own prefix carries the gate. The fix adds a third discovery leg that walks
each reach hop's reference site and, at every mandatory off-path **sequence** sibling of the on-path
element (the only positions that render alongside the path), finds the positive name gate that sibling's
render routes through — reusing the *same* "stop at the first unavoidably store-gated position, refuse any
ordered choice with an ungated escape" guard that bounds the prefix-scan leg, so a prelude arms only where
one is both needed and safe. The existing machinery then does the rest unchanged: it hosts a
self-bootstrapping forward-class declaration (`class\foo ;endclass`) upstream and forces the off-path
`class_scope` identifier to echo `\foo`, so the constraint parses with a declared class. The leg is tried
only when the first two find nothing (every already-armed target is byte-identical) and runs only for
still-unknown targets (it can only *add* witnesses), with the parser the sole judge. It closed not just
`constraint_set` but three more targets of the same shape — `declared_class_alias_identifier` (whose
`typedef <source-type> <alias>` host renders the gated source type as a sibling of the alias) and the
checker-bind pair `named_checker_port_connection` / `…_sv_2017` — their witnesses showing the prelude and
the earlier collide-aware free-name diversity composing cleanly (`class\foo ;endclass typedef\foo \foo_0 ;`,
`checker\foo ;endchecker bind\foo_0 \foo \foo_0 (.*);;`): SystemVerilog `UNKNOWN 37 → 33`
(witness `1251 → 1255`), deterministic at seeds 0/7/42 with zero newly-unknown rules and every
fully-certified grammar still green (the leg is structurally inert for any grammar without name-matching
store gates). The residual is now the reach-*routing* cohort — rules that reach their context but route
through a sibling once there — plus a small declaration remainder.

The next increment attacked that reach-*routing* cohort with a **carrier-diversification reach pass**.
The reach passes so far steer to a target through the *shortest* path, which the breadth-first reach
walk discovers by reaching every rule through a single (shortest) parent. But sometimes whether a
target witnesses depends not on the path *to* it but on the **trailing context the chosen parent
supplies** *after* it. The class-scope `type_parameter`/`interface_class` family is the worked example:
the rule `class_scope := class_scope_type scope_resolution` is reached, the prelude declares `\foo` a
type parameter, and the sample parses — but reaching `class_scope` through a short data-declaration
carrier renders a `:: <id>` suffix, and on re-parse the *generic* `scoped_class_scope_identifier`
alternative (gated only to exclude a *class* head, not a type-parameter one) consumes that `<id>` and
shadows the per-family alternative. Reaching the very same `class_scope` through `class_new` instead
(`( class_scope )? new`) renders a `:: new` suffix — the generic alternative cannot consume the `new`
keyword, so the per-family alternative finally witnesses. The pass formalizes exactly this move: for a
residual target that parses-but-routes-elsewhere, it walks the default reach chain and, for each rule on
it, re-routes the plan to reach that rule through an **alternative parent** (from a reverse
rule-reference index), keeping the tail to the target intact, then re-checks the witness through the
real parser. Like every reach pass it runs last over only the still-unknown rules and unions only
re-parsing witnesses, so it is strictly additive and structurally inert for a fully-certified grammar
(empty residual ⇒ it never runs). It witnessed `known_unscoped_class_scope_type_parameter_identifier`
(via a carrier where `class_scope`'s trailing `::` has no class-identifier suffix), taking
SystemVerilog `UNKNOWN 33 → 32` (witness `1255 → 1256`), deterministic at seeds 0/7/42 with zero
newly-unknown rules. The two **call-form** cousins of that family (`…scoped_call…`) are an *honest
documented limit* of this generative approach: a `T::method()` call is ambiguous with a package-scoped
call at the expression level, *above* the rule whose alternative we want, so no carrier disambiguates
it — closing them would require tightening the grammar's generic alternative to also exclude
type-parameter and interface-class heads, a change deliberately deferred until a *real* parse failure
(not merely an unwitnessed fragment) justifies it.

A later hardening increment closed a **silent-degradation** hole in the armed prelude itself:
**fact-kind integrity with a depth-fresh retry**. The prelude's injected iteration must derive the
producer's *host* declaration — including the host's deep **mandatory siblings** (a
`property_declaration` must also complete its `property_spec`, a ~25-level expression chain) — but
the per-target witness depth budget only ever measured the *main* reach chain (the target's own
subtree at tier 1, the main chain's deepest mandatory off-path sibling at tier 2); the prelude's
own sub-path was invisible to both tiers. When the injected forced branch died on that hidden
depth (`… depth exceeded … while expanding rule 'number'`), the ordered-choice fallback quietly
rendered a *shallower sibling of the wrong declaration family* — a `sequence \foo ; … endsequence`
prelude feeding a `has_fact(property_name, …)` gate — and nothing checked that the iteration had
emitted the armed fact kind at all. A witness could then only succeed *accidentally*, when the
main path happened to render a self-emitting host; any reach re-routing away from such a host
(exactly what an unrelated grammar reshape did) turned the broken prelude into a lost witness.
The fix encodes the prelude's contract directly: after each injected iteration the generator
verifies a fact of the armed `(kind, family)` now exists in the generation-time store, and when it
does not (or the render failed outright) it rolls the discarded attempt back and retries **once**
under a depth-fresh budget measured from the injection depth *plus the sub-path's own deepest
mandatory off-path sibling* — the same tier-2 measure, applied to the sub-path the tiers cannot
see. A retry that still cannot produce the armed fact fails the attempt *loudly* instead of
handing the gate an unusable store. Count preludes and every injection that already emitted the
right fact are byte-identical by construction; on the canonical SystemVerilog run the headline
accounting is unchanged (`UNKNOWN=20`, union `UNKNOWN=1`, deterministic at seeds 0/7/42) while the
plannable pass witnesses one more target directly and eight fewer probe samples fail to re-parse —
and the property-gate witness now carries a *property* prelude, making it robust to reach
re-routing instead of dependent on an accidental self-emitting host.

### Closing the SVA operator layer, and what the residual is now

Past the reach passes, the last stretch of the SystemVerilog drive (`UNKNOWN 32 → 22`) was not
reach engineering at all — it was **grammar fidelity**: restoring IEEE-1800 syntax the extracted
grammar had dropped, and eliminating left-recursion the runtime cycle-breaker could not handle. Six
released slices closed it. Three restored missing brackets/braces the LRM mandates — the covergroup
trans-repeat forms `(1[*2])` / `(1[->2])` / `(1[=2])` (`UNKNOWN 32 → 31`, witnessing `repeat_range`),
the bins-set form `bins b = { … }` (`31 → 30`, witnessing `with_covergroup_expression`), and the
bounded-property operators `nexttime [3] a` / `s_always [1:2] a` (`30 → 29`); each was a *real* parse
defect (the bracketed forms had been rejected) as well as a cert witness. One restored a store-gated
identifier via a literal-count declaration prelude (`29 → 28`). The last two were the **SVA infix
left-recursion cascade**: the assertion `sequence_expr` and `property_expr` rules were flat,
directly-left-recursive ordered choices (`A := A op A`), which PGEN's then indirect-only LR eliminator
could not rewrite, so the runtime cycle-breaker blocked every infix operator and they *rejected* at the
operator. (⭐ Since `A2.5` the eliminator handles that shape natively — but this cascade stays, and
would still be the right answer: it encodes IEEE 1800 §16's **precedence**, which is language-specific
and no engine can infer. LR elimination fixes the *recursion*, not the *precedence*.) Restructured into an IEEE-1800 §16 Table 16-3 precedence cascade — sequence operators
`a intersect b` / `a within b` / `a ##1 b` (`28 → 26`) then property operators `a until b` /
`a s_until b` / `a iff b` (`26 → 22`) — the operators now parse with correct precedence, every
previously-parsing form keeps its exact AST carrier (the cascade is schema-preserving), and the four
property-only `until`-family keywords witness. (One honest limit is documented in place: the tight
prefix operators `not` / `nexttime` keep pre-fix dispatch precedence, so `not a until b` parses as
`not (a until b)` — unchanged behaviour, deferred until a consumer needs strict prefix precedence.)

At `UNKNOWN=22` the residual is now its irreducible core, and it is adjudicated in full. **Nineteen
are `no_path` non-defects** under the canonical `(systemverilog_file, sv_2017)` entry, re-derived by
re-running cert-coverage from other roots/profiles. **Six are genuine 1800-2023 features**
(`class_constructor_super_args`, the interface-class family, `union_modifier`): re-running under the
`sv_2023` profile drops all six from the residual — they genuinely *witness* there, so a
multi-profile union certifies them. **Eleven are rooted under the `library_text` / parseable-fragment
start symbols**: re-running from the `sv_multi_entry_root` umbrella collapses `no_path` from 19 to 8,
so the library/include/parseable-fragment subtree *gains reach* — but a tools-first re-derivation
(2026-06-29) shows it does **not** yet *witness* there (`UNKNOWN` stays 22 under that entry at seeds
0/7/42): `PGEN_CERT_COVERAGE_DEBUG_PROBES=1` shows the witness pass produces trivial
`""`/`";"` samples that route through a sibling alternative, or malformed forced samples where the
`file_path_spec` rule emits its own literal name instead of a path token (an LRM-extraction artifact
since corrected to an LRM-faithful path lexeme — see *Library-cohort LRM fidelity* below). So these
eleven are genuine **reach/generation gaps**, not free accounting. Two more are LRM clause-number decomposition leaves
(`kw_n_29`/`kw_n_48`, synthetic, referenced, blessed — never deleted without LRM-proven absence); a
tools-first re-derivation (2026-06-29) found these two are **present in the `sv_2023` profile's rule
set and genuinely *witness* there** — the generation-IR dump (`--dump-gen-ast --grammar-profile
sv_2023`) shows both, and `sv_2023` cert-coverage leaves neither in its `UNKNOWN` set — correcting an
earlier note that they were profile-filtered out of `sv_2023`. So the multi-profile union certifies
these two as well. **Three are the genuine canonical-entry reach-gaps**: `context_member_method_call`
is a store-gated witness-reach gap (the `head.member[idx].method()` form *parses* with a declared
head — the generator just cannot yet synthesise the name-coupled declaration prelude its gate needs),
and the two `…scoped_call…` cousins are the `T::method()` expression-level ambiguity described just
above. So the headline number is honest in both directions: every one of the 22 is named, and none is
silently reclassified as "doesn't count".

That *endgame accounting* step is now a shipped, opt-in tool: `ast_pipeline
--report-certificate-coverage` accepts a repeatable `--cert-union-config <entry>[:<profile>]` flag
that unions the verified covered (`proof ∪ witness`) rule sets across the supported configs and prints
an extra `CERTIFICATE-COVERAGE-UNION:` line. The union is **sound by construction** — it credits a
rule only when some config *positively* covers it (a proof or a witness), never merely because a
profile leaves the rule out of its universe — so a rule that no config covers stays `UNKNOWN`.

A witness is only sound if the sample is **verified from the same start symbol it was generated
under**. Certificate witness verification is therefore **entry-aware**: every generated parser exposes
`parse_full_from(entry)` (and `parse_from(entry)`) — a full-input parse that begins at any rule, not
only the canonical entry — and each `--cert-union-config <entry>[:<profile>]` config verifies its
witnesses from *that* entry. This is what lets an *entry-relative* rule — one rooted under an alternate
LRM start symbol such as `library_text`, unreachable from `systemverilog_file` by design — be confirmed
at all: the same `library_text`-rooted sample the generator targets it with is now parsed back from
`library_text`, so the real parser can testify that the rule was exercised. (`parse_full_from`'s default
arm is the canonical entry, so a single-entry grammar is byte-identical to before this capability
existed.) For SystemVerilog,

```bash
ast_pipeline grammars/systemverilog.ebnf --report-certificate-coverage \
  --grammar-profile sv_2017 --entry-rule systemverilog_file --count 40 --seed 0 \
  --cert-union-config systemverilog_file:sv_2023 \
  --cert-union-config sv_multi_entry_root:sv_2017 \
  --cert-union-config library_text:sv_2017 \
  --cert-union-config systemverilog_parseable_file:sv_2017
```

prints the byte-identical canonical line (`UNKNOWN=22`) plus `CERTIFICATE-COVERAGE-UNION: … UNKNOWN=3`
(deterministic at seeds 0/7/42). The `sv_2023` config certifies the 6 profile-relative rules **and**
the 2 extraction leaves (all eight witness there); the `library_text` / `systemverilog_parseable_file`
configs, now that verification honors the entry, certify all **11 entry-relative** library/include/
parseable-fragment rules. The union residual is therefore exactly the **3 genuine canonical-entry
reach-gaps** (`context_member_method_call` and the two `…scoped_call…` cousins). Reaching a literal
`UNKNOWN=0` for SystemVerilog then needs only that last reach-gap work.

### Library-cohort LRM fidelity

Once entry-aware verification made the library cohort *witnessable*, one of those witnesses was still
honest only by accident: the `file_path_spec` lexeme was a **literal-keyword extraction artifact**
(`kw_file_path_spec_c26c9dc9 := trivia /file_path_spec\b/`) that matched only the literal word
`file_path_spec`, so the `include`/`library` productions accepted that one token and **rejected every
real file path**. IEEE 1800-2017 §33.3.1 / Annex A.1.1 define `file_path_spec` as a file-system *path*
token (absolute or relative, wildcards `?`/`*`/`...`, `/` separators) — not a keyword. The rule is
therefore corrected (release `1.0.150`, ledger `SV-0012`) to an LRM-faithful path lexeme
`/[A-Za-z0-9_.\/?*~$+]+/`, keeping the rule's name and arity (so the typed carrier and the AST-dump
schema are byte-identical). The `include`/`library` cohort now accepts real §33 paths — `include
../rtl/cpu.v;`, `library mylib /path/to/*.sv;`, `library rtl ./src/*.sv, ./pkg/*.sv -incdir ./inc;` —
and the cohort's cert witnesses now exercise a genuine path token rather than the literal name. (`-` is
deliberately excluded from the class so the `-incdir` flag stays separable; a hyphenated filename is the
one documented limitation.) The change is confined to the `library_text` analysis entry — the
`systemverilog_file` embedding entry never reaches the library cohort — so the canonical cert
(`UNKNOWN=22`) and the 4-config union (`UNKNOWN=3`) are byte-identical across seeds 0/7/42.

### Closing two of the three reach-gaps: the class-scoped-call cousins

The first two of those three canonical reach-gaps then closed with a single grammar-gate. Both
`known_unscoped_class_scoped_call_interface_class_identifier` and
`known_unscoped_class_scoped_call_type_parameter_identifier` are head branches of
`class_scoped_call_prefix` — the prefix of a class-scoped subroutine call like `IF::method()`. The
certificate probe reported them `parsed=true witnessed_target=false` (the sample parses, but the cousin
branch is never the one that fires), and a scoped `--trace-rules class_scoped_call_prefix` pinned why:
the *first* head alternative, `scoped_class_scoped_call_prefix_identifier` (the `<pkg>::<class>` form),
was gated only by `lacks_class`. A head declared `interface_class` or `type_parameter` is not a class,
so that gate passed — and because `package_identifier` accepts any identifier, the branch
**longest-matched** `IF::method` as `<pkg>::<class>` (14 bytes) over the correct cousin's `IF` (5
bytes). It then failed the mandatory trailing `::`, and the call fell through to the ungated
`package_scope` call route, emitting a `package_scope`/`tf` shape for what is semantically a
class-scoped call. The `class` head never had this problem, because `lacks_class` correctly rejects the
`<pkg>::<class>` branch for it — which is exactly why only the *other two* families were `UNKNOWN`.

The fix is the same store-consultation tightening used elsewhere: two AND-stacked
`lacks_fact_attribute_equals` predicates (`interface_class`, `type_parameter`) now join `lacks_class` on
that branch, so the `<pkg>::<class>` form fires only for a genuine package scope and an
interface-class/type-parameter head falls through to its dedicated cousin — routing the call through
`class_scoped_tf_call` (the LRM-correct shape). Both cousins witness, the canonical residual drops
`UNKNOWN 22 → 20` and the 4-config union `3 → 1` (deterministic at seeds 0/7/42, `spf=0`, every other
grammar byte-identical), and the only remaining reach-gap is `context_member_method_call` (a store-gated
declaration-hosting carrier). Because the affected calls now emit `class_scoped_tf` instead of
`package_scope`/`tf`, this is an AST-shape *correction* (the strings still parse; no new node kinds;
schema unchanged) — released as `1.0.151`, ledger `SV-0013`. SystemVerilog is now a single rule from a
fully-certified multi-config union.

### Closing the last reach-gap: the structured-witness composition pass

The final rule, `context_member_method_call`, had resisted two implement-and-revert attempts and the
entire five-pass witness apparatus — and the reason turned out to be *structural*, not a missing
mechanism. The rule is store-gated (`has_fact(variable_binding, <head>)`): a witness must
simultaneously (1) contain a *prior typed declaration* that routes through the grammar's one
`variable_binding`-emitting producer, (2) render the chain *head* as exactly the declared name, and
(3) render the target's own distinguishing chain structure. The generator already owned machinery
for **each** condition — the declare-then-use name prelude, the gated-consumer name replay, and
target-own structure forcing — but each lived in a *different* witness pass, so no single generated
sample ever satisfied all three at once. A fresh parse matrix (hand-fed variants through the real
parser) confirmed the coupling empirically: the natural attribute carrier witnesses the rule the
moment a typed declaration precedes it and the head matches; an untyped or wrong-producer
(`localparam`) prelude parses but never witnesses.

The close is therefore a **composition pass**, `generate_structured_witnesses` — a final
residual-only pass that assembles the proven pieces into ONE reach plan: the name prelude is armed
with a pass-scoped *producer admission* extension (the producer's `@emit_fact` names a dotted
sub-payload rather than its whole render, so the emitted name is resolved to the producer's leading
rendered token — kept **with its lexical terminator**, because replaying a trimmed escaped
identifier immediately before `.` would fuse the two into one token, which was precisely the one
failure the first probe run exhibited); the prelude's sub-derivation *forces the typed branch* of
any ordered choice that has a render-empty escape (`data_type_or_implicit`), so the declaration is
fact-emitting (`int foo;`-typed, never `foo;`-untyped); the gated consumer, being multi-token, pins
only its **head leaf** to the declared name (single-token consumers keep the existing whole-render
replay unchanged); and the target-own structure directives ride in the same plan. The real parser
remains the sole witness judge. Everything new is scoped to the pass itself, which runs only over
rules still unwitnessed after every earlier pass — so a fully-certified grammar (empty residual)
never executes it, and every earlier pass keeps a byte-identical stream; the six certified
cert-lane grammars were additionally proven byte-inert by a baseline↔candidate byte-compare of
their full cert reports. The witness landed on the first composed probe: canonical
`witness 1321 → 1322`, canonical `UNKNOWN 12 → 11`, union `UNKNOWN 1 → 0`, deterministic at seeds
0/7/42 with `spf=0` — **the SystemVerilog multi-config union has no `UNKNOWN` left**.

### Declared witnesses: a text the grammar's author gives, checked by the parser

Every pass above finds its own texts: the sample generator draws them, and the reach passes compose one for a rule that nothing reached. Some rules stay out of their reach for a reason that is a limit of the generator, not of the parser. The regex grammar's rules for the option `x` are the case that brought this pass: the option is set by a letter in an option setting, the rule that reads a blank asks whether the option is in force, and the generator writes nothing for a lookahead, so it never writes a pattern in which the option is in force for the parser. The reach pass composes `(?#)` for such a rule; the text parses and the rule is not committed (`[plannable-probe] rule='xmode_blank' parsed=true witnessed_target=false sample="(?#)"`).

A grammar can therefore **declare** a witness on a rule (`ENGINE-UNIVERSAL-SERVICES.148`):

```ebnf
@witness: "(?x) a # c\nb"
xmode_blank = ( whitespace | xmode_unicode_blank )+ xmode_on -> $text
```

The certificate's last pass reads each declared text with the grammar's real parser, from the entry rule, under the profile being certified. The judge is the same parser as in every other pass; what differs is who wrote the text.

- A declaration **holds** when the parser reads the whole text **and** the declaring rule is among the rules the parse committed. Only then do the rules of that parse count as witnessed.
- A text the parser refuses is named: `DECLARED-WITNESS-REFUSED: rule='…' text="…"`.
- A text the parser reads without committing the declaring rule is named: `DECLARED-WITNESS-RULE-NOT-COMMITTED: rule='…' text="…"`.
- A declaration on a rule that the certified profile prunes is not read under that profile.

The report gains one line for a grammar that declares a witness:

```
CERTIFICATE-DECLARED-WITNESS: grammar='regex' declared=24 held=24 refused=0 rule_not_committed=0 only_declared=41 only_declared_rules=[…]
```

| Field | Meaning |
|---|---|
| `declared` | the declarations read under this profile |
| `held` | those that hold |
| `refused` | those whose text the parser refuses |
| `rule_not_committed` | those whose text is read while the declaring rule is not committed |
| `only_declared` | the rules that no generated sample and no reach probe witnessed: their only witness is a declared text |

**What a declared witness proves, and what it does not.** It proves that the parser reads the rule on a real text. It does not prove that the sample generator can write such a text, so the closed loop does not exercise the rule. `only_declared` is that gap, counted; it should fall as the generator learns, and at zero the declarations can be removed. It can also rise on purpose: a grammar may close a rule to the generator with a generation-side gate when the generator writes it unsoundly, and the rule's declared text is then its only witness (the [annotation system](annotation-system.md), *Closing a rule to the generator*; the regex grammar of release `1.1.119` does so for twelve rules, and its count reads 55 to 62 over nine runs). The pass runs whenever a declaration exists, not only when a rule is left over, so a declaration that stopped holding after a grammar edit is reported at every run.

**The negative control.** A copy of the regex grammar with two declarations made false on purpose (one text the parser refuses, one that does not commit its rule) reads `declared=24 held=22 refused=1 rule_not_committed=1`, names both, and its two rules go back to `UNKNOWN`. Without its 25 declarations the same grammar reads `witness=353 UNKNOWN=41`; with them, `witness=394 UNKNOWN=0` (regex release `1.1.117` after its maintenance update of 2026-12-15, the default profile, seed 0; 24 of the 25 are read under the default profile and all 25 under `relaxed`). **A declaration is removed when its reason is gone.** That update rewrote one rule from a lookahead form, which the generator cannot write, to a list of characters, which it writes; the certificate then read the rule from generated samples in every run, and the rule's declared text was deleted from the grammar.

A grammar that declares no witness prints no such line, and its report is byte for byte the one it had (measured on `json`, `return_annotation`, `semantic_annotation` and `ebnf`, at two seeds each, against the binary of the release before).

### The recognized SV certificate-coverage accounting basis

Because that union is sound and deterministic, it is SystemVerilog's **recognized
`fully_certified`-accounting basis** — the honest internal trust figure for "how close is SV to fully
certified." A number is only as trustworthy as the oracle that re-derives it, so the recognized basis
is not left as prose: it is locked by a re-runnable, deterministic gate,
`make -C rust SHELL=/bin/bash sv_cert_recognized_union_gate`. The gate runs the
`--report-certificate-coverage` + 4-config `--cert-union-config` invocation *for each* of seeds
0/7/42 and asserts every field below against the tracked contract
(`rust/test_data/grammar_quality/systemverilog_recognized_cert_union_contract.json`), together with
`sample_parse_failures=0`, the union residual rule set compared order-insensitively, and
byte-for-byte agreement between all three seeds. (The gate adds a proof surface only — it changes no
grammar, parser, generator or generated artifact; the cert numbers are read-only measurements.)

#### The live tuple

<!-- SV-CERT-UNION-TUPLE:BEGIN — held equal to
     rust/test_data/grammar_quality/systemverilog_recognized_cert_union_contract.json by
     scripts/check_published_version_currency.sh (PUBLISHED-VERSION-CURRENCY, tier 4).
     Re-baseline the contract first; this table is the published view of it, never the source.
     The verdict row is DERIVED from expected_union_unknown by the checker, so it cannot drift
     away from the numbers above it — which is exactly how this section once came to assert
     `fully_certified` while the numbers beneath it said otherwise. -->

| Field | Contract key | Value |
|---|---|---:|
| canonical `total` | `expected_total` | 1654 |
| canonical `proof` | `expected_proof` | 24 |
| canonical `witness` | `expected_canonical_witness` | 1615 |
| canonical `UNKNOWN` | `expected_canonical_unknown` | 15 |
| union `witness` | `expected_union_witness` | 1630 |
| union `UNKNOWN` | `expected_union_unknown` | 0 |
| union residual rule set | `expected_union_residual_rules` | `[]` |
| recognized `fully_certified` via the union | `fully_certified_via_union` — derived as `expected_union_unknown == 0` | true |

<!-- SV-CERT-UNION-TUPLE:END -->

✅ **SystemVerilog IS recognized `fully_certified` on the union basis, as of 2026-08-22**
(`SV-CORPUS-GRAD.13c.2x.9`(c1)). The `done_rule` requires `union UNKNOWN = 0`, and it is `0`.

⭐ **Since `SV-CORPUS-GRAD.3.29` (2026-09-03, release `1.0.206`) the union has a FIFTH entry,
`cross_body:sv_2017`, and the canonical basis carries two UNKNOWN rules that are excluded from it *by
construction* rather than by a gap.** `cross_predefined_type_identifier` and its terminal admit
`CrossValType` / `CrossQueueType` (IEEE 1800-2017 §19.6.1.3, the two implicit typedefs in the body of
a cross) only while a `cross` scope is open, and the only rule that opens that scope is the cross
body's `{`. From the entry `systemverilog_file` the witness planner renders the recognizer inside a
module-level declaration (`[plannable-probe] … parsed=false … sample="localparam CrossValType\foo ;"`
— rendered correctly, refused by the scope gate), so no canonical-entry sample can witness it; parsed
from the cross body itself the scope is open and both rules are witnessed. That is the same shape as
`delay2_sv_2023` (profile-excluded from the `sv_2017` canonical basis, `.13p`), now on a scope, and
it is why canonical `UNKNOWN` reads 13 while union `UNKNOWN` stays 0.

⛔ **Read that for exactly what it says.** It is a statement about the *proof surface* — every rule
in the grammar is now covered by a verified unreachability proof or a verified reachability witness —
and it is **not** the three-leg `Done` bar. SystemVerilog's live status is unchanged at `Mostly
Done`, because leg 3 (an officially-recognized external corpus, asserted as a pass) has no declared
surface for any family yet. See [Quality and Closure Model](quality-and-closure-model.md#what-done-means--the-three-leg-bar).

#### Reading the tuple

Measured on release `1.0.256` (2026-12-18), seeds 0, 7 and 42 alike. Both accountings close
arithmetically — canonical `24 + 1615 + 15 = 1654`, union `24 + 1630 + 0 = 1654` — and the two are
related by exactly one number: the union credits **15** rules the canonical single-config accounting
cannot, and the canonical `UNKNOWN` falls by the same **15**. Each of them is reached from an entry
other than `systemverilog_file`, and is covered once that entry is declared, which is precisely what
the union configs declare:

- eleven library / include / parseable-fragment rules — `sv_multi_entry_root`,
  `systemverilog_parseable_file`, `parseable_source_item`, `include_statement`, `library_declaration`,
  `library_description`, `library_text`, `kw_file_path_spec_*`, `kw_incdir_*`, `kw_include_*`,
  `kw_library_*` — and, since `1.0.256`, `library_include_directories`, the `-incdir` list lifted out of
  `library_declaration` into a rule of its own;
- `cross_predefined_type_identifier` and `cross_predefined_type_name`, witnessed from the cross body
  (below);
- `dpi_open_packed_dimension`, witnessed from `dpi_import_export`.

So the union residual is empty.

**Six rules are witnessed by a text the grammar declares** (`@witness`, *Declared witnesses* above),
since `1.0.256`: the parser reads each on a one-line text that the sample generator does not write.
`interface_port_declaration`, with `port_interface_identifier`, `interface_identifier_decl` and
`list_of_interface_identifiers`, needs the name of a port of the header in a module item
(`module m(a); bus a; endmodule`), and the producer of that fact is in the header, off the generator's
reach path. `nettype_scope_prefix` needs a package that declares a nettype
(`nettype p::nt nt2;`). `ansi_port_default_inherited_sv` needs a header that allows the default of a
bare port (`input int a, b = 2`). The certificate prints
`CERTIFICATE-DECLARED-WITNESS: declared=3 held=3 refused=0 only_declared=6`. The gap in the generator is
`ENGINE-UNIVERSAL-SERVICES.141`.

**Until `1.0.256` no release ran this gate.** No mirror job replays it (`CI-PARITY-GATE-ROT.4(c)`), and
its contract was re-derived last on 2026-10-18. The release's first build read 12 rules `UNKNOWN` in
the union: the six above, and six rules of the member path of a select, which no text fills (removed,
ledger `SV-0161`). It is a family gate of the release ceremony now (`ENGINE-UNIVERSAL-SERVICES.173`).

#### The twelfth rule, and how it was closed

Until 2026-08-22 there was a twelfth canonical `UNKNOWN`, `known_unscoped_property_identifier`,
covered by no declared configuration and forming the whole union residual. It is kept here because
the way it closed is the useful part.

It was a **proof-surface gap, not a parser defect**, and that was measured rather than argued. The construct the rule names parses successfully through this very parser
(`SV-CORPUS-GRAD.13c.2x`(a) put it through), and `SV-CORPUS-GRAD.13c.2x.9` then showed the rule is
not merely parseable but **committed** on an ordinary two-line carrier —
`property myprop; 1; endproperty  property q; myprop; endproperty` reports
`rule_committed_counts["known_unscoped_property_identifier"] = 1` under
`--dump-rule-outcome-counts-json`, the same transactional coverage stack this certificate measures
under.

What is missing is a *witness the planner can reach*, not correctness — and as of 2026-08-22 the
reason is pinned. The reach plan is correct hop for hop, down to the branch index; the generator
renders it correctly; and the parse is then re-routed by a store gate on a rule the plan never
steered. The chosen carrier goes through `checker_instantiation`, whose first element
`ps_checker_identifier` is a *mandatory sibling* rather than a hop on the path to the target. The
generator draws its unscoped alternative, whose `has_fact(checker_name, …)` predicate rejects — the
declare-then-use prelude plants a package and a property, never a checker — so the enclosing choice
commits the textually identical `program_instantiation` instead and the whole property-expression
subtree is never entered. Rendering that sibling as `pkg::name`, which needs only the package fact
the prelude already plants, makes the same plan witness the rule. ⛔ That
also ruled out the tempting alternative close: a rule reached and committed by nine of thirteen
hand-written carriers cannot be promoted to `proof` the way `VERILOG-2005-PROFILE.6.7` promoted eight
genuinely profile-unreachable rules.

✅ **The fix was engine-universal and cost the grammar nothing.** The reach planner now steers the
*mandatory siblings* of a plan's path, not only the path itself: where a sibling's choice splits into
store-gated and ungated alternatives, the plan forces the ungated one — which is the branch the
existing escape analysis had already identified and then discarded as a bare boolean. `UNKNOWN` went
`1 → 0` with **zero grammar bytes, zero codegen bytes and zero generated-parser bytes**; the
SystemVerilog parser is byte-for-byte the one that was shipping before. Certificate tuples for
`json`, `regex`, `vhdl`, `systemverilog_preprocessor`, `rtl_frontend` and `rtl_const_expr` are
identical to the digit across the change. The mechanism is
[The Gate Flow](gate-flow.md) · `PGEN_REACH_ESCAPE_DUMP`.

#### When `fully_certified` was true, and what retired it

This section asserted the claim in bold, and the claim was true, from **2026-07-22** — when
`STRUCTURED-WITNESS-SYNTH.3/.4` closed the last reach gap and the contract was re-baselined to
`expected_union_unknown=0` (`2e1aaa53`) — until **2026-08-14**, when
`PGEN-ENGINE-UNIVERSAL-SERVICES-0032` (`0994c3c0`) landed the **indirect left-recursion admission
flip**. That flip absorbed the `casting_type` and `property_expr` knots and synthesised rules the
witness planner does not reach.

⭐ **The attribution is measured, not inferred.** Re-running the same binary on the same grammar with
the elimination pass held off gave `total 1365` and union `UNKNOWN 2` — so **69 of the 72 added rules
and 51 of the then-53 residual `UNKNOWN`s were the engine**, and the eleven grammar revisions in the
same window accounted for the other three and two.

The residual then fell from **53 rules to one**, and not by chasing the 53. `SV-CORPUS-GRAD.13c.2y`
(2026-08-20, release `1.0.193`) repaired an unrelated *over-rejection*: the IEEE 1800 keyword
`implies` had been bound to the arrow token of the same name, and `| property_expr implies
property_expr` was the **only** left-recursive alternative in `prop_primary_*`. Moving it to its
correct precedence level dissolved the `property_expr` indirect-LR knot outright — the 43
eliminator-authored `property_expr_lr_*` temporaries are no longer emitted at all, and nine SVA
`kw_*` operator tokens that could not be witnessed now are. `proof` moved `8 → 7` in the same step,
and that is an improvement rather than a loss: `property_expr_sv_2017` was PROVED only while the
eliminator had rewritten it, and it is now WITNESSED instead.

⚠️ **For six days this section published the retired claim as current, and that is the defect worth
naming.** The contract was re-baselined eleven times underneath it; four of its six published numbers
already disagreed with the tracked contract before HEAD's own measurement was considered; and nothing
in the repository read the published copy. `SV-CORPUS-GRAD.13c.2x.2` had already given the
*baseline* an identity block that is re-hashed on every run, so the JSON could say it was stale —
the repository had fixed the machine-readable half of a two-copy invariant and left the
human-readable half unwatched. The marker block above is the other half: since
`SV-CORPUS-GRAD.13c.2x`(c) the tuple **and its verdict** are held equal to the contract by
`scripts/check_published_version_currency.sh`, in both directions, so a re-baseline that forgets this
page now fails rather than drifting. The rebaseline history itself is deliberately *not* restated
here — it lives in the contract's own `rebaseline_note`, so there is no second copy to rot.

⚠️ **Bound, stated so the fix is not over-claimed.** One published tuple is watched: this one. A
re-runnable census
(`docs/tasks/artifacts/sv_corpus_grad/cert_union_rebaseline/published_cert_tuple_census.sh`) sizes
the rest — **63 further certificate-tuple lines across six book pages**, held by nothing. Most are
deliberate narrative (`total 1304→1324`, "the then-current headline was …") and must stay
unwatched; a checker that failed on every tuple in prose would be an adoption cost, not a fix.
Sorting the live claims from the historical ones is tracked, not waived.

### The corpus rule-coverage instrument (the external mirror of the certificate axis)

The certificate answers "can the *generator* reach and witness every rule?". The corpus mandate
(`SV-CORPUS-GRAD.7`) asks the mirror question from the outside: **does the vendored external
corpus actually *exercise* every rule the profile can reach?** Two parser-agnostic surfaces answer
it, both deterministic and diffable:

- `ast_pipeline <grammar>.ebnf --dump-rule-profiles out.json` — the **denominator**: the full rule
  inventory with, per rule, its declared `@profiles` set and its *derived* per-profile
  satisfiability (the same transitive computation the profile-orphan lint gates on). For
  systemverilog: 1,466 rules — satisfiable under `sv_2017` = 1,343, `sv_2023` = 1,362,
  `verilog_2005` = 1,115. The `sv_2017`/`verilog_2005` figures equal the certificate-coverage
  canonical totals — the two instruments cross-confirm each other's universe.
- `stimuli/sv/corpus_rule_coverage.py` — the **numerator**: for every external-corpus file the
  parser *accepts*, the generated parser's transactional coverage testimony (committed rules only —
  sound under PEG backtracking; failed parses contribute nothing) is unioned per profile and
  diffed against the inventory. Every rule lands in exactly one class: `covered`, **`GAP`**
  (satisfiable under the profile, fired by zero corpus files — the acquisition/crafting worklist),
  or `na_profile` (measured under its own profile's run instead). The tracked report
  (`stimuli/sv/characterization/rule_coverage_<profile>.md` + per-rule TSV) also names
  thin-coverage rules (≤3 files) and any file excluded with cause (the transactional coverage
  stack is >100× slower than a plain parse on pathological-backtracking inputs, so such files are
  timeout-excluded *by name*, never silently).

A **structural companion** lens (`SV-CORPUS-GRAD.7b`, `stimuli/sv/corpus_clause_coverage.py`) maps
the *keyed* corpus onto the LRM's own clause/chapter structure instead of onto grammar rules. Only
three inputs carry clause metadata — sv-tests `:tags:` (edition 1800-2017), ispras `ieee-1800-2012/`
dotted filenames, and ispras `ieee-1364-2005/` `test_*` filenames (Verilog) — so it speaks for a
~14% keyed slice of the vendored universe and is deliberately **not** a competing coverage
percentage. It reads only the committed adjudication manifests (no parser run) and answers two
questions the rule lens cannot: *which LRM chapters does the keyed corpus deliberately target* (every
parse-bearing chapter 5–35 currently has ≥1 keyed case — no chapter-level gap), and *how dense is the
negative axis per chapter* (the thinnest surface in the whole corpus — only 5 of 31 parse-bearing
chapters carry any clause-keyed `must_reject`; the bulk of the corpus's negatives are unkeyed ivtest
`CE` rows and sv2v bad-goldens that cannot be attributed to a clause without per-file adjudication).
Editions are kept distinct (clause *numbers* are not comparable across the 1364/1800 boundary); the
1364-2005 lane's verdicts are taken from the `verilog_2005` manifest where those files are
adjudicated. The two lenses are complementary — a rule can be covered while its chapter has no keyed
negative, and vice versa — so `.9` closes gaps surfaced by both.

Graduation (`SV-CORPUS-GRAD.5`) requires **both** zero unexplained divergences *and* 100% measured
coverage of the parseable surface (uncovered rules driven to a corpus case or an N/A-with-cause).

### The adjudication manifest — what is allowed to count as a defect signal

A raw corpus failure is not a parser bug. Roughly half of a vendored suite is *supposed* to fail:
intentionally-invalid negative tests, fragments that only compile as part of a multi-file unit, and
files whose text is not parser input at all until a preprocessing stage has run. The
**adjudication manifest** (`stimuli/sv/adjudicate_external_corpus.py` → the tracked
`stimuli/sv/characterization/adjudication_manifest.tsv`) is what separates those from the defect
signal, one row per file, deterministic and diffable.

Each row carries an **expected verdict** derived *only* from suite metadata, upstream driver
conventions, or an LRM-grounded pinned ruling — **never from what the parser currently does**. That
direction is the whole point: an expectation read off the parser can only ever confirm it.

| expected verdict | meaning |
|---|---|
| `must_accept` | valid at parse level (a file that should fail *later* — elaboration, lint — still parses) |
| `must_reject` | the text has **no derivation** in the LRM's grammar (Annex A, or the clause-5 lexical rules) |
| `chained_only` | adjudicable only with include/library chaining |
| `chained_must_accept` | must-accept **as part of its unit**, by the suite's own testimony that the unit is valid: a shipping design compiles, or a Surelog multi-source unit's committed golden log completes with no `[SNT:]`/`[FTL:]` and its driver names the file (`SV-CORPUS-GRAD.57`). The raw lane still parses the file alone and keeps it `deferred:chained_only`; the pipeline reading cashes the expectation on the row's accepted-under-expansion / accepted-in-unit verdict |
| `out_of_scope_with_cause` | owned by another lane, which the row names |

⭐ **`must_reject` is decided by the missing derivation, not by the upstream author's intent.** The
common case is a suite's own negative test, but the majority of the pinned rulings are the other
shape: text a *vendor tolerates* that the standard cannot derive. The taxonomy said "intentional
invalidity" for a long while, and by the time `SV-CORPUS-GRAD.3.23` looked at it, roughly thirty
pins contradicted their own definition — a hole waiting to be argued from, since a class defined by
intent has no answer for a file whose author intended it to be valid. It is now defined by the
grammar, which is the test that was always actually being applied.

Comparing expectation against the observed verdict yields the **adjudication class**. Only two of
them are defect signal — `divergence:unexplained_rejects_valid` and
`divergence:unexplained_accepts_invalid` — and their sum is the graduation bar. Everything else is
either a match, a lane deferral, or a **named** explanation: `explained_svpp_include`,
`explained_svpp_macro_use`, `explained_svpp_conditional`, `explained_svpp_protected_envelope`,
`explained_svpp_keywords_region` (`SV-CORPUS-GRAD.18`: the parse stops **on the very word** a
`` `begin_keywords `` region unreserves under the lane's profile — `reg [63:0] logic;` under
`"1364-2001"` — which the expansion stage renders as an escaped identifier since
`SVPP-EXPANSION.8` and the raw lane, which does not preprocess, cannot see; judged
token-exactly, never by a window, because a region can span a whole file; the pipeline lane
re-reads every such row by parsing it, and all four read `corroborated`),
`explained_svpp_macro_definition` (`SV-CORPUS-GRAD.20`: the parse stops **on** a `` `define ``
directive inside a design element, text the preprocessor consumes and the raw lane admits only at
the top level; token-exact as well),
`explained_timeout`, and `explained_store_gate` (`SV-CORPUS-GRAD.13w`: the parser's *sound store
gate* refused a provably-undeclared type identifier, and the row parses the moment that one name
is declared — see the blockquote under the live tuple below; since `SV-CORPUS-GRAD.13x.e` the class
also covers a name the file DECLARES WITH THE WRONG KIND or declares only AFTER the use — a net used
as a type, a package after `extends`, a class after `implements`, a class used before its declaration
with no forward `typedef class` — proven by a named transformation of the row's own bytes: every other
occurrence of the name is renamed at its own declaration, the name is declared as one prelude kind, and
the file parses; the transformation is published beside the verdict, and a file that also carries an
unresolved wildcard import is kept in the bar by the same soundness condition as before).

⭐ **An allowlist that conflates two spec categories converts a preprocessing dependency into a
parser defect — silently, and in the direction that makes the parser look worse.** The dependency
detector decides "does this file need the preprocessor?" by walking its `` ` ``-prefixed names and
reporting macro expansion for any name that is *not* a known compiler directive. Its allowlist held
`` `__FILE__ `` and `` `__LINE__ ``. But IEEE 1800-2017 separates exactly what the allowlist merged:
a **compiler directive** steers the compilation and leaves the surrounding text parseable as
written, whereas §22.13 defines those two names as predefined text **macros** that *expand* —
"`` `__FILE__ `` expands to the name of the current input file, in the form of a string literal" — so
`` $display(`__FILE__); `` is not parseable text until expansion happens. 33 files whose only
preprocessing dependency was one of them were therefore counted as parser defects
(`SV-CORPUS-GRAD.3.13`; a second, rarer case joined them — IEEE 1800-2017 §34's protected
envelopes, whose `key_block`/`data_block` payload is encoded bytes the decrypting tool replaces
with source text before compilation, now the `explained_svpp_protected_envelope` class).

Two rules keep that correction from becoming the thing it looks like — *lowering the bar by
relabelling*:

- **The criterion must be spec-derived and mechanical**, never per-row judgement. Here it is one
  clause cite and one constant. A reclassification argued case-by-case would corrupt the bar it is
  measured against, and the same leaf's four-verdict split shows why the discipline pays: of the 37
  rows in that ch22 family, 27 were the macro correction, **8 were a genuine grammar gap left in the
  bar** (in-scope compiler directives, which the SV grammar accepts only at file top level), and 2
  were the §34 case. A wholesale "it's all directives" relabel would have hidden a real defect.
- **It is reported as an adjudication correction, never as burn-down yield.** The tree states the
  before→after in both directions and separately from any grammar work.

Two later corrections follow the same two rules and are worth naming because they run in *opposite
directions* across the edition boundary, and each is decided by a clause plus a parse rather than by
reading the file. The **edition-keyword pass** (`SV-CORPUS-GRAD.3.37`) re-keys an `sv_2017` row
`must_reject` when its parse stops ON a word IEEE 1800-2017 Annex B reserves and IEEE 1364-2005
Annex B does not (`var`, `global`, `new`, …) *and* the `verilog_2005` profile accepts the same
bytes: a Verilog-2005 test binding such a word as a name is legal 1364-2005 and not SystemVerilog, so
the SV parser's refusal was the standard's. The **edition-operator pass** (`SV-CORPUS-GRAD.19`)
is its mirror on the `verilog_2005` lane: a row keyed `must_accept` whose parse stops ON `++` or
`--` is re-keyed `must_reject` when the `sv_2017` profile accepts the same bytes — IEEE 1364-2005
A.8.6 lists no increment or decrement operator and its for loop takes a `variable_assignment` in
its step, while IEEE 1800-2017 A.8.6 derives `inc_or_dec_operator ::= ++ | --`. The keys that said
otherwise were a tool's testimony: Icarus compiles `i++` under `-g2005` as an extension, and
sv2v's harness checks its "Verilog-2005" goldens with that same `iverilog -g2005`, so `++i`
survives in them. A third reading, the **edition-type pass** (`SV-CORPUS-GRAD.20`), re-keys a `verilog_2005` row
whose stop *line* binds an 1800-only keyword before the stop — `logic [3:0] bus;` in a `.v` file —
again only when the `sv_2017` profile accepts the same bytes, which it could not do with that word
as an identifier. A fourth, the **edition-empty-call pass** (`SV-CORPUS-GRAD.3.65`), is the operator
pass on a different token: a `verilog_2005` row whose parse stops ON the `)` of an empty user tf-call
(`t();`, `x = f();`) is re-keyed `must_reject` when `sv_2017` accepts the bytes — IEEE 1364-2005 A.8.2
and A.6.9 put at least one expression inside a user call's parentheses, while 1800's `list_of_arguments`
may be empty; a system task enable (`$display()`) is legal 1364-2005 and is never a tell. In all four
passes the second condition — the *other* profile accepts the bytes —
is the guard against a grammar hole hiding behind the token: a row that fails it stays exactly where
it was. Spec outranks tool, and the original basis is kept verbatim behind every correction. Where a
suite's key is a *single* tool's acceptance of a shape neither edition derives (a bare `#1` on a
module instance, an empty ordered parameter, a list of path inputs on `=>`, a port declaration in a
port-less module, a pull gate with three terminals), the row is pinned `must_reject` with the two
productions cited and a reproducer/control pair in `stimuli/sv/adjudication_repros/`, so the ruling
is re-checked by parsing on every commit.

⚠️ And an explained label is a statement about the *input*, not a clean bill of health for the
parser: it says this file is not honest parser input. Of the 33 rows above, 29 were stuck exactly at
the macro; the other 4 used one elsewhere in the file and had stopped at an unrelated construct. A
correct relabel still buries those stuck points, so they are re-routed as crafted minimal cases
where the construct — not the vendored file — is the unit.

#### Auditing the explanation itself — the asymmetry that makes it worth doing

That 29-versus-4 split is the whole problem in miniature, and `SV-CORPUS-GRAD.12` asked it of the
entire population: **1 459 rows carried an `explained_svpp_*` label; how many had actually been
checked?** The answer was one class of four rows, ever — and when a previous leaf opened the
neighbouring `explained_timeout` class, all four of *those* turned out to be a parser defect
allocating 12 GB on valid RTL, wearing a resource-limit mask.

The two possible errors are not priced the same. **A wrong `unexplained` verdict costs a wasted
investigation; a wrong `explained` verdict ships a defect**, because the row leaves the burn-down by
construction and nothing looks at it again. Only one of them was being checked.

The label is decided by a whole-file existence test — *does this file contain a `` `include ``, a
macro use, an `` `ifdef ``, or a protected envelope anywhere?* — and is then read as the far
stronger causal claim *this file fails because it needs the preprocessor*. Those are different
statements, and the gap between them is measurable: a genuinely preprocessor-blocked parse must die
**at or after** the first byte the preprocessor can alter, because a preprocessor's output is
byte-identical to its input up to that point.

Over a full census of all 1 459 rows, the two statements **agree 80.2 % of the time, disagree
provably for 26 rows, and are unresolvable by position for the remaining 18 %**. The 26 are parser
findings that had been filed as preprocessor dependencies — among them a file that stops on
`` `default_nettype `` inside a module body, which the preprocessor hands through untouched, and one
that stops on a line-continued string literal 8 000 bytes before the file's first directive.

Two details of that audit are worth carrying to any similar instrument:

- **Not every directive moves a byte.** Expansion substitutes macros, resolves conditionals and
  inlines `` `include ``; it passes `` `timescale ``, `` `default_nettype `` and their neighbours
  straight through. A test that treats all `` ` ``-tokens as the start of the preprocessor's reach
  both misses defects and manufactures them.
- **A failure position names a region, not a token.** The reported furthest position is the deepest
  byte any branch *consumed*, so a parse stopped *on* a directive reports the byte just before the
  whitespace in front of it. The first cut of this audit compared the two directly and reported 504
  misclassified rows — a 34.5 % rate that was entirely a six-byte layout gap. Every row spot-checked
  in it was healthy. Resolving the gap first took the finding from 504 to 26.

The honest form of the resulting number is a floor and a ceiling, not a point: the defect population
is **at least** 26 rows larger than the burn-down claimed, and at most 289 larger. Quoting the
ceiling as a defect count would be the same error as quoting the original figure as settled.

**The label is now decided positionally.** The corpus runner captures the probe's failure position
into a sidecar — it had been discarding the parser's stderr, which is the only reason the question
could not be asked before — and the adjudicator awards an `explained_svpp_*` label only when the
parse stops somewhere expansion can actually reach. The 26 rows returned to the defect burn-down,
which rose from 293 to 319. **A burn-down going *up* is the correct outcome here**: those rows were
always defects and were merely wearing the wrong label, so the number did not get worse — it got
true. The `verilog_2005` lane was measured the same way and came back clean, with zero rows moved.

It has since come down by one, to **318**, and the reason is worth reading beside the paragraph
above because it is the same lesson from the other end. One of those rows —
`sv2v/test/lex/latin1.sv` — was never a parser defect at all: the file is ISO-8859-1, and PGEN's
readers called `std::fs::read_to_string`, which refuses a non-UTF-8 byte stream outright. **The
file was refused; no construct was ever rejected**, and the burn-down counted the refusal as a
grammar gap. Twelve more corpus files (each carrying a single `0xA9` — the `©` in a copyright
comment) were failing the same way without being counted, because their expected verdict was
`chained_only`. `SV-CORPUS-GRAD.12c.1` gave PGEN one shared source-text decoder, and those twelve
now bank a real parse position instead of nothing at all. See
[Embedding and Downstream Integration § Reading source files](embedding-and-downstream-integration.md#reading-source-files--pgensource_text)
for what a host embedding the parser has to do about this.

One design detail is worth stating because getting it wrong would have been invisible. The
whole-file test feeds *two* decisions, not one. On the negative-test path it answers "could this
file's intended syntax error be hidden until after preprocessing?" — a question that really is about
the whole file, and whose row may have no failure position at all, because it can be the row that
wrongly *accepts*. Only the positive-test path became positional; the existence test stayed exactly
as it was for the other caller. A predicate serving two questions must be changed for one of them at
a time.

#### Auditing the EXPECTATION itself — the direction that produces no flag at all

The audit above checks a row's *explanation*. One layer under it sits a question nothing was asking:
**is the expected verdict right?** The manifest's `basis` column is an instrument like any other, and
`CORPUS-KEY-AUDIT` exists because nothing was measuring it.

⛔ **The asymmetry is the whole argument, and it is sharper than the `explained` one.** Residual
burn-down only ever looks at rows already *flagged*. An expectation error in the **accept** direction
produces no flag at all — it produces a `match`, the strongest verdict in the file. Three rows keyed
`must_accept` for text IEEE 1364-2005 cannot derive sat at `match` for an entire campaign and were
found only when the upstream compiler's own words were enumerated instead of grepped for one phrase
(they became bug-ledger `SV-0068`). So the population this lane audits is, by construction, invisible
to the lane that precedes it.

**The mechanical question is contradiction.** A corpus large enough to disagree with itself is an
oracle you already own: group keyed rows by the upstream messages their key reads, and flag any
message class whose rows disagree about `must_accept` versus `must_reject`. The founding case was
found by hand — two files using the **same** operator (`~&` as a binary) carried **opposite**
expectations, and the difference was an `iverilog` command-line flag the key never read.

⭐ **The refinement that matters: a row's deciding evidence is read from the KEY, never from the
PARSER.** The census's first cut attributed *every* message in a golden to the row's single verdict,
which manufactures a disagreement whenever a file was pinned for a reason unrelated to most of what
its golden says — a **100 % false-positive rate**, 2 of 2. The obvious fix, narrowing to the message
the parser's own `furthest_position` lands on, was measured before it was built and rejected twice
over: it does not reach the candidates (one row is pinned at line 3 while its only golden message
sits at line 6), and asking the parser under test to interpret its own answer key is not evidence
about either. The `basis` string already records what the key read:

| provenance | what the basis says | what the row attributes |
|---|---|---|
| clause-cited | names an IEEE clause / Annex A production / an LRM line | **nothing** — the clause decided it, and the spec outranks tool testimony |
| quoted decider | quotes it verbatim, `PARSE-stage refusal ('…')` | only the golden messages containing that fragment |
| whole-golden | a `must_accept` key | every message — the claim *is* that each one is post-parse |

That reading takes the census from 2 contradictions to **0**, and it comes with a second check for
free: a basis quoting evidence its own golden does not contain is a key that contradicts itself.
Such a row is reported *and* keeps the widest attribution, so a broken quote can never silence a row.

⛔ **And the extractor was blind, which is the sharper half.** The census's message regex required a
literal `error:`/`sorry:` tag — but Icarus emits its bare parse refusal untagged
(`./ivltests/br_gh79.v:6: syntax error`). The one class that most directly answers a parse-stage
question was therefore **absent from the vocabulary the founding number was measured over**, along
with `Net data type requires SystemVerilog or -gxtypes.`, the dialect-gate class that had just caught
the key mis-reading a row. Corrected, the vocabulary is 176 classes instead of 168 — and six of the
eleven quoted deciders had been unresolvable purely because of that blindness, i.e. the integrity
check would have reported instrument blindness as key defects.

⚠️ **The result ships with its own power bound, because `0` reads far stronger without one.** A
contradiction needs a class on **both** sides, so the census only ever reaches the intersection:
after attribution the reject side is **4 classes** wide against **124** on the accept side. The row
worth having is `syntax error` — a `must_accept` row whose golden carried the upstream's own bare
parse refusal would be a near-certain key defect, and that question was *unaskable* rather than
answered until the extractor was fixed. It is now asked over all 479 accept rows, and the answer is
zero.

The instrument is `docs/tasks/artifacts/corpus_key_audit/key_contradiction_census.py` (0.24 s over
the whole population); `--self-test` runs five corpus-independent arms that prove the detector goes
RED, and that the clause exclusion — not luck — is what turns it green.

**It is a doctrine, not a tool somebody remembers to run.** `CORPUS-KEY-INTEGRITY`
(`scripts/check_corpus_key_integrity.sh`, 0.31 s, every commit) holds all of it, in two tiers that
need different things present:

- **A1 — instrument alive** (corpus-independent, so it binds even on a clone with no submodules):
  the census's own self-test must run its full arm set with zero failures. It refuses three ways a
  naive check would pass — a *shrunken* arm set, a *zero-arm* run reporting `failed=0`, and an
  *unparsable* summary. That last one matters: a reader that treats what it cannot read as "no
  findings" fails in the passing direction, which is the whole family of defect this layer exists to
  catch. ⭐ A1 exists because the census itself was wrong twice inside one commit; a gate that
  trusted its verdict would have been gating on a broken oracle.
- **A2/A3 — key clean, artifact current**: zero contradictory classes, zero bases quoting evidence
  their golden lacks, a non-empty population (*a clean verdict over zero rows is not a clean key*),
  and the published `census.md` byte-identical to a fresh derivation. A3 is there because
  `SV-CORPUS-DENOMINATOR` was founded on a derived artifact measured stale **one day** after landing.

The vendored corpora are submodules, so a fresh clone reports A2/A3 **NOT EVALUATED — loudly, never
as a pass**, and never as a failure that would block every commit; A1 still binds. That branch is
*exercised* rather than assumed: a self-test arm relocates a copy of the census so its own repo-root
walk lands on no corpus and requires the documented refusal code.

⚠️ Read a green A2 for exactly what it says. It is not *"the key is correct"* — it is *"no two rows
keyed from the same evidence disagree, over a 4-class reject side"*. Widening that side is `.2` and
`.3`'s work, not something a passing gate has already done.

#### The trust bound — how much of the answer key rests on the standard, and how much on a tool

`SV-CORPUS-DENOMINATOR` publishes the defect bar beside its denominator, because a bar without one
is not a claim about the corpus. There is a layer under that, and it went unmeasured for the whole
campaign: **a denominator whose expectations rest on tool testimony is only as good as the tool** —
and the corpus already contains two measured cases where it was not good enough.

Every expectation in the manifests carries a `basis` string naming its evidence, so the question is
mechanical. Over all **10 090** keyed rows:

| provenance | what the basis rests on | rows | share |
|---|---|---|---|
| `clause-cited` | a place in the standard — an Annex A production, a numbered clause, an LRM line | **627** | 6.2 % |
| `tool-testimony` | observed upstream **output** — a golden log, an error-suite key, a compile refusal | **2 287** | 22.7 % |
| `suite-convention` | suite **metadata** — a driver list `type`, a descriptor, a `TYPE: POSITIVE` tag, a fixture role | **7 172** | 71.1 % |
| `UNCLASSIFIED` | matches no rule; printed verbatim in the artifact | **4** | 0.04 % |

⇒ **93.8 % of the SV answer key rests on evidence outside the standard** (94.4 % on the `sv_2017`
lane, 92.1 % on `verilog_2005`). That is the trust bound on the answer key, and it was unpublished
until `CORPUS-KEY-AUDIT.2`.

⛔ **The published defect BAR is a different population, and it carries a different number.** The bar
is the `sv_2017` `divergence:unexplained_*` subset — **274** rows — and a divergence tends to get
*investigated*, which is exactly the event that produces a clause cite. Measured over those 274 rows:
26 clause-cited, 121 tool-testimony, 126 suite-convention, 1 unmatched ⇒ **248 of 274 = 90.5 %** rest
on evidence outside the standard. Use **90.5 %** when speaking about the bar and **93.8 %** when
speaking about the answer key; the bar is the better-evidenced of the two, and quoting the key-wide
share against it overstates the claim.

⚠️ **Read it for what it says.** A `tool-testimony` or `suite-convention` expectation is not wrong —
it is *capable of being wrong in the way already measured twice*: a driver key that never read the
flag deciding the dialect, and a golden read by one phrase out of many. Both classes have now failed
once each, which is why the census sizes them separately rather than lumping them as "not
clause-cited".

⛔ **The classifier was wrong twice before it was right, in both directions, and both corrections are
pinned as self-test arms** — a classifier's own history is the only evidence its current rule is not
the next mistake:

1. **Over-counting, 623 rows.** *"Any basis naming `IEEE 1800-2017` is clause-cited"* swept in every
   Surelog row, whose basis reads *"…parses under **Surelog's** IEEE 1800-2017 grammar"* — an edition
   naming the upstream **tool's** grammar, i.e. the purest tool testimony in the corpus, classified as
   its exact opposite.
2. **Under-counting, 72 rows.** Demanding an `A.n.n` production then missed rows citing a numbered
   clause directly — *"IEEE 1800-2017 22.8 / IEEE 1364-2005 19.2 permit it only OUTSIDE…"*.

The rule is not *does it mention the standard* but ***does it point at a place in it***. It was
settled by **enumerating** what actually follows every edition mention rather than guessing a third
time — 623 `grammar`, 72 a dotted clause number, 63 `clauses`/`Annex`/`production`, and nothing else.
That the partition came out *exhaustive* is what makes the split trustworthy. The same discipline
fixed the residual: the first cut left **4 961 rows (49 %)** unclassified, and the vocabulary was
extended by reading those shapes, **not** by widening a rule until the number fell.

⭐ **The residual is published verbatim, all four rows.** Two of them *are* clause cites in a bare
dotted-number spelling the classifier deliberately does not chase — `.8b.3` and `.13e.2` are
task-leaf ids in the very same strings, so a general rule would classify every pinned row as
clause-cited on its own bookkeeping. So `clause-cited` is a **lower** bound, short by exactly two:
two rows misfiled in the conservative direction is the cheaper error. The other two cite nothing
external at all — the adjudicator's own reading of the file — a third trust profile with too small a
population to name a class for.

`CORPUS-KEY-INTEGRITY` tier A4 holds this artifact current and pins the unmatched residual under a
ceiling. A *rise* is the signal that matters: it means the manifests gained a basis shape nobody
classified, so the published bound silently stopped covering the whole population. Tier A5
(`SV-CORPUS-GRAD.54`) holds the sv_2023 lane's carry-over to the production-parity artifact it reads —
every `IDENTICAL` row carries over, no `re-read is owed` row is `IDENTICAL` — because the adjudicator
reads the artifact that reads the manifest the adjudicator wrote: a new 2017 clause pin needs two passes,
and release `1.0.252`'s answer-key commit stopped after one, publishing three rows as owed beside an
artifact saying identical.

#### The denominator — what fraction of the corpus was asked a question it could answer?

Everything above counts **divergences**. That answers *how many defects do we know about* and is
silent on the question a signoff claim actually rests on: *how much of the corpus was asked a question
it could answer at all?* A 302-row defect bar over a 46 %-adjudicated corpus is not the same claim as
the same bar over a fully adjudicated one, and only the second supports shipping. (302 is the live
figure — the tuple below is the anchor a doctrine re-derives; the 318 in the paragraph above is that
era's number, kept because the story is what makes the point.)

Measured (`stimuli/sv/corpus_verdict_coverage.py`, `SV-CORPUS-GRAD.13`): of 16 336 rows, **46.3 % are
adjudicated**, 15.1 % are **routed** to the `verilog_2005` lane's own manifest — and **38.7 %
(6 321 rows) carry no verdict at all**, overwhelmingly the `deferred:chained_only` class, which is the
most realistic industry RTL in the corpus. ⛔ **Unknown and clean are different words.** A row with no
verdict is not evidence of correctness; it is not evidence of anything.

But 38.7 % is a headline, not a plan, because it fuses three strata of opposite worth (`.13a`):

| stratum | rows | % | what it is worth |
|---|---:|---:|---|
| **one-sided positive**, unit-shaped | 1 826 | 11.2 % | the parse consumed the **whole file** standalone ⇒ no *rejects-valid* defect hides here. Silent on accepts-invalid, and still not a verdict — there is no expectation to compare against |
| ⚠️ **one-sided, fragment-shaped** | 103 | 0.6 % | an `.svh` include payload or a `// verilog_syntax:` excerpt — **not** a legal compilation unit, so accepting it is not testimony *for* the parser; the accept may itself be the over-acceptance |
| ⛔ **dark** | **4 392** | **26.9 %** | the parse failed and the deferral is why nobody looked |

The number to plan against is therefore **4 392**, and reaching it moved **no row** into the
adjudicated bucket — the manifest already recorded what the parser did on every file, and that
observation was simply unused.

> ⭐ **This stratum is where a deferred row's progress shows up, and that is the design, not a
> gap** (`SV-CORPUS-GRAD.13h`, 2026-08-14). When the indirect-LR admission flip landed, twelve
> corpus files went `fail → pass`; six of them are `deferred:chained_only`, so the **defect bar
> cannot see them** — a bar counts *divergences*, a divergence needs an *expectation*, and a
> deferred row has none. The information is not lost: those six left **dark** (4 398 → 4 392),
> which is the fourth element of the live tuple below. ⛔ And two-thirds of that "invisible
> progress" is not progress on the project's own terms — four of the six are `.svh` include
> payloads, i.e. **fragment-shaped**, where an accept *may itself be the over-acceptance*. Of the
> remaining two, the dark-worklist instrument returns the verdict **`PARSES-BARE`** — *"parses with
> NO transformation at all — contradicts the corpus row"* — so what those rows expose is a
> **mislabelled deferral**, owned by `.13c`/`.13d`, not an under-reporting bar.

> ⭐ **Live verdict-coverage tuple — `adjudicated/routed/no-verdict/dark/axis-2-bar` =
> `7734/2943/5659/3633/0`; under the PIPELINE `11588/2943/1805/1097/0`.** (re-derived 2026-12-19, `PGEN-SV-AST-SHAPE-FIDELITY-0017`, release `1.0.256`: the raw reading moves no row between buckets and six out of dark. A row is dark when it has no verdict and fails on its own bytes; a `deferred:no_unit` or `deferred:not_source_text` row never is. Eight OpenTitan rows keyed `chained_must_accept` now pass, each on a type its file brings by an explicit `import pkg::T;` (IEEE 1800-2017 §26.3, `SV-PARSE-STRICT.5`); a ninth, `hw/ip_templates/clkmgr/rtl/clkmgr_meas_chk.sv`, is `deferred:no_unit` and was never dark. Two rows now fail: `Surelog/tests/LowMemPkg/dut.sv`, whose `my_logic a;` names a type from an include the raw lane does not expand (a line read as an interface port before, `SV-0144`; under the pipeline it still passes), and `ispras-sv-tests/ieee-1800-2012/23/23.02.02.03_01.sv`, whose `module mh4(var x);` sits in the test's own negative region (§23.2.2.3). Dark 3639 → 3633. `t_var_tieout.v` stays adjudicated: Verilator expects it to compile, footnote 2 of Syntax 23-4 forbids its `output wire out1 = 1'b1`, and it is keyed `must_reject` (`SV-PARSE-STRICT.10`). Under the pipeline, one row: `verilator/test_regress/t/t_var_types.v` was refused at `if (1'b1 ? … : …)`, a conditional as the condition of `if` that the grammar lacked (`SV-0153`), and explained as a vendor branch; it now parses, adjudicated 11587 → 11588, no-verdict 1806 → 1805, dark unmoved. The bar unmoved; before that re-derived 2026-12-17, `PGEN-REGEX-PCRE2-0103`, svpp release `1.0.29`: one row moves, `verilator/test_regress/t/t_preproc_undefineall.v`, under all three editions of the pipeline. `` `undefineall `` now undefines the macros of the source (IEEE 1800-2017 §22.5.3, ledger `SVPP-0078`), so the test no longer reaches its own `` `error `` line, and the file parses as Verilator expects. Under the pipeline: adjudicated 11586 → 11587, no-verdict 1807 → 1806, dark 1098 → 1097; the raw tuple and the bar unmoved; before that re-derived 2026-11-11, `PGEN-SV-CORPUS-GRAD-0502`, the answer key's rows that the reader switch re-read: two rows move the tuples, each now keyed must-reject in every edition by the `` `pragma `` syntax (Syntax 22-8). `verilator/test_regress/t/t_lint_pragma_protected_bad.v` has a bare `` `pragma `` on its line 96, which the test's own golden calls an error; `Surelog/tests/PragmaProtect/top.sv` puts two pragma expressions side by side with no comma on its line 87. The preprocessor already refused both files; with the key's expectation each refusal is a verdict. Under the pipeline: adjudicated 11584 → 11586, no-verdict 1809 → 1807, dark 1100 → 1098. The raw tuple moves by the Surelog row alone, which the key had deferred to its unit: adjudicated 7733 → 7734, no-verdict 5660 → 5659, dark 3640 → 3639. The bar unmoved; before that re-derived 2026-11-11, `PGEN-SVPP-EXPANSION-0075`, the pipeline's default directive reader moved to the preprocessor grammar's own parser: one row, `verilator/test_regress/t/t_pp_defnettype_bad.v`, a row the key expects rejected and both readers refuse. The old reader stopped on a name it could not expand, which is no verdict; the new one refuses the line `` `default_nettype bad_none_such `` by §22.8, the rejection the key expects. Adjudicated 11583 → 11584, no-verdict 1810 → 1809, dark 1101 → 1100; the raw tuple and the bar unmoved; before that re-derived 2026-10-27, `PGEN-ENGINE-UNIVERSAL-SERVICES-0198`: the preprocess→parse lane re-read on the `.121` emission with its pinned debug probe rebuilt — the three stage movers `SVPP-EXPANSION.5`(ab) and `.5`(ac)/(ad) had predicted, `t_timing_split.v`, `macro_args_empty.sv` and `macro_arg_escape.sv` `pass` → `pp_fail`, move the pipeline reading by two rows out of ADJUDICATED (11585 → 11583), two into NO VERDICT (1808 → 1810) and three into DARK (1098 → 1101), the raw tuple unchanged; before that re-derived by `SV-CORPUS-GRAD.59`, 2026-10-17, no release — the sixth permanent class `deferred:no_unit`, 205 OpenTitan rows no unit compiles: under the pipeline adjudicated 11662 → 11585 (77 template copies the convention had credited), no-verdict 1731 → 1808, dark 1226 → 1098; the raw tuple's dark 3812 → 3640 (the 172 no-unit rows that fail standalone, never dark), its adjudicated and no-verdict unmoved; the bar unmoved; before that re-derived by `SV-CORPUS-GRAD.60`, 2026-10-17, no release — an edition contrast keyed on both lanes, six OpenTitan package rows `must_reject` on sv_2017 by the clause: adjudicated 11656 → 11662, no-verdict 1737 → 1731, dark 1232 → 1226; the raw tuple unmoved; the bar unmoved; before that re-derived by `SV-CORPUS-GRAD.57c`, 2026-10-17, no release — the store-gate explanation widened to a demanded name declared only OUTSIDE the row's unit (Surelog: another test's directory): three `chained:rejects_own_file` rows → `chained:explained_store_gate`, adjudicated 11653 → 11656, no-verdict 1740 → 1737, dark 1235 → 1232; the raw tuple and the bar unmoved; before that re-derived by `SVPP-EXPANSION.4c.6`, 2026-10-17, no release — the include fragments read as their includers compile them, 2,292 files under the chain of their includers' prefixes: 143 rows moved on every reading, all fragments, all upward (138 `pp_fail → fail`, 5 `pp_fail → pass`): adjudicated 11651 → 11653, no-verdict 1742 → 1740, dark 1237 → 1235; the raw tuple and the bar unmoved; before that re-derived by `SV-CORPUS-GRAD.57b`, 2026-10-17, no release — the `.13w` store-gate explanation read under the pipeline, three `chained:rejects_own_file` rows → `chained:explained_store_gate`: adjudicated 11648 → 11651, no-verdict 1745 → 1742, dark 1240 → 1237, the raw tuple and the bar unmoved; before that re-derived by `SVPP-EXPANSION.4c.5`, 2026-10-17, no release — the verilator drivers' `-f` / `-F` option files read and every listed member of a unit given its predecessors: two rows moved on every reading, both pre-registered (`t_hier_block_import_subB.v` `pp_fail → pass`, `_subsub.v` `pp_fail → fail` on a declaration barrier in its included `.vh`): adjudicated 11647 → 11648, no-verdict 1746 → 1745, dark 1241 → 1240; the raw tuple and the bar unmoved; before that re-derived by `SV-CORPUS-GRAD.58a`, 2026-10-17, no release — three verilator rows pinned `must_reject` with the clause and a reproducer, the UVM library's `#setting.offset;` twice and a port named `do` in a `+1364-2005ext+v` file: the three rows adjudicated under the pipeline (11644 → 11647, no-verdict 1749 → 1746, dark 1244 → 1241) and the `t_langext_order_sub.v` row in the raw reading too (7732 → 7733, 5661 → 5660, 3813 → 3812), the bar 0; before that re-derived by `SVPP-EXPANSION.4c.3`, 2026-10-17, no release — OpenTitan's per-IP build defines derived from the IP's own `*_sim_cfg.hjson` and applied only where every build agrees (679 rows, 327 files, 4 directories; the 23 names 13 directories' builds disagree on reported per build, never applied — 0 of the 145 refused rows defined): no row moved under any of the three readings, the tuple under the pipeline unmoved, the raw tuple and the bar unmoved; before that re-derived by `SV-CORPUS-GRAD.58`, 2026-10-17, no release — a verilator companion is keyed by the test that compiles it: named by its driver's flag list or `-f` command file, `include`d, or instantiated by name under the suite's own `+incdir+t -y t` (`test_regress/driver.py:771`) — 68 rows `chained_must_accept`, adjudicated +59 / no-verdict −59 under the pipeline, the raw tuple and the bar unmoved; before that re-derived by `SV-CORPUS-GRAD.57a`, 2026-10-17, no release — three Surelog rows the `.57` unit key expected valid and the standard does not derive (`~&` / `~|` used as binary operators, twice; a modport inside a generate block) pinned `must_reject` with the clause and a reproducer each: raw match +2 / no-verdict −2 / dark −2, under the pipeline adjudicated +3 / no-verdict −3 / dark −3, the bar 0 on every lane; before that re-derived by `SV-CORPUS-GRAD.57`, 2026-10-17, no release — the must-accept behind a chained accept moved into the KEY (`expected = chained_must_accept`): 90 Surelog multi-source-unit rows keyed from their units' completed golden logs and the design corpora's convention made explicit in the same column, adjudicated +79 and no-verdict −79 under the pipeline, the raw tuple and the bar unmoved on every lane; before that re-derived by `SV-CORPUS-GRAD.50`, 2026-10-16, release `1.0.253` — the instance's `#()` and the packed-dimension list split by edition: ten verilog_2005-lane rows `pass → fail` and re-keyed `must_reject` by the clause, which this sv_2017 tuple does not count; before that moved by `SV-CORPUS-GRAD.52`, 2026-10-09, no release — the 48 ivtest rows no list names, judged by the vendored compiler's own run and by the clause where the tool is lenient: adjudicated +46 and no-verdict −46 on BOTH readings, the bar 0 on every lane; before that re-derived UNCHANGED by `SV-CORPUS-GRAD.48`, 2026-10-09, release `1.0.252` — the parameter port list split by edition: the three `parameter_omit*.v` rows on the verilog_2005 lane `→ match` and that lane's bar 3 → 0, which this sv_2017 tuple does not count; nothing else moved on any lane; last moved by `SV-CORPUS-GRAD.13e.14`, 2026-10-08, no release — the forty-one stage-unresolved CE rows the other ivtest lists key without a golden, judged by the vendored iverilog's own message on each (recorded verbatim): 36 match, 1 explained, 1 the preprocessor lane's, and THREE `parameter_omit*.v` rows pinned must_reject by IEEE 1364-2005 A.1.3 that PGEN ACCEPTS under `verilog_2005` — an over-acceptance watched by three `accepts_invalid` reproducers and owned by `SV-CORPUS-GRAD.48`, the verilog_2005 bar 0 → 3; the sv_2017 lane's one such row → match; before it by `SV-CORPUS-GRAD.13e.13`, 2026-10-08, no release — the answer key reads every ivtest list the vendored runners read, not two of eleven: 548 of the 596 `no_sv_key` rows gain a key (337 routed to the verilog_2005 lane, 196 adjudicated on this one, 8 NI, 4 `` `include `` fragments, 2 explained, 1 stage-unresolved), the 14 that surfaced as unexplained pinned must_reject on Icarus-only text with their clauses and reproducers, the bar 0 on all three lanes — adjudicated 7 485 → 7 683, routed 2 606 → 2 943, no-verdict 6 245 → 5 710, dark 3 864 → 3 821; under the pipeline 11 259 → 11 456 / 2 471 → 1 937; before it by `SVPP-EXPANSION.6c.4`, 2026-10-06, no release — verilator's and sv2v's svpp-owned rows judged by their suites' own conventions: +27 adjudicated; before it by `SVPP-EXPANSION.6f`, 2026-10-06 — the stage refuses a backtick that survives expansion: 366 rows into pp_fail, 45 of them false passes over unresolved text, adjudicated −38 — the honest direction; before it by `SVPP-EXPANSION.5`(s)–(v), 2026-10-06 — the two over-acceptances `.6c.3` found are refused at the expansion stage, the bar under the pipeline back to 0; before it by `SVPP-EXPANSION.6c.3`, 2026-10-06 — the preprocessor lane judges the sv-tests `:type: preprocessing` rows the raw key deferred to it by design, by their own header: 86 corroborated, 4 refused as expected, 2 rejected as expected, and TWO the pipeline ACCEPTS against a `:should_fail_because:` — the bar under the pipeline reads 2 until `.5`(s)/(t) land; before it by `SVPP-EXPANSION.6d.8`, 2026-10-06 — VeeR's configuration header as a unit predecessor: three rows reach the parser's acceptance; before it by `SVPP-EXPANSION.4d`, 2026-10-06 — the context derivation: two HardFloat and two iverilog rows whose header the tree holds are preprocessed, and one friscv testbench now reaches the parser; before it by `SVPP-EXPANSION.5`(q), 2026-10-06 — the preprocessor: include nesting bounded by depth rather than by a file's reappearance, and an escaped identifier accepted as a macro name; three rows `pp_fail` → `pass` under each reading (sv2v `file_line.sv`, `include_self.sv`, iverilog `escaped_macro_name.v`), two of them keyed and now `corroborated` — adjudicated 11 169 → 11 171, no-verdict 2 561 → 2 559, dark 1 274 → 1 272; by `SVPP-EXPANSION.5`(n), 2026-10-05, no release — the preprocessor: a `` `line `` directive whose parameters are macro usages is expanded first and then consumed, as IEEE 1800-2023 §22.2 says in a sentence (*"Macro expansion shall occur within a compiler directive"*); ONE row, sv2v `test/lex/line.sv`, `fail` → `pass` under the pipeline and none the other way, its re-adjudication `hollow` → `corroborated` — adjudicated 11 168 → 11 169, no-verdict 2 562 → 2 561, dark 1 275 → 1 274; by `SVPP-EXPANSION.5`(m), 2026-10-02, no release — the preprocessor: an `` `include `` followed by a macro is expanded first, as IEEE 1800-2017 §22.5.1 says in a sentence; six rows left `pp_fail` under the pipeline (three pass, three reach the parser), none of them in an adjudicated class, so the adjudicated count is unmoved and dark falls by one, 1 276 → 1 275; by `SVPP-EXPANSION.6d.7`, 2026-10-02, no release — a context row: OpenTitan's `cip_macros.svh` as a fourth suite-wide unit predecessor, the macro header `cip_base_pkg.sv` includes inside the package every CIP env imports; 38 OpenTitan DV rows `fail` → `pass` under the pipeline and none the other way, one more package (`csrng_env_pkg`) and 15 more members adjudicated — 53 rows in all (11 115 → 11 168; dark under the pipeline 1 329 → 1 276); by `SVPP-EXPANSION.5`(l), 2026-10-02, no release — the preprocessor: a `//` line comment written inside a macro actual argument is no longer substituted into the expansion, where it had commented out the call's tail — four OpenTitan rows `fail` → `pass` under the pipeline (`spi_agent_pkg.sv`, `alert_esc_agent_pkg.sv`, both tops' `otp_ctrl.sv`) and nothing on the raw lanes, 46 more rows adjudicated (11 069 → 11 115; dark under the pipeline 1 375 → 1 329); by `SV-CORPUS-GRAD.39`, 2026-10-02, release `1.0.248`: a `local::`-qualified method receiver — `q.size() == local::q.size()` inside `randomize() with { … }` — lets OpenTitan's `i2c_agent_pkg.sv` parse, one package `fail` → `pass` under the pipeline and nothing on the raw lanes, its members adjudicating 16 more rows (11 053 → 11 069; dark under the pipeline 1 391 → 1 375); by `SVPP-EXPANSION.6d.6`, 2026-10-02, no release — the derived context again: the three macro headers OpenTitan's dvsim flow compiles before every DV file (`uvm_macros.svh`, `dv_macros.svh`, `prim_assert.sv`) as the suite's unit predecessors, so the `` `uvm_object_utils `` / `` `DV_CHECK_* `` / `` `ASSERT_I `` calls the packages never include themselves expand — 195 OpenTitan rows `fail` → `pass` under the pipeline and nothing on the raw lanes, 483 more rows adjudicated (10 570 → 11 053; dark under the pipeline 1 874 → 1 391); by `SVPP-EXPANSION.6d.4`, 2026-10-02, no release — the derived context: OpenTitan's build-wide `UVM` symbol as a hand-curated suite define, which lets `dv_utils_pkg.sv` include `uvm_macros.svh` — ten OpenTitan DV packages `fail` → `pass` under the pipeline and nothing on the raw lanes, their members read through the unit adjudicating 131 more rows (10 439 → 10 570; dark under the pipeline 2 005 → 1 874); by `SV-CORPUS-GRAD.37`, 2026-10-01, release `1.0.247`: UVM's `const local … = new(…)` arm lets `uvm_pkg.sv` parse again — five UVM units `fail` → `pass` under the pipeline and nothing on the raw lanes — and the unit-membership reading then adjudicated 143 more rows (10 296 → 10 439; dark under the pipeline 2 150 → 2 005); by `SV-CORPUS-GRAD.31`, 2026-09-23, release `1.0.243`: the class-scope wildcard escape — the UVM `uvm_config_db#(T)::set(…)` idiom — took six dark rows to `pass` on the raw lanes (dark 3 870 → 3 864) and 105 files to `pass` under the pipeline, whose unit-membership reading then adjudicated 894 more rows (9 402 → 10 296; dark under the pipeline 3 045 → 2 150); by `SV-CORPUS-GRAD.28`, 2026-09-22, release `1.0.240`: the parameterized-class-type escape adjudicated 137 more rows under the pipeline — the `uvm_object_utils` expansion; by `SV-CORPUS-GRAD.27`, release `1.0.239`: the wildcard type escape emptied the axis-2 bar and adjudicated 126 more; the paragraph below is `SV-CORPUS-GRAD.18`'s, 2026-09-15,
> `PGEN-SV-CORPUS-GRAD-0396`, no release / schema bump — INSTRUMENT + ANSWER-KEY tier, ZERO grammar, Rust and
> generated bytes: the answer key gains its FIFTH explained-by-preprocessing class, `explained_svpp_keywords_region` —
> the parse stops **on the very word** a `` `begin_keywords `` region unreserves under the lane's profile (IEEE
> 1800-2017 §22.14), which the expansion stage has rendered as an escaped identifier since `SVPP-EXPANSION.8` and the raw
> lane, which does not preprocess, cannot see. Four `sv_2017` rows the pipeline lane had been PARSING since 2026-09-14 —
> Surelog `1364_2005/dut.v` (`reg bit, …` under `"1364-2005"`), ispras `22.14.01_01.sv` and sv-tests `5.6.4--…begin-keywords.sv`
> (`reg [63:0] logic;` under `"1364-2001"`), sv2v `lex/begin_keywords.sv` (`integer automatic` under `"1364-1995"`) — had
> stayed on BOTH bars only because the raw key had no class for them, so the re-adjudication never re-read them; each now
> reads `corroborated` (parsed, under expansion). The clause's own NEGATIVE example, ispras `22.14.01_04.sv` (`interface
> if2; endinterface` under `"1364-2005"`, pinned `must_reject`), is ACCEPTED by the raw lane because it reads an 1800
> interface, so the same `.13s` mirror the macro/conditional arms use routes it to the svpp lane (`deferred:svpp_owned`,
> ceiling 244 → 245) and the pipeline cashes the pin (`must_reject:match_under_expansion`). ⛔ The tell is TOKEN-EXACT, never
> a window: a region can span a whole file (69 corpus rows sit under one `"1364-2005"`), and the word sets are the
> engine's own, derived from the three in-repo standards by `check_sv_keyword_versions.py` — profile-relative, so a
> `"1364-2005"` region unreserves 124 words under `sv_2017` and none under `verilog_2005`. ⭐ ONE PIN CORRECTED on the
> `verilog_2005` lane: iverilog `pr1758122.v` had been pinned `must_reject` (`.13c.2k`) on *"`instance` is a keyword in
> 1364-2005 Annex B"* — read without the file's own line 1, `` `begin_keywords "1364-2001-noconfig" ``, under which
> §22.14.4 / IEEE 1364-2005 §19.11 exclude `instance` from the reserved list, and iverilog itself runs the file as
> `normal,-g2001-noconfig` with a gold; it is `must_accept` and `explained_svpp_keywords_region` now, as is ispras
> `test_19_11_00_1.v` (`wire [63:0] uwire;` under `"1364-2001"`), so the `verilog_2005` bar reads 43 → 42. Raw
> `sv_2017`: adjudicated 7 486 → 7 485 (the demoted NEGATIVE example), no-verdict 6 244 → 6 245, dark unmoved, the bar
> **6 → 1**; under the pipeline the bar **5 → 1**, every other element unmoved; ZERO parse verdicts moved on 35 278 rows
> across the three lanes (each re-run on the release probe at HEAD, `results` and `positions` byte-identical), the
> movers exactly the pre-registered class (every one carries a region; 5 + 5 + 2 rows), `expected` moved on exactly one
> row per lane. What remains on both bars is verilator `t_uvm_hello.v` — the director's `.5`(d) ruling. Previously
> `SVPP-EXPANSION.5`(j), 2026-09-15,
> `PGEN-SVPP-EXPANSION-0026`, no release / schema bump — ENGINE tier, `rust/src/sv_preprocessor.rs` only: the `` `" `` string
> region rendered by ONE renderer in the rescan for both macro paths — an embedded usage expanded, an object macro's region
> rendered at all, `` `\`" `` a quote, a rendered literal ONE line (§5.9) — moved FOUR OpenTitan rows `fail → pass` under the
> pipeline (`otbn_ssctrl_if.sv`, whose `` `define SSCTRL_PATH `"`SSCTRL_HPATH`" `` reached the parser with its markers on;
> `prim_onehot_check_if.sv`, `prim_sparse_fsm_flop_if.sv`, `dma_sys_tl_if.sv`, whose stringified conditions had been emitted
> as multi-line literals) and two no-verdict rows the other way (a paste in a SOURCE line now kept for the parser
> consistently, a preprocessor test whose output is three bare strings): adjudicated 9 136 → 9 140, no-verdict 4 594 → 4 590,
> dark 3 313 → 3 310, the bar unmoved at 5, the raw tuple untouched; the whole corpus — 16 388 expansions — diffed between the
> two binaries, 46 moved, every one a rendering. Previously `SVPP-EXPANSION.5`(i), 2026-09-15,
> `PGEN-SVPP-EXPANSION-0025`, no release / schema bump — ENGINE tier, `rust/src/sv_preprocessor.rs` only: the order around a
> ``` `` ``` paste — a macro usage that is a paste operand is expanded before the join and an undefined usage joined by a paste
> is looked up as the WHOLE constructed name, in place — moved sv2v `test/lex/macro_macro.sv` from `refuted:preprocessor_item`
> to `corroborated` under the pipeline (`$display(1_MAGIC , 2_MAGIC)` → `$display(3 , 4)`, sv2v's own reference and
> Verilator 5.050's reading), so adjudicated 9 135 → 9 136, no-verdict 4 595 → 4 594, dark 3 314 → 3 313, the bar unmoved at
> 5 and the raw tuple untouched; the whole lane re-run twice (the first run carried one 60 s timeout on a 1.3 MB register file
> whose expansion is byte-identical before and after — a load artefact, gone on an idle host), exactly one row moved.
> Previously `SV-CORPUS-GRAD.17`, 2026-09-15, `PGEN-SV-CORPUS-GRAD-0395`, no release / schema bump — INSTRUMENT tier, ZERO grammar, generated-parser and ANSWER-KEY bytes: the two remaining use-before-declaration bar rows were routed one commit earlier as *"a 6.4 / 6.18 reading the tools tolerate, an ANSWER-KEY question … not a grammar one"*, and run before ruled BOTH are `.13w` store-gate-explainer REACH defects — the parser's refusals are the sound SV-PARSE-STRICT.2 boundary and both are PROVEN by parsing today's bytes, with every `must_accept` expectation left untouched. **(a)** the explainer's soundness condition 2 asked whether the FILE contains an unresolved wildcard import, where IEEE 1800-2017 §26.3 is positional — *"An identifier is potentially locally visible at some point within a scope if there is a wildcard import of a package **before that point** within the current scope"* — so verible `reversed_definition.sv`, refused at line 17 with route 1b's proof already published in the tracked memo, was being held in the bar by one `import pkg2::*;` at line 82, sixty-five lines BELOW the refusal and inside a different module; the condition now takes an ANCHOR (the deepest use the search proved refused) and with no anchor behaves exactly as it shipped. **(b)** Surelog `HierBitSlice/dut.sv` needs a name the file declares only AFTER its use (`scalar_t`, used at line 9, typedef'd at line 50), which route 1 skips by construction and route 1b can only reach by a rename that costs one round per pre-declaration use and builds a `__pgen_decl__pgen_decl…` chain — measured seven levels deep on a live sv_2023 row; since the parser does not refuse a REDECLARATION, route **1c** is `drive` with that one subtraction removed, and it converges at round **15**, one past the shared `MAX_ROUNDS` of 14 that had been reporting the row as a residual. ⭐ Surelog's own golden log — the artifact the row's key cites as testimony that the file parses — lints `Unsupported typespec, scalar_t` at lines 9 and 35, the only two uses before the declaration, and at none of the fourteen after. The raw bar falls **8 → 6** and the pipeline bar **7 → 5** with ZERO parse verdicts moved.) (`ENGINE-UNIVERSAL-SERVICES.107` + `SV-CORPUS-GRAD.3.62`, 2026-09-15, `PGEN-ENGINE-UNIVERSAL-SERVICES-0023`, no release / schema bump — an ENGINE change with ZERO grammar bytes: an UNTERMINATED block comment is no longer layout (IEEE 1800-2017 §5.4), so the built-in skipper REWINDS to the `/*` instead of keeping the bytes consumed. Exactly the **three** pre-registered SV files that end inside a comment move `pass → fail` on both SV profiles — sv2v `block_comment_eof.sv` (the bar's accepts-invalid row, now `match`) and verilator `t_preproc_cmtend_bad.v` / `t_preproc_eof1_bad.v`, whose own goldens read *"EOF in '/* ... */' block comment"* — so the raw lanes read `sv_2017 9 847 → 9 844`, `sv_2023 9 872 → 9 869`, `verilog_2005` unchanged, `dark 4 037 → 4 039` (the two verilator rows leave the passing set inside their deferral) and the **raw bar 9 → 8**, the pipeline bar **8 → 7**; the AST identity sweeps read `ast_moved=0` on all three profiles against a parser built from the previous commit, and parse cost is exactly flat. ⭐ The fix is MONOTONE — the skipper consumes strictly less — so a verdict can only move accept → reject and a file whose verdict is unchanged provably never reached the changed code.) (`SVPP-EXPANSION.8`, 2026-09-14, `PGEN-SVPP-EXPANSION-0022`, no release / schema bump — ZERO grammar and ZERO generated-parser bytes: the preprocess stage applies IEEE 1800-2017 §22.14, rendering every token the parse profile reserves and a `` `begin_keywords `` region's version does not as an ESCAPED identifier (§5.6.2); the raw lanes are byte-inert BY CONSTRUCTION — the render runs only under `--preprocess` — and under the pipeline exactly **68** rows move, **every one of them a file carrying a §22.14 directive**: 67 `fail → pass` (iverilog 62, ispras 2, Surelog 1, sv-tests 1, sv2v 1; `pass 12 136 → 12 202`) and **1 `pass → fail`** — ispras `22.14.01_04.sv`, §22.14.1's own NEGATIVE example, so `must_reject:accepts_invalid 2 → 1` and the pipeline bar `9 → 8`; the adjudicated tuple is unchanged because the 62 iverilog rows are `deferred:v2005_profile_lane`. The per-version tables are the LRM's own Tables 22-1…22-6 + §22.14.4, DERIVED from three in-repo standards and gate-held by the new doctrine `SV-KEYWORD-VERSIONS` (registry **40 → 41**).) (`SV-CORPUS-GRAD.3.60` + `.3.61`, 2026-09-14, `PGEN-SV-CORPUS-GRAD-0393`, release `1.0.230`, ledger `SV-0103`–`SV-0106`, schema `32 → 33`: a name shadowing a `$unit` typedef as a net, a function, an ANSI or non-ANSI port, a tf port and a parameter port typed after a comma — a data type in a declaration is followed by its declarator (IEEE 1800-2017 3.13, the compilation-unit scope and the module are different name spaces); the raw tuple unchanged (the five iverilog `sv_type_identifier_*.v` rows sit behind a multi-line `` `define ``, the raw lane never reaches them), under the pipeline exactly those 5 rows `fail → pass` and the bar `14 → 9` (`corroborated 1 218 → 1 223`); and `.3.61`'s four AST bindings a lookahead had shifted corrected on 196 / 204 accepted trees — no verdict moved. Earlier — `SV-CORPUS-GRAD.3.59`, 2026-09-10, `PGEN-SV-CORPUS-GRAD-0392`, release `1.0.229`, ledger `SV-0102`: `$` as an index operand of a chain's select and the relative tolerance range `[A +%- B]` on sv_2023; verilator `t_stream_unpack.v` pinned `must_reject` (A.8.1 slice_size — the raw lane demotes it, `adjudicated 7 487 → 7 486`, the `svpp_owned` ceiling `243 → 244`); the raw lanes byte-inert by construction, under the pipeline 1 row `fail → pass` (`t_dynarray_multid.v`) and the bar `16 → 14` (one row corroborated, one pinned). Earlier — `SV-CORPUS-GRAD.3.58`, 2026-09-09, `PGEN-SV-CORPUS-GRAD-0391`, release `1.0.228`, ledger `SV-0101`: the implicit event expression with white space inside its parentheses (`@( * )`) on the sv_2017 / verilog_2005 rule — the raw lanes byte-inert by construction (the form sits behind macros; the raw tuple unmoved), under the pipeline 9 rows `fail → pass` (sv2v `sense_star.sv`, eight OpenTitan `*_pgd.sv`: `adjudicated 9 127 → 9 135`, `no-verdict 4 603 → 4 595`, `dark 3 320 → 3 312`), the pipeline bar `17 → 16`. Earlier — `SV-CORPUS-GRAD.12b.1`, 2026-09-09, `PGEN-SV-CORPUS-GRAD-0390`: the 21 parser questions the pipeline routed, re-read at the probe's furthest TOKEN — eleven are the standard's own refusals, pinned `must_reject` with a reproducer/control each on both profiles; the raw lane demotes them by design (`adjudicated 7 498 → 7 487`, `no-verdict 6 232 → 6 243`, `dark 4 025 → 4 036`, the `svpp_owned` ceiling `232 → 243`), the pipeline cashes them and its bar falls `30 → 17` (`adjudicated 9 129 → 9 127`: two rows re-routed to the preprocessor and to a driver-define tie); eight parser questions remain in four families. Earlier — `SVPP-EXPANSION.6d.1`, 2026-09-09, `PGEN-SVPP-EXPANSION-0019`: the LIBRARY PASS — the design suites' packages parsed in dependency order, each exporting its facts for the packages that import it, then every row parsed with `--lib-in` of the result: 425 rows `fail → pass` under the pipeline and 0 the other way, no key change (`adjudicated 8 704 → 9 129`, `no-verdict 5 026 → 4 601`, `dark 3 743 → 3 318`; the raw tuple unmoved). Earlier — `SVPP-EXPANSION.4c.2`, 2026-09-09, `PGEN-SVPP-EXPANSION-0018`: the lane runs every file after the unit predecessors its OWN harness compiles first (`stimuli/sv/pipeline_context_units.tsv`, derived from verilator flag lists, slang `.f` files, sv2v `run.sh`); three rows `fail → pass` under the pipeline, no key change (`adjudicated 8 701 → 8 704`, `no-verdict 5 029 → 5 026`, `dark 3 746 → 3 743`; the raw tuple unmoved). Earlier — `SVPP-EXPANSION.4c.1`, 2026-09-09, `PGEN-SVPP-EXPANSION-0017`: the lane runs every file under the defines its OWN driver passes (`stimuli/sv/pipeline_context_defines.tsv`, derived), and three verilator rows the define reaches reject on text no edition derives — pinned `must_reject` with a reproducer/control each; the raw lane demotes them by design (`adjudicated 7 501 → 7 498`, `no-verdict 6 229 → 6 232`, `dark 4 022 → 4 025`, the `svpp_owned` ceiling `229 → 232`), the pipeline cashes them (`adjudicated 8 698 → 8 701`, `no-verdict 5 032 → 5 029`, `dark 3 750 → 3 746`); the bar unchanged at 9 / 30. Earlier — `SVPP-EXPANSION.6c.2`, 2026-09-09, `PGEN-SVPP-EXPANSION-0016`: the 28 key-question rows of the disposition table PINNED `must_reject` with the clause and a reproducer/control measurement each — the raw lane demotes them by design (`adjudicated 7 529 → 7 501`, `no-verdict 6 201 → 6 229`, `dark 3 994 → 4 022`; the `svpp_owned` ceiling `207 → 229`) and the pipeline cashes them (`adjudicated 8 669 → 8 698`); the bar 9 raw / 30 under the pipeline unchanged. Before it, `SVPP-EXPANSION.6c.1`, `PGEN-SVPP-EXPANSION-0015`: the same rows re-read through preprocess→parse — 1 213 explained-away must-accept rows CORROBORATED, 1 271 design-corpus files accepted under their derived context (must-accept by the suite convention), 404 must-reject rows rejected where the raw lane never reached the construct; `adjudicated 7 529 → 8 669`, `no-verdict 6 201 → 5 061`, `dark 3 994 → 3 779`, and the bar `9 → 30`: 21 must-accept rows still refused in their own text once preprocessed, each with the clause, routed to `SV-CORPUS-GRAD` as defect candidates — the raw tuple is unchanged and stays first.) (`SVPP-EXPANSION.6b.1`, 2026-09-09, `PGEN-SVPP-EXPANSION-0010`: 34 verilator rows PINNED `must_reject` — a typedef reaching a type through two or more hierarchical steps, a type named through an interface instance in a type assignment, an enum with a range but no base type — that the RAW lane cannot cash because its parse stops on a macro use above the construct, so `adjudicated 7 563 → 7 529` and `no-verdict 6 167 → 6 201` (`deferred:svpp_owned`, its ceiling raised 173 → 207 with the argument); the bar unchanged at 9. The pipeline reaches every one of them and each rejects at the pinned line on both SV profiles — `must_reject:match_under_expansion` in `stimuli/sv/characterization/pipeline_readjudication.md` (the page the pipeline lane writes), the verdict the raw tuple cannot yet carry. Before it, `SV-CORPUS-GRAD.3.56`, 2026-09-09, `PGEN-SV-CORPUS-GRAD-0386`, release `1.0.227`, ledger `SV-0100`: the bar `23 → 9` — twelve rows re-keyed `must_reject` by production (bare begin/end blocks at module and generate level, A.1.4 `docs/systemverilog/2017/md/section-41-data-read-api.md:327-330` / A.4.2 `:1911-1915`; a statement as a generate item; a bare brace pair in a covergroup, A.2.11 `:1502-1506`; a backslash-newline in a UDP table row, A.5.4 `:1975-1981`; free text between pragma comments; a pipe-filter placeholder; `` `default_nettype `` inside a module, §22.8 `docs/systemverilog/2017/md/section-22-compiler-directives.md:672`), and TWO lexical defects repaired in the terminals — an opaque directive line continues over backslash-newline (§22.5.1 `docs/systemverilog/2017/md/section-22-compiler-directives.md:171-174`) and a based literal's tokens may be separated by any white space or comment (§5.7.1), and (exposed by that widening) a time literal’s magnitude restricted to `unsigned_number`/`real_number` per A.8.7 (a based-literal over-acceptance dropped, 0 corpus rows, value node byte-identical) — with `ast_moved=3` on each SV lane (the three accepted files whose multi-line define bodies fold into the directive text, pre-registered) and the verdict movers 76 corpus files `fail → pass` on each SV lane (macro-heavy headers and number-whitespace tests across opentitan, black-parrot, friscv, sv2v, Surelog, verilator) and 3 on `verilog_2005` (sv2v `default_nettype.v`, `pattern_revised.v`, `typename_deep.v`), 0 the other way; the three AST movers are the already-accepted define files friscv `friscv_h.sv`, sv-tests `preproc_test_8.sv`, uvm-core `uvm_sequence_defines.svh`; `adjudicated` 7 564 → 7 563 and the burn-down `4 025 → 3 960` as the newly-parsing files left it.) (`SV-CORPUS-GRAD.3.55`, 2026-09-08, `PGEN-SV-CORPUS-GRAD-0385`, release `1.0.226`, ledger `SV-0099`: the bar `31 → 23` — six rows re-keyed `must_reject` by production (A.2.1.2 non-ANSI port lists carry no initializer or default, `docs/systemverilog/2017/md/section-41-data-read-api.md:762-766`, `:756-760`, `:975-978`; A.1.4 a modport is no generate item, `:437-441`; A.4.2 a generate region holds generate items, `:1853-1855`, `:1911-1915`; A.1.2 a header without a port list is ANSI and its body admits `non_port_module_item` only, `:108-113`), and the ONE lexical defect the bisection found — a time unit after white space read as a time literal against Annex A footnote 44, `:3567` — repaired with the new rule-level `@glued` directive, `ast_moved=0` on every lane; `adjudicated` unchanged at 7 564, `dark` 4 025 → 4 024 — the Surelog chained-only row that now parses left the burn-down population.) (`SV-CORPUS-GRAD.3.54`, 2026-09-08, `PGEN-SV-CORPUS-GRAD-0384`, release `1.0.225`, ledger `SV-0098`: the bar `38 → 31` — six rows re-keyed `must_reject` by production (18.12 Syntax 18-11 scope-randomize arguments are identifiers, `docs/systemverilog/2017/md/section-18-constrained-random-value-generation.md:1949-1952`; A.2.6 a `function_prototype` carries `data_type_or_void`, `docs/systemverilog/2017/md/section-41-data-read-api.md:1105`; A.1.9 a bodiless `virtual` method is `pure` or `extern`, `:570-577`; A.4.1.1 no trailing comma in a port-connection list, `:1811-1815`), and the ONE grammar defect the bisection found — a DECLARED package refused as a scope beside a typedef of its name, IEEE 1800-2023 §3.13 `docs/systemverilog/2023/md/section-3-design-and-verification-building-blocks.md:420-432`, the same sentence in 1800-2017 — repaired with `verdict_moved=0` and `ast_moved=0` on every lane (the row advances to a macro use); `adjudicated` unchanged at 7 564.) (`SV-CORPUS-GRAD.3.53`, 2026-09-08, `PGEN-SV-CORPUS-GRAD-0383`, release `1.0.224`, ledger `SV-0097`: the bar `41 → 38` — the parenthesised OPERATOR ASSIGNMENT is an `expression` (IEEE 1800-2017 A.8.3 `docs/systemverilog/2017/md/section-41-data-read-api.md:3026-3034`; §11.4.2's own example `j = i++ + (i = i - 1);`, `docs/systemverilog/2017/md/section-11-operators-and-expressions.md:502`) and so an OPERAND of a binary operator, which the grammar admitted only at the top of an expression; now an SV-only `paren_operator_assignment_operand` reached from every chain step (an ordered, disjoint pass-through), as a chain head with one or more steps, and from the index rule — the three bar rows (ispras `11.04.02_01.sv`, sv-tests `11.3.6--two_assign_in_expr.sv` and `-sim`) `fail → pass` on both SV lanes, `ast_moved=0` on every lane; and the unprofiled alternative had accepted `j = (i = i - 1);` under `verilog_2005` (IEEE 1364-2005 A.8.3 `docs/verilog/2005/md/section-Annex_A-normative-formal-syntax-definition.md:1070-1074` has no assignment inside an expression) — gated, 0 corpus rows moved; `adjudicated` unchanged at 7 564.) (`SV-CORPUS-GRAD.3.52`, 2026-09-08, `PGEN-SV-CORPUS-GRAD-0382`: the bar `53 → 41` with ZERO parse verdicts moved — the residual bar triaged by production, BATCH TWO: the rows `.3.51` routed as grammar candidates reproduced in isolation on the `1.0.223` probe, and twelve are text no edition derives — the `foreach` loop variables spelled one per bracket pair (A.6.8 `loop_variables` `docs/systemverilog/2017/md/section-41-data-read-api.md:2334`, `:2360`, one bracket pair holding a comma list as §12.7.3 says and every example writes; two rows), a unary operator on a unary expression (A.8.3 `:3026-3034`, a primary), a net type on an ANSI port-expression declaration (A.1.3 `:292-298`), a range select inside a hierarchical path (A.9.3 `:3361`, A.8.4 `:3173`), a min:typ:max timing-check limit (A.7.5.3 `:2817`), `@x[y]` (A.6.5 `:2147-2154`; 2023 `clocking_event` `docs/systemverilog/2023/md/section-Annex_A-normative-formal-syntax.md:2140-2151`), a method call as a trigger target (A.6.5 `:2191-2194`), a packed dimension on an integer atom type (A.2.2.1 `:842-846`, `:888`; two rows), a parenthesised type in a declaration (A.2.1.3 `:779`), a class-body type parameter without a default (footnote 18 `:3518-3519`) — every one keyed with the production in both editions, the stop measured and a pin pair (twenty pins); ONE real grammar gap routed as `.3.53` (a parenthesised operator assignment as a binary operand, A.8.3); the class / scope, sized-literal, modport-expression, `wire reg`, port-default and bare-sequence candidates parse in isolation and owe bisections.) (`SV-CORPUS-GRAD.3.51`, 2026-09-08, `PGEN-SV-CORPUS-GRAD-0381`: the bar `79 → 53` with ZERO parse verdicts moved — the residual bar TRIAGED BY PRODUCTION: re-clustered on the `1.0.223` probe it is a long tail (77 rows, 68 stuck signatures, the largest with three rows), and read row by row against Annex A twenty-six rows are text no edition derives — a parameter value without parentheses (A.4.1.1 `docs/systemverilog/2017/md/section-41-data-read-api.md:1795`), trailing commas (A.1.3 `:231-246`), an operator assignment as a for-initialization (A.6.8 `:2336-2340` / A.6.2 `:2053`), a negative enum index (A.2.2.1 `:875-878`), a sized unbased literal (A.8.7 `:3290`), the reserved word `medium` as a module name (Annex B `:3722`), `var` on a property formal (A.2.10 `:1301-1304`, `:1397-1401`), a method call in an lvalue (A.8.5 `:3199-3204`), a hierarchical delay value (A.6.1 `:948-954`, A.9.3 `:3404`), a type named through an interface instance (A.2.2.1 `:855`, four rows), a package-scoped event trigger (A.6.5 `:2191-2194`, A.9.3 `:3361`, two), a package-scoped enum base and an enum dimension with no base (A.2.2.1 `:868-873`), `#0_0` (A.6.10 `:2421-2424`), the packed size form again (A.2.5 `:1058-1062`, two), iverilog's `$attribute` (A.1.2 `:79-90`), a bracket-less `foreach` and a `foreach` with a null body (A.6.8 `:2334` — `statement`, not `statement_or_null`), `vectored` on a variable (A.2.1.3 `:805-812`, re-ruling an earlier pin), and ONE EDITION CONTRAST — `default` as a dist item, absent from 1800-2017 A.1.10 (`:669`, `:3044-3047`) and added by 1800-2023 (`docs/systemverilog/2023/md/section-Annex_A-normative-formal-syntax.md:636-639`), `must_accept` on the 2023 lane; every one keyed with the production in both editions, the stop measured and a pin pair (forty pins); the parser was right on every row.) (`SV-CORPUS-GRAD.3.49`, 2026-09-08, `PGEN-SV-CORPUS-GRAD-0380`, release `1.0.223`, ledger `SV-0096`: the bar `82 → 79` — the checker-instantiation actuals were never the defect: the `has_fact(checker_name) phase: post` gate on the unscoped checker name (the 2026-03-21 semantic-fact PILOT `3c63cf9b`) rejected every LEGAL forward instantiation of a checker — IEEE 1800-2017 §3.2 (`docs/systemverilog/2017/md/section-2-normative-references.md:99-105`) makes a checker a design element, §23.3.2 (`docs/systemverilog/2017/md/section-23-modules-and-hierarchy.md:869-870`) lets an instantiated name be *"previously declared or one declared later"*, A.4.1.4 / A.9.3 (`docs/systemverilog/2017/md/section-41-data-read-api.md:1835`) derive `checker_instantiation` from a bare `identifier` — while deciding NOTHING (a declared checker with plain actuals is a `module_instantiation` by tie order); the annotation is deleted; the verdict movers exactly the pre-registered rows (Surelog `tests/CheckerInst/dut.sv`, ispras `ieee-1800-2012/14/14.14_05.sv`, iverilog `ivltests/program5b.v` — `fail → pass` on `sv_2017` and `sv_2023`, 3 / 3 / 0 movers, 0 `pass → fail` anywhere), `ast_moved=0` on every lane, `verilog_2005` unmoved; `adjudicated` unchanged at 7 564.) (`SV-CORPUS-GRAD.3.48`, 2026-09-08, `PGEN-SV-CORPUS-GRAD-0378`: the bar `86 → 82` with ZERO parse verdicts moved — the `[N]` PACKED dimension is an answer-key defect: IEEE 1800-2017 A.2.5 `packed_dimension ::= [ constant_range ] | unsized_dimension` (`docs/systemverilog/2017/md/section-41-data-read-api.md:1058-1062`, footnote 20 `:3522`) gives a packed dimension no size form — that form is `unpacked_dimension`'s alone (`:1046-1050`) — and 1800-2023 (`docs/systemverilog/2023/md/section-Annex_A-normative-formal-syntax.md:1085-1089`) and IEEE 1364-2005 A.2.5 `range ::= [ msb : lsb ]` (`docs/verilog/2005/md/section-Annex_A-normative-formal-syntax-definition.md:310`) agree; the four rows that write it — sv2v `multipack_struct_cast.sv:4` (`logic [2][3] x;`), `struct_param.sv:23` (`logic [2] b;`), `unbased_unsized_default.sv:2` (`input [4][5] inp;`), iverilog `display_bug.v:9` (`word [2] array;`) — are keyed `must_reject` with the production and the stop measured on each (the byte after the `[`, on both SV profiles); the parser was right on every profile (the range form and the UNPACKED size form parse, `logic x [2];`). ⛔ The slice's own 1364-2005 control found a real over-acceptance the other way: `reg x [2];` PARSES under `verilog_2005`, whose `dimension` is a range — pinned `accepts_invalid` and routed to `.3.50`.) (`SV-CORPUS-GRAD.3.47`, 2026-09-08, `PGEN-SV-CORPUS-GRAD-0377`, release `1.0.221`, ledger `SV-0094`: the bar `92 → 86` — the string literal is split by EDITION and measured in both directions: one terminal had served every profile and its `\\.` could not match a newline, so IEEE 1800 §5.9's backslash-newline CONTINUATION (`docs/systemverilog/2017/md/section-32-h-12ab-f001.md:101-102`) rejected at the backslash on every profile; four bar rows (Surelog `AssumeProp`, ispras `05.09_01`, sv-tests `5.9-string-broken-line`, verible `forbid_line_continuations`) `fail → pass` on both SV lanes, verilator `t_display_qqq.v` — the IEEE 1800-2023 §5.9 TRIPLE-QUOTED string, an EDITION CONTRAST — is `must_reject` on the 2017 lane and now parses on the 2023 lane, and verilator `t_display.v` moves its stop 55 bytes into an `ifdef` the adjudicator files as `explained_svpp_conditional`; the same terminal's `[^"\\]` had admitted a RAW newline inside a string on every profile — an over-acceptance both 1800 editions and IEEE 1364-2005 §3.6 / A.8.8 forbid — refused now with 0 accepting rows moved; the corpus AST identity sweep reads `ast_moved=0` on every lane, the verdict movers exactly the pre-registered rows (5 / 6 / 0); on the `verilog_2005` lane iverilog `string12.v` (a continuation) is re-keyed `must_reject` on §3.6 / A.8.8, its residual `44 → 43`; `adjudicated` unchanged at 7 564.) (`SV-CORPUS-GRAD.3.32`, 2026-09-07, `PGEN-SV-CORPUS-GRAD-0375`: the bar `95 → 92` with ZERO parse verdicts moved — the type-operator PARTITION question is RULED with the letter of Annex A in both editions: `type_reference` is a `constant_primary` (IEEE 1800-2017 `docs/systemverilog/2017/md/section-41-data-read-api.md:3109` under footnote 40 `:3560-3562`; 1800-2023 `docs/systemverilog/2023/md/section-Annex_A-normative-formal-syntax.md:3066`, footnote 45 `:3525-3527`) and no `primary` derives it (`docs/systemverilog/2017/md/section-41-data-read-api.md:3122-3140`, `docs/systemverilog/2023/md/section-Annex_A-normative-formal-syntax.md:3079-3094`), so a type-reference comparison is legal exactly where a `constant_expression` is required — a generate `if` / `case`, a parameter initializer, a static cast's `casting_type` — and has no derivation as a procedural `if` / `case` / `assert` condition; §6.23 calls such comparisons *constant expressions (see 11.2.1)* and its only example is the generate case, unchanged in 1800-2023 which revised the clause. The three positive tests that write the procedural form — verilator `t_type_compare.v:32`, `t_type_expression_compare.v:14`, sv-tests `6.23--type_op_compare.sv:18` — are keyed `must_reject` on A.6.6 / A.6.7 / A.8.4 with the stop measured on each (the byte after the first `type(…)`, where the one `expression` derivation that admits a type reference — a static cast — wants its `'` and meets the operator); every constant-context twin ACCEPTS on both SV profiles (pins `invalid_procedural_type_reference_comparison.sv` / `control_constant_context_type_reference_comparison.sv`), the `.13x.b` pin's `primary` citation is corrected from `:641-656` (the constraint block) to `:3122-3140`, and `adjudicated` is unchanged at 7 564 — a re-key changes no observation.) (`SV-CORPUS-GRAD.3.43`, 2026-09-06, `PGEN-SV-CORPUS-GRAD-0371`: the bar is unchanged at 99 and one row left the adjudicated set for the svpp lane — verilator `t_dpi_import.v`, keyed `must_reject` by IEEE 1800-2017 §35.5.5 for its packed-vector DPI results but stopping inside its `` `ifdef `` preamble, so the adjudicator's `.13s` rule routes it `deferred:svpp_owned` with the citation attached: adjudicated `7556 → 7555`, no-verdict `6174 → 6175`, dark `4016 → 4017`; the permanent class's ceiling raised `186 → 187` with that argument.) ⭐ **`SV-CORPUS-GRAD.3.38` moved the bar `100 → 99` on 2026-09-05 (`PGEN-SV-CORPUS-GRAD-0369`, release `1.0.214`, ledger `SV-0087`, schema `27` unchanged) — IEEE 1800-2017 Annex A footnote 20 is grammar: an unsized PACKED dimension `[]` is legal only as the SOLE packed dimension of a formal in a DPI IMPORT declaration, so `reg [] illegal;` at module level (iverilog `br_ml20181012b.v`, Surelog `UnsizedPacked/dut.sv` — its golden-log key corrected to `must_reject`), `input [] p` on an implicit-type port and `logic [7:0] [] x` / `logic [] [7:0] x` inside an import REJECT, while every §35.5.6.1 open array still parses byte-identically; the DPI spec string of an import opens a `dpi_import` scope, the `;` closes it, and the unsized arm of `packed_dimension` is gated `in_scope_kind(dpi_import)` as a `post` predicate with two negative lookaheads spelling "sole" — the `.3.29` scope mechanism, one footnote further than `.3.35`/`.3.37`. `sv_2017` exactly 2 rows `pass → fail` (both keyed `must_reject`), **0** `fail → pass`, `sv_2023` the same two, `verilog_2005` 0 moved; 593 pin × profile arms and 174 corpus candidates moved no verdict and no typed AST under the interpreter.** ⭐ **`SV-CORPUS-GRAD.3.41` moved the bar `101 → 100` on 2026-09-04 (`PGEN-SV-CORPUS-GRAD-0368`, release `1.0.213`, ledger `SV-0086`, schema `26 → 27`) — the set-membership operator `inside { … }` is a CHAIN ELEMENT of `expression_base`'s operand chain, so an inside expression can be the LEFT operand of a binary operator (`a inside {2'b10, 2'b11} & ~b`, `x inside {1,2} || x inside {4,5}` — verilator `t_randomize_method_constraints.v:14`, and the dark Cores-VeeR-EL2 `ahb_lite_2to1_mux.sv` row) and `b & a inside {…}` is no longer grouped as `(b & a) inside {…}`: IEEE 1800-2017 Table 11-2 (11.3.2, row 7) puts `inside` above `&`, `&&` and `||`, and this grammar leaves precedence to the consumer for every other operator; the grouped `inside_expression` is retired. `sv_2017` 1 rows `fail → pass`, `sv_2023` 1, **0** the other way, `verilog_2005` 0 moved; every `inside`-free tree byte-identical. ⭐ **`SV-CORPUS-GRAD.3.40` + `.3.36` moved the bar `102 → 101` on 2026-09-04 (`PGEN-SV-CORPUS-GRAD-0367`, release `1.0.212`, ledger `SV-0085`) — `local::` before a SUBROUTINE CALL inside `randomize() with { … }` (verilator `t_randomize_method_with_scoping.v:70`, the one legal-by-prose row release 1.0.211 had narrowed) parses on both SV profiles: IEEE 1800-2017 §18.7.1 applies the qualifier to *an identifier within an in-line constraint* and lets it *qualify class scopes*, while A.8.4 `class_qualifier` reaches `primary` and no `tf_call` production — an Annex gap, not a prohibition — so the scoped tf-name rule gains the `local :: [ this. | C:: ]` arm; exactly that row `fail → pass` on `sv_2017` and `sv_2023`, **0** the other way, `verilog_2005` unmoved, the two existing controls' trees byte-identical. The dead `block_data_type_or_implicit` (orphaned by `.3.35`) is deleted (`1576 → 1575` rules) and the syntax-closure allow-list returns to ONE (`unreachable_rules 2 → 1`).** ⭐ **`SV-CORPUS-GRAD.3.37` + `.13z` moved the bar `112 → 102` on 2026-09-04 (`PGEN-SV-CORPUS-GRAD-0366`, release `1.0.211`, ledger `SV-0084`) — the SV reserved-word set became IEEE 1800-2017 Annex B Table B.1 (248 words, derived; the hand-typed list held 173, so `reg global;`, `var final;`, `i.super.i = 1;` and a constructor written `function new; input x;` had all parsed with the keyword bound as an identifier), `null` and `local ::` gained the A.8.4 productions they never had, and two more Annex A footnotes became grammar (10: no `automatic` outside a procedural context; 18's `parameter` half: a body parameter carries its default): the fourteen accepts-invalid rows were read one production at a time — five were this hole, four were the tool elaborating on derivable text (keys corrected with the production), one is footnote 20 (`.3.38`), two are directive arguments (`.3.39`), one a keyword-version directive (parked), one the engine (`.93`). On `sv_2017` **53** rows `pass → fail` and **0** `fail → pass` (13 footnote-18 body parameters, 32 Annex B keywords bound as names in Verilog-2005 tests, 2 A.2.7 constructor orderings, 2 footnote-10 lifetimes, one A.2.4 `new[…]`, the two intended rows, and ONE legal-by-prose `local::get_x()` owed by `.3.40`); `adjudicated` is **unchanged at 7 556** — nothing was promoted to a verdict it did not earn; `dark` `4010 → 4016` (six deferred rows that now fail); the bar `112 → 102`: 9 accepts-invalid and 5 rejects-valid rows became `match`, 10 earlier `must_accept` rulings that had read footnote-18 / A.2.7 / A.2.4 text as BNF-parseable were corrected, and ONE row entered (`.3.40`). A new doctrine, `SV-RESERVED-WORDS` (#38), keeps the reserved set equal to the tables.**
> −147** — and the two numbers that did **not** move are the ones that make it honest:
> `adjudicated` is **unchanged at 7 556**, so nothing was promoted to a verdict it did not earn,
> and the **bar is unchanged at 275**, so no defect appeared or vanished. Those 147 rows had been
> parked in *no verdict* because the adjudicator judged their dialect unresolvable — the
> `vvp_tests` descriptor carries no `-g` flag, which is true, and is a fact about the descriptor
> rather than about the question. The default generation belongs to the **compiler**, and that
> compiler is vendored in the same corpus: `compiler.h` declares `GN_DEFAULT = 4` in an enum whose
> `GN_VER2005 = 4`. ⇒ they compile as plain IEEE 1364-2005 and belong in the `verilog_2005` lane.
> ⛔ **Routing them was only legitimate because that lane then answers them, and it does:
> 107 of the 147 receive a verdict there** (84 `match`, 16 explained, **7 new
> `unexplained_rejects_valid`** — new defect *signal* that was invisible while the rows were
> silent, adjudicated immediately below), with the other 40 landing on the receiving lane's own
> *named* deferrals. `dark` fell 4 393 → 4 366, the 27 dark members of the moved set.
>
> ⛔⛔ **`SV-CORPUS-GRAD.13j` re-measured both lanes at HEAD after four releases and two
> accept-set-moving engine changes, and the finding is the ABSENCE OF THE CHECK rather than a wrong
> number.** The `sv_2017` lane is **byte-identical** over 16 336 files — `results.tsv` and
> `positions.tsv` unchanged, the per-PATH diff 0 moved / 0 added / 0 removed — so the tuple above is
> correct at HEAD: it was *stale and right*, which is not the same word as *wrong*. The
> `verilog_2005` lane was stale and **wrong by four rows**, all one construct class: raw parse
> `2295/311` → `2291/315`, and in adjudication `match` **2281 → 2279** with the v2005 arm's
> UNEXPLAINED baseline **64 → 66**. That is `SV-0071` — *"sixteen IEEE-1800-only operators still
> reached the `verilog_2005` profile"* — landing on the corpus seven days after it shipped, seen by
> nothing. ⭐ **One of the four is a logged defect burned down**: `br1015a.v` carried
> `divergence:unexplained_accepts_invalid` for `^=`, and it now rejects, so that row becomes
> `match`. The rejections are LRM-correct, re-derived in-repo: IEEE 1364-2005 Annex A gives
> `variable_assignment ::= variable_lvalue = expression` and contains no `+=` or `-=` at all.
> ⛔⛔ **The other three expose an answer key that judges one construct class both ways in one
> file.** `br_gh531.v` (`|=`), `interface_generate.v` (`+=`) and `unpacked_localparam.v` (`-=`) were
> keyed `must_accept` on bases citing a *suite's* contract — *"sv2v: committed conversion GOLDEN,
> valid Verilog-2005 output by suite contract"* — while `br1015a.v` in the same manifest is
> `must_reject` because `^=` *"exists in neither A.6.2 nor A.8.6"*. A suite's contract is evidence
> about the suite, not about the standard. They are **not** repaired by editing the key to agree
> with the parser — that is the gaming the external-corpus doctrine forbids — and are owned by
> `.13k`, which owes a census of the class before it touches a row.
> ⭐⭐ **Priced: the currency check SystemVerilog did not have costs 80 seconds.** Instead the v2005
> bar was wrong for seven days in the flattering direction and a real fix went unrecorded. The
> `sv_2017` tuple above did not move, and that is the measurement talking, not the absence of one.
>
> ⭐⭐ **And `SV-CORPUS-GRAD.13e.2` then adjudicated all seven, and all seven are CORRECT
> REJECTS** — the *expectation* was the defect, seven times, each for a different IEEE 1364-2005
> clause: a net carrying a data type (A.2.1.3), `~&`/`~|` used as binary operators (A.8.6), an
> unbased unsized `'x` (A.8.7), a min:typ:max triple where `timing_check_limit ::= expression`
> (A.7.5.2 **and** clause 15.5.2), and an empty UDP table (A.5.3). The v2005 arm moved
> `unexplained_rejects_valid` **60 → 53** with **`accepts_invalid` unmoved at 14**, the bar
> unmoved at **275** and the tuple above unchanged — an adjudication correction, **zero parser
> bytes**, every construct still rejected.
>
> ⛔⛔ **The file names proposed three clusters and measurement refuted two of them.** From the
> names alone the seven look like a part-select pair, a timing-check pair, and three one-offs.
> Measured, the population is **five constructs**, and the part-select cluster does not exist:
> `arr[-'d1 +: 2]` **parses**, and both `partsel_outside_*` files stop on an unbased unsized `'x`
> sitting in their *self-checking `if`* — scaffolding, not subject. A pin written from the
> filename would have read plausibly, passed every gate, and been false. ⇒ **`furthest_position=`
> before taxonomy; a filename is a hypothesis about a file, not a finding.** The refutation is now
> a tracked control, so the wrong cluster cannot be re-derived from the same names.
>
> ⭐ **A seven-for-seven result in one's own favour has to be attacked, not celebrated**, and what
> makes this one publishable is that the falsifying evidence comes from an oracle this project did
> not build: the vendored compiler's own artifacts. iverilog's golden log says *"The binary NAND
> operator is an Icarus Verilog extension"*; its lexer warns *"Use at least -g2005-sv"* and
> temporarily switches its own generation flag to SystemVerilog before it will lex `'x`; its
> grammar admits the min:typ:max triple the LRM's `timing_check_limit` does not. Three independent
> statements, by the tool whose testimony was being overruled, that the constructs are
> non-standard. Each verdict is pinned as a two-sided reproducer with an accepting control, so the
> day some unrelated relaxation lands, that text starts passing and the suite goes **red** rather
> than the pass rate quietly improving.
>
> ⛔⛔ **And the answer key that produced those seven was then measured, and it was inventing a
> defect** (`SV-CORPUS-GRAD.13e.3`). The proof is two rows of this same corpus that contradict
> each other: `br_gh552.v` passes `-gno-icarus-misc` and is keyed *must-reject* — its golden log
> says *"The binary NAND operator is an Icarus Verilog extension"* — while `real_invalid_ops.v`
> uses **the same operator**, carries no such flag, inherits the compiler's default-ON setting for
> that extension, parses, and was therefore keyed *must-accept*, appearing in the burn-down as a
> defect **against PGEN**. ⇒ **the key's verdict on one construct depended on a flag it did not
> read**, and the direction of the error is to manufacture work. The v2005 arm moved
> `unexplained_rejects_valid` **53 → 52**, exactly one verdict, with the SystemVerilog lane
> byte-identical and `accepts_invalid` unmoved at 14.
>
> ⭐⭐ **The two extensions that matter most are on by default, so they appear in no test
> descriptor at all.** iverilog's `-g2005` means *Verilog-2005 plus Cadence extended types plus the
> Icarus miscellaneous extensions*; the earlier leaf derived the default **generation** correctly
> from the vendored compiler and stopped one question short of what that generation actually
> admits. A derived value can be right and still not answer the question it was derived for — and
> no freshness check catches that, because nothing about it is stale.
>
> ⛔ **The obvious way to classify those flags is wrong in both directions.** Asking *"does the
> flag reach the parser's grammar file?"* admits `-gspecify` — 21 occurrences, every one inside the
> action body of a rule that has already reduced, so the grammar accepts the text either way — and
> rejects `-gxtypes`, which appears there zero times and is the only one that actually gates a
> production. The classification therefore reads what each flag's **variable guards**, and names
> the site per entry so a reader can re-check it in one search. Its guard against the next such
> row fires on **zero** rows today, so it ships with a self-test that drives it red on synthetic
> input — a guard never observed firing is not known to work.
>
> ⭐⭐⭐ **The companion hole was hiding defects in BOTH directions, and the hidden
> over-acceptances outnumbered the phantoms.** The same answer key decided whether a
> compile-error test failed *at the parse stage* by searching its golden log for the words
> "syntax error" — and of the 394 such tests, 84 carry a usable log and only **6** of those say
> it. Enumerating what the compiler actually says removed two phantom rejects-valid rows and
> surfaced **three real over-acceptances**: a task port list with no direction on its items, which
> IEEE 1364-2005 has no production for. ⛔ **The headline number barely moved — 66 to 67 — while
> its composition changed materially** (under-acceptances 52 → 50, over-acceptances 14 → 17). A
> campaign watching only the total would have called that noise; a burn-down tracked as one
> integer cannot see a correction that trades one defect class for another.
>
> ⛔⛔ **And the obvious repair over-admits badly.** Mapping each log message back to the source
> that emits it puts 97 messages in a "parse-stage" file — and 90 of them are *"X has already been
> declared in this scope"*, a duplicate declaration every edition derives perfectly well, emitted
> from a file that builds the parse form *and* performs semantic checks. Being derived from the
> producer is necessary and not sufficient: the producer's structure has to match the distinction
> you are drawing.
>
> ⭐⭐ **The vocabulary also had to be split by LANGUAGE EDITION, and an unsplit list was measured
> manufacturing five false defects.** Some of the compiler's refusals are dialect gates — *"this
> requires a later generation than the one I was given"* — which is a statement about the tool's
> configuration, not about any fixed standard. Four of the affected files use a construct a later
> IEEE edition makes legal, and a fifth uses one SystemVerilog explicitly allows. A conformance
> verdict is relative to an edition and a vendor's refusal is relative to a configuration; those
> are different frames, and a text match cannot tell them apart. Earlier, `SV-CORPUS-GRAD.13c.2v` moved the
> bar **282 → 275** by restoring the
> `[ std :: ] randomize_call` alternative IEEE 1800 A.8.2 gives `primary`. PGEN renders `primary`'s
> call alternative as `call_primary` — the postfix-chain rule the left-recursion lift authored —
> and none of its eleven alternatives is `randomize_call`, so the `with constraint_block` tail of a
> **scope randomize** was unreachable from *every expression*, while the statement path
> (`subroutine_call`) and the constant path (`constant_function_call`) both carried it. ⭐ **The
> yield is exactly the construct the fix targets**: all seven rows that left the bar are
> `randomize`-themed, two of them IEEE 1800's own §18.12 clause-keyed examples, and **no unrelated
> row moved**. ⛔ **Seven rows left the bar but only SIX crossed `fail → pass`** — the seventh,
> `verilator/test_regress/t/t_randomize_within_func.v`, still fails and reclassified
> `unexplained_rejects_valid → explained_svpp_macro_use`: its parse now runs *past* the scope
> randomize and dies in a macro window. A delta joined on pass/fail cannot see that row, which is
> why this delta is computed over the **manifest** and never over the pass/fail counts.
> `unexplained_rejects_valid` 261 → 254, `accepts-invalid` unchanged at 21, the
> ADJUDICATED/ROUTED/NO-VERDICT/DARK split **entirely unmoved**, and the `verilog_2005` lane
> **byte-identical end to end**, 0 of 2 459 rows moved — the fix is lifted into a profile-gated
> `scope_randomize_sv_only` precisely because IEEE 1364-2005 has no `randomize`. ⭐⭐ Its cost is
> the first rise this repository ever accepted for a reason that is **not an arithmetic identity**:
> `entries +1,917,021` / `memo_hits +1,012,779` / `committed +0` fits none of `PARSE-COST-RATCHET`'s
> three total-based invariants, and the fourth — `contained_in_introduced_subgraph` — re-derived on
> the landing run that **4 rules rose, 0 fell, and 0 escaped the 475-rule sub-graph reachable from
> `scope_randomize_sv_only`**. The previous entry: `SV-CORPUS-GRAD.13c.2s` moved the bar **288 → 282** — the largest
> single-slice drop in this campaign — by repairing a **greedy `( X )*` standing in front of an
> OPTIONAL `X`-shaped tail** at four sites. The star's body is nullable after its separator, so it
> ate the separator the tail needed: a system task/function call could never reach the clocking-event
> argument of IEEE 1800-2017 A.8.2, and the `let`/`property`/`sequence` argument lists of A.2.10 could
> never reach a NAMED argument after a positional one. **Six third-party corpus files flip
> fail → pass and zero move the other way**, every one attributable by an isolating arm to the
> system-task site alone; `unexplained_rejects_valid` 267 → 261; the ADJUDICATED/ROUTED/NO-VERDICT/DARK
> split entirely unmoved; and the `verilog_2005` lane **byte-identical end to end**, 0 of 2 459 rows
> moved. ⭐ Its sibling `SV-0060` fixed the same mechanism where the starved element was MANDATORY —
> there the rule matched nothing and **no verdict moved at all**, so only an AST-arm check could see
> it. Same defect, opposite observability. The previous entry:
> `SV-CORPUS-GRAD.13c.2j` moved the bar **289 → 288** by restoring
> IEEE 1800 A.8.4's `class_scope` branch to the method-call receiver, so a CLASS-SCOPED name is a
> legal receiver: `y = p::base::m.g()` had no derivation while `y = p::base::m;` — the same name as a
> value — parsed. `match` 5 831 → 5 832, `unexplained_rejects_valid` 268 → 267, `accepts-invalid`
> byte-identical at 21 (the same 21 files, set-compared), the ADJUDICATED/ROUTED/NO-VERDICT/DARK
> split **entirely unmoved**, and the `verilog_2005` lane **byte-identical end to end** because
> `class_scope` is profile-gated to the SV dialects. ⭐ Annex A writes that prefix ONCE and PGEN
> renders it FOUR times — one named rule plus three hand-spelled inline copies, which exist because
> the receiver rules are what cut the cycle `primary → call_primary → method_call → primary`. The
> named rendering gained `class_scope` two months ago for a different measured defect; none of the
> three copies did, and nothing in the repository compared them. ⛔⛔ **The fix is ONE of those three
> sites, and the reason is a cost measurement.** Restoring the branch at all three was refused by
> `PARSE-COST-RATCHET` — `entries` +0.47 %, `memo_hits` +1.05 % — and a per-site attribution showed
> `split_hierarchical_callable_receiver` alone carries the whole accept-set gain, with the corpus
> **byte-identical across 16 336 files** between the one-site and three-site variants. Costs are
> rejected here, not traded, so the two inert copies stay shorter as *pinned* divergences that a
> new instrument re-derives on every run. ⭐ The residual price of the one site that matters is
> published rather than absorbed: `entries` +0.14 % and `memo_hits` +0.31 %, **identical deltas of
> 585 252 with `committed` flat** — every added rule entry was served from the memo table, so the
> change asked 585 252 more cached questions and did zero new parsing work. That is the converse of
> this doctrine's founding lesson: a deterministic counter cannot see a per-entry cost rise, and it
> cannot see that a rise is pure cache traffic either. The one corpus row that moved carries the
> construct verbatim — verible's `nested_member_access.sv`, whose last line is
> `nested_class0::handle1::handle2.nested_function()`. The step before it,
> `SV-CORPUS-GRAD.13c.2c`, moved the bar **300 → 289** — a larger move
> than any other recorded on this line, and it was **one grammar token**. The member loop of
> `split_hierarchical_callable_receiver` was guarded by `!callable_method_call_body`, a negative
> lookahead that **can never pass on an identifier**: IEEE 1800 A.8.2 makes
> `array_manipulation_call`'s parens OPTIONAL, so a bare member name already satisfies
> `callable_method_call_body`. The loop therefore ran ZERO iterations for its whole life and the
> receiver collapsed to its first component, which is why `a.b.g()` parsed and `a.b[0].g()` did
> not. `match` 5 821 → 5 831, `unexplained_rejects_valid` 279 → 268, `accepts-invalid` byte-identical
> at 21 — the same 21 files, set-compared — and the ADJUDICATED/ROUTED/NO-VERDICT/DARK split
> **entirely unmoved**: eleven fewer known defects over the same 46.3 % of the corpus. ⛔ Eleven rows
> moved and only TEN crossed `fail → pass`; `verilator/test_regress/t/t_func_dotted.v` still FAILS
> and reclassified `unexplained_rejects_valid → explained_svpp_macro_use` because its parse now runs
> past the dotted call and dies in a macro window — the third consecutive slice in which a pass/fail
> join under-counts its own result, which is why the join is over the MANIFEST. ⭐⭐ It is also a
> **THREE-profile** fix: nothing on the path carries an `@profiles` gate, so the same defect had been
> rejecting IEEE 1364-2005 §12.4 hierarchical names in plain Verilog — `top.u1[0].t;` and
> `y = top.u1[0].f(1);` are now pinned as reproducers on all three profiles. The step before it,
> `SV-CORPUS-GRAD.13c.2f` slice 4, moved the bar **302 → 300** by
> making IEEE 1800 A.7.5's two `PATHPULSE$` tokens matchable: `match` 5 820 → 5 821,
> `unexplained_rejects_valid` 281 → 279, `accepts-invalid` unchanged at 21, and the
> ADJUDICATED/ROUTED/NO-VERDICT/DARK split **entirely unmoved** — two fewer known defects over the
> same 46.3 % of the corpus. ⛔ Two rows left `unexplained_rejects_valid`, and only ONE of them
> crossed `fail → pass`: `ispras-sv-tests/ieee-1800-2012/30/30.07.01_01.sv` (clause 30.7.1's own
> example) became `match`, while `verilator/test_regress/t/t_specparam.v` still FAILS and
> reclassified to `explained_svpp_conditional` because its parse now runs past every `PATHPULSE$`
> specparam and dies on a `` `ifdef `` at byte 1170. That second row is invisible to a delta joined
> on pass/fail — the same blindness `.13h` documented one slice earlier, reproduced, which is why
> the join is over the MANIFEST. The `verilog_2005` lane moved with it: `match` 2 186 → 2 187,
> `unexplained_rejects_valid` 54 → 53, `accepts-invalid` unchanged at 14. The step before it,
> `SV-CORPUS-GRAD.13h`, moved the bar **309 → 302** and `dark`
> **4 398 → 4 392** by promoting the corpus oracle after the `ENGINE-UNIVERSAL-SERVICES.17`
> slice-9 admission flip: `match` 5 814 → 5 820, `unexplained_rejects_valid` 288 → 281,
> `accepts-invalid` byte-identical at 21, and the ADJUDICATED/ROUTED/NO-VERDICT split unmoved —
> **fewer known defects over the same 46.3 % of the corpus, which is a smaller claim than "the bar
> fell"**. ⛔ Seven rows left `unexplained_rejects_valid`, not six: six became `match`, and one —
> `sv2v/test/core/string_byte_order.sv` — still FAILS but now fails on its `` `include `` instead of
> on the size cast ahead of it, so it reclassified to `explained_svpp_include`. A delta computed by
> joining on pass/fail cannot see that row, which is why the routed estimate said 303. The step
> before it, `SV-CORPUS-GRAD.13c.2e`, moved the bar **313 → 309**: restoring
> `select_condition`'s literal `intersect { … }` braces turned four more clause-19 covergroup files
> from `unexplained_rejects_valid` into `match`, again with the accepts-invalid set byte-identical.
> The step before it, `GRAMMAR-WELLFORMED.A2.5`, moved the bar **318 → 313** by reviving
> `select_expression`'s dead `&&` / `||` / `with ( … )` alternatives. ⚠️ Read the two together: the
> A2.5 repro needed PARENTHESES to prove anything, because the un-braced `intersect` list was still
> swallowing whatever followed it — the same clause, defective twice, and the second defect was
> masking the evidence for the first. **The denominator did not move in either step**, which is the
> point of publishing them together: four fewer known defects over the same 46.3 % of the corpus is
> a smaller claim than "the bar fell".) The
> `SV-CORPUS-DENOMINATOR` doctrine
> (`scripts/check_sv_corpus_denominator.sh`) re-derives all five numbers from the tracked
> adjudication manifest on every commit and fails if this line disagrees or if the census artifact
> has gone stale — so **the bar can never again be published without its denominator beside it**.
> The instrument's own output lives at
> `docs/tasks/artifacts/sv_corpus_grad/verdict_coverage/coverage.md`.

> ⭐⭐ **`SV-CORPUS-GRAD.13w` moved the BAR `268 → 222` on 2026-09-03 (`PGEN-SV-CORPUS-GRAD-0346`)
> without moving a parse verdict, and every one of the 46 rows that left carries its own proof.**
> `SV-PARSE-STRICT.2` shipped the director-confirmed parser/elaborator boundary: the parser
> **rejects a provably-undeclared type identifier at parse time** and accepts only when it cannot
> prove (an unresolved `import pkg::*` in scope). An answer key derived from Annex A cannot see that
> boundary — the BNF has no notion of "declared" — so a single-file suite test that uses a type it
> never declares (`T x;`, `extends uvm_object`, `intf intf_i;` with no instance parentheses,
> `tnoc_types#(2) i_types;`) is keyed `must_accept`, refused **by design**, and had been counted
> as a defect. Such a row is now **`divergence:explained_store_gate`** — but *only by parsing*:
> the store-gate search (`stimuli/sv/store_gate_explanations.py`, on the dark-worklist's
> `drive`/`minimize`) harvests the names the parser DEMANDED AND LACKED from its own trace,
> declares them and nothing else, iterates to a fixed point, minimises, and publishes the winning
> prelude in the row's basis (`parses once `T` is declared (class)`). Three conditions keep a
> rejection in the bar even when the parse succeeds, each decided mechanically and each with a RED
> arm: an **unresolved wildcard import** (the boundary says ACCEPT there, so a rejection would be
> the gate being *unsound* — a defect for `SV-PARSE-STRICT`, never an explanation), a package
> **`export`**, and a name the **LRM predefines** — which is how the search *found* a grammar
> defect: two rows demand `CrossQueueType`, predefined inside a `cross` by IEEE 1800-2017 §19.6.1.3
> (its §19.6.1.4 example is where the corpus rows use it), and stayed in the bar as
> `residual:predefined_type_name` — routed to `.3.29`, which fixed the grammar in release `1.0.206`
> by opening a `cross` scope around the body and admitting the two names inside it. The full triage:
> 247 rejects-valid rows → **46 explained**, **199 `residual:not_parsed_with_declarations`** (the
> next defect slice starts from a per-row reason, not a list), 2 predefined; the `verilog_2005`
> lane's 41 candidates all stayed residual. The verdicts are memoised in the tracked
> `stimuli/sv/characterization/store_gate_cache.tsv`, keyed by file sha256, the parser
> binary sha256 the lane's report names **and** (since `SV-CORPUS-GRAD.15`) the digest of the two
> producers' own bytes, so an instrument edit re-measures by construction — a measurement is REFUSED when the binary on disk is not
> that one, because a verdict measured against a different parser than the results would describe
> nothing. Since `SV-CORPUS-GRAD.53` the memo's binary column is also held to the lane report on every
> commit (`store_gate_explanations.py --check-identity`, the store-gate bank's A13 arm), and a scratch
> adjudication — the conformance gate's re-measure — writes its memo beside its own manifest, never the
> tracked one: release `1.0.252` had committed 54 rows naming a rebuilt probe beside a report naming the
> lane's. `adjudicated` is unchanged at 7 556 and `match` at 5 851: nothing was promoted, and the
> 46 that moved were never testimony against the parser. ⭐ **Since `SV-CORPUS-GRAD.57b` (2026-10-17) the same
> explanation holds UNDER THE PIPELINE**: a row the key expects must-accept as part of its unit (`chained_must_accept`),
> rejected in its own file under its derived context with no alterable directive before the failure (so the expanded
> text is the file's own) on a type declared nowhere in its UNIT — nowhere in the suite, or, since `.57c` (2026-10-17),
> only in files outside the row's own unit (a Surelog row's unit is its test's directory, the key's own definition; a
> name another test declares is nowhere the row's compile can see) — and proven by the dark worklist's fixed-point
> search to parse once that type is declared — with the same three soundness conditions holding at the refused use —
> is **`chained:explained_store_gate`** in the pipeline re-adjudication, ADJUDICATED-explained and never a pass; three
> rows on the first reading (`ModPortTest`, `UnitClass`, ibex's `spec_api.sv`) and three more under `.57c` (Surelog's
> `ClassFuncProto/top.v`, `SimpleClass2/top.v`, `UnitForeach/top2.v`); a fact-gated row whose declaring file lies INSIDE
> its unit is the library design's population (`SVPP-EXPANSION.6d.9` — measured 2026-10-17: of 224 such OpenTitan rows
> none lacks an exported fact; 160 sit behind a refused package expansion, 57 are compiled by no unit, 7 are in units
> failing on their own text), and the pre-tick rows were measured to be the same population (`-0452`), so no
> expanded-text prover was built.

> ⭐ **Four of the no-verdict classes are PERMANENT by construction and BOUNDED** (`SV-CORPUS-GRAD.13f`, 2026-09-03): `deferred:svpp_owned` (186 — conformance owned by the preprocessor lane), `deferred:impl_varying` (90 — the suite contract marks the verdict implementation-dependent), `deferred:verilog_ams_lane` (20 — a different language) and `deferred:ni_unimplemented` (6 — upstream skips the construct): **302 rows, 1.8 %**, unchanged since `.13a` measured them on 2026-08-11. Each has a recorded ceiling in `permanent_deferral_ceilings.json` that `corpus_verdict_coverage.py` **refuses to exceed** — a new row joins a class only by naming its argument and raising the ceiling in the same commit — so a permanent deferral can no longer grow silently or be mistaken for a to-do. ⭐ **A fifth class joined on 2026-09-03 (`.13c.1`, `PGEN-SV-CORPUS-GRAD-0345`): `deferred:not_source_text` (350 — the bytes are not source text in any language this grammar describes: a `$readmemh` memory image, a bare string literal, a tool command line), decided from the bytes by the adjudicator and bounded at exactly its count — 652 permanent rows, 4.0 %.** ⭐ **A sixth class joined on 2026-10-17 (`.59`, `PGEN-SV-CORPUS-GRAD-0455`): `deferred:no_unit` (205 — an OpenTitan file the suite's own compile declarations compile nowhere: 203 template copies under `hw/ip_templates/`, whose only compile declarations are `.core.tpl` templates ipgen renders elsewhere, and 2 include files a core lists that nothing includes; the one template package `.60` pinned keeps its clause), derived from the tree by the adjudicator per row and bounded at its count; like `not_source_text` it is never dark — a file that was never a compile input is not a parse nobody looked at — and the pipeline does not re-read it, so the design convention stops crediting template copies it had accepted under their derived context.** The fragment-shaped one-sided positives (`.13g`) are ruled unadjudicable as whole files and never counted as testimony.

Inside the dark half, a deferral can sometimes be refuted by the input's own bytes. A file containing
no `` ` `` byte anywhere cannot be altered by macro expansion, conditional resolution or
`` `include `` inlining, so its parse fails identically after chaining: **178 `chained_only` rows are
in that state.** (⭐ Corrected 2026-09-03, `.13c.1`: this sentence read *530* while the tracked census said 528, and 350 of those were `$readmemh` memory images with no backtick because they had no source at all — a fact about the corpus, not a refuted deferral. With those rows in their own class the honest figure is 178.) What that refutes is the *textual* reading of the deferral — and refuting a cause is
not naming one, so the next step is the toolbox. All three rows probed die on a **user-defined type
name declared in a sibling file** (`wire csrng_req_t cmd_req;`, with the trace reporting
`🚫 checked_type_identifier rejected by post predicate 'has_fact [type_name, …]'`). In a store-gated
parser a `typedef` elsewhere supplies the fact a predicate requires, so the dependency is real — but
it is a **cross-file fact** dependency, not a text one, and the two are satisfied by different
capabilities: parsing a file list into one fact store, versus running a preprocessor. Those 530 rows
need the first and not the second; the 3 628 dark rows that *do* carry directives need the second.

Applying that falsification to the whole dark `chained_only` population — not just its
directive-free corner — sizes it properly (`SV-CORPUS-GRAD.13c`,
`stimuli/sv/audit_dark_chained_only.py`, 46 s for 4 158 rows including 2 285 traced parses):
**2 285 of 4 158 rows (55 %) have their textual deferral refuted**, and the parser's own trace then
sorts them:

| bucket | rows | what it is |
|---|---:|---|
| ⛔ not SystemVerilog source | 346 | `$readmemh` memory images carrying a `.v` extension — they can never parse and testify to nothing |
| fact-gated, cross-file | **2 057** | the parser demanded a `type_name` fact for a name **a named sibling file declares** |
| cross-library | 171 | the name lives in another vendored suite (a test using UVM) — the unit is incomplete as the corpus holds it |
| ⭐ candidate defects | **57** | a fact demanded that nothing anywhere declares (25), no fact demanded at the failure at all (24), or the name declared **in that very file** (8) |
| undecidable from text | 1 527 | the failure sits where an earlier expansion could shift the stream |

⇒ **half the dark population is blocked by cross-file *facts*, not by text** — and that decides
sequencing: those 2 057 rows unblock on parsing a file list into one fact store, which needs no
preprocessor at all, while 1 527 genuinely need expansion. Naming the two capabilities separately
was only possible once the population was measured rather than argued about.

⚠️ One methodological note is worth more than the numbers. That worklist read **1 902 → 1 933 → 53 →
1 885 → 335 → 228 → 57** across successive corrections, every intermediate answer defensible and
wrong: a text classifier that missed packed dimensions; a trace pattern that matched `has_fact` but
not the `fact_attribute_equals` spelling gating `class X extends BASE` (1 203 rows, while the trace
named the base class one line above); a declaration test that mistook a type *used inside* a
`typedef struct` body for the typedef's own name. Each was caught the same way — by probing one row
of a bucket before believing the bucket. **A number that moves by 1 900 on a one-line edit is a
heuristic, not a census.**

#### What a 57-row candidate list is actually worth

A candidate list is a hypothesis, and the only way to price one is to adjudicate every row.
`SV-CORPUS-GRAD.13c.2` did that (`stimuli/sv/adjudicate_dark_worklist.py`, 61 s for 57 rows, and
byte-identical at two different parallelism settings), by the same rule the census used: **a row
earns its verdict by being parsed**, never by being relabelled. Each verdict below is a real parse of
a *named, published* transformation of the row's own bytes — a declaration prelude, a
compilation-unit wrapper, or neither — and the prelude is minimized afterwards, so what gets
published is the smallest set that explains the row.

| verdict | rows | reading |
|---|---:|---|
| macro-blocked | 26 | once the missing declarations are supplied, the parse dies **on** a named undefined macro (`` `uvm_component_param_utils ``, `` `DRIVE_CLK ``, `` `ifdef ``) — expansion owns the remainder |
| cross-file facts | 9 | declaring the demanded names makes the file parse; `uvm_policies.svh` needs exactly one, `class uvm_object` |
| ⭐ invalid SystemVerilog | 8 | the text is not legal SV and rejecting it is **correct** |
| ⭐⭐ **parser defects** | **7** | valid SV that is rejected — **three distinct constructs** |
| not source text | 4 | a tool command line and three plain-text fixtures wearing `.sv`/`.svh` |
| fragments | 3 | include payloads that parse only inside a `module`, or an enum-member list |

Two results matter more than the split. First, **every candidate family the census had named was
wrong**: explicit-lifetime `static function`, the implicit parameter-port shorthand, class type
parameters and forward `typedef class` all parse today when isolated as minimal reproducers, and the
three real defects were named by none of them — a snippet at `furthest_position` suggests a family,
only a parse settles one. Second, the **invalid** half is a finding rather than a leftover: a trailing
comma in a named parameter list, `#(.Name)` used as a *parameter* shorthand where the LRM makes the
parentheses mandatory, `$fatal("…")` with no `finish_number`, a port called `do`, `~&` as a binary
operator, and `module $_DLATCH_P_`. Accepting any of them would be an **over-acceptance** defect,
which a pass-rate metric is blind to by construction.

So the adjudication is kept as an oracle, not a paragraph.
`stimuli/sv/run_adjudication_repros.py` re-runs a growing set of minimal reproducers — each defect
paired with an *accepting* control that isolates it to exactly one difference — as a two-sided
ratchet: a defect that starts parsing fails with "flip it, the fix landed"; an invalid case that
starts parsing fails as an over-acceptance regression; a control that stops parsing fails because its
reproducer no longer isolates anything. It was proven able to fail before it was trusted.

⭐⭐ **It has five classes, and the fifth exists because the first four could hold only one direction
of a claim.** `defect` says *valid SV that PGEN rejects today* and goes red the day the fix lands.
There was no mirror for *illegal SV that PGEN accepts today*: filing such a row as `invalid` expects
a REJECT and so fails on the very commit that files it, and filing it as anything else lies. ⛔ A
known over-acceptance could therefore be written down in prose and **nowhere the runner could see
it** — which is exactly the asymmetry that lets an over-acceptance age quietly while every
rejects-valid defect is ratcheted. `accepts_invalid` closes it: the row expects ACCEPT because that
is what the parser does, and the day the owning fix lands the runner fails with *"flip it to
`invalid`"*, after which the row guards the fix against regression forever. Two coherence guards ride
with it — an unknown class is refused rather than skipped, and a class that contradicts its own
`expect` is refused — because a manifest is an oracle and an unreadable row in it must never read as
a green one. Four adversarial arms, control included, are recorded under
`docs/tasks/artifacts/sv_corpus_grad/accepts_invalid_class/`.

⭐⭐ **A verdict is not an arm, and the difference is where a whole construct went missing.** A row
may also pin *which alternative* parsed it — a nested chain of AST `kind` values, optionally negated
with `!`. That column earned its keep twice. The first time, a control claimed two operands carried
the keyword `intersect` and therefore could not be one plain expression; it was parsing as one plain
expression, and a verdict-only oracle called it green. The second time was worse. Closing the
reserved-word hole above made two long-passing corpus files start failing, and the reason was not the
fix: IEEE 1364-2005's `enable_gatetype ::= bufif0 | bufif1 | notif0 | notif1` and
`pass_en_switchtype ::= tranif0 | tranif1 | rtranif1 | rtranif0` had been extracted with their
**trailing digits dropped**, leaving `/bufif\b/` and `/tranif\b/` — tokens that can never match,
because `\b` demands a word boundary and `0` is a word character. Eight gate keywords were
unparseable. A ninth and tenth, `buf` and `not`, were unreachable for a different reason: their
instance rule spelled `( comma output_terminal )* comma input_terminal`, and a greedy repetition the
engine will not backtrack into ate the mandatory trailing input terminal — for every ordinary gate
instantiation, though **not** literally for every input, which is a distinction the first write-up of
this got wrong. The star can only eat a terminal it can parse, so a final terminal that cannot start
a net lvalue (`buf g(o, 1'b0)`, `buf g(o, (a))`, `buf g(o, $signed(a))`) left the star nothing to
take and the rule did match. The corpus rule-coverage artifact had been recording exactly that —
four files — for as long as it has existed.

⛔ **None of that was visible, because all ten forms still parsed** — as *UDP instantiations whose
type name is a reserved keyword*, which is precisely what the unguarded `identifier` rule permitted.
The over-acceptance was **load-bearing for constructs the parser could not otherwise reach**, and
every verdict-based instrument in the repository — the corpus pass count, the two-sided repro
ratchet, the syntax-closure gates — read green across all of it. Only the arm moved, from
`udp_instantiation` to `gate_instantiation>enable>bufif0`, and only a check that looks at the arm can
see that. The general lesson is worth more than the fix: **a defect can hide behind a different
defect of the opposite sign**, and a suite that only asks *did it parse* will confirm both.

⭐⭐ **And the sharper half of that lesson is not "we had no instrument" — it is "we had one and
nothing read it."** `stimuli/sv/characterization/rule_coverage_sv_2017.tsv` is a tracked artifact
listing, per grammar rule, how many of 16 336 real files ever caused it to fire. `enable_gatetype`
and `pass_en_switchtype` sit in it as `GAP 0`, and `n_output_gate_instance` as `covered 4` — the
first two saying *this production has never once fired on real SystemVerilog*, the third quietly
bounding how far the third defect reached. Both facts were published, in the repository, before
anyone went looking. **A zero in a coverage table is a claim that a construct is unsupported, and it
is worth exactly as much as whatever reads it.** There are 104 such rows, and nothing consumes them,
which is now tracked work rather than an observation.

The first seven rows in the new class are two measured over-acceptances that had nowhere to live. One
is positional: every **non-final** component of a hierarchical path accepts a reserved keyword —
`ral.module[0].g()`, `ral.module.g()` and `module.g()` all parse — because the component loops spell
the raw `identifier` rule while only the final component is `non_keyword_identifier`. The same
keyword in any *guarded* position (as the method name, as the final component, as a declared name)
is correctly refused, which is what makes this a claim about position rather than about the keyword.
The other is an extraction defect: `class_qualifier` is an Annex A **nonterminal** that PGEN carries
as a literal keyword, and the LRM's whole `class_qualifier ::=` definition line was welded onto
`primary`'s `| null` alternative with the footnote superscript kept as a token — so the standard's own
text for a production parses as a SystemVerilog expression, under `sv_2017` with footnote `43` and
under `sv_2023` with `48`, because the 2023 edition renumbers it.

The instrument itself needed three corrections, and the third is the general lesson. Its residue
bucket — the one that means *candidate parser defect* — read **47 → 22 → 20**: a class-only
declaration prelude could never satisfy a cross-file *module*; a `type_name`-only harvest could never
see a missing *package* behind `import uvm_pkg::*;`; and worst, the harvest returned an interface's
own **port** as a demanded-and-missing name, so declaring it shadowed the port and the parse went
**backwards**. A search that can move away from an answer will report "unexplained" for files that
are fully explained. Every candidate is now admitted by measurement: a name joins the prelude only if
adding it does not reduce how far the parse reaches. The same shape defeated the keyword filter —
the grammar's own reserved-word list holds 173 spellings and omits `covergroup`, `virtual` and `bind`,
each of which a speculating PEG parser really does report as missing, and `class covergroup; endclass`
is a syntax error that poisons every later probe. The fix was not a longer hand-typed list but asking
the parser: a candidate's declaration block is parsed before it may enter a prelude.

One refinement of the census falls out of this, and it does not weaken it. The census proved 2,285
rows carry a deferral their bytes refute **at the first failure**; that stands. What the adjudication
adds is that for 26 of the 57, once the fact and unit-shape blockers are removed, the *residual*
failure lands back inside the macro window. **Text-refuted at the first failure** and **expansion is
irrelevant to this row** are different claims, and they were being read as one.

#### When an ACCEPT proves nothing

The first of those defects took one token to fix, and taught more than that. Inside a `cross`, the
semicolon was spelled twice — once in `cross_body`, once in `cross_body_item` — so the grammar
demanded `option.weight = 2;;`, and *that* spelling, the one no simulator accepts, was the only one
that parsed. The standard is genuinely self-contradictory here: A.2.11 writes the `;` in both
places, while §19.6.2 and §19.6.3 of the same clause write
`cross a, b { ignore_bins ignore = binsof(a) intersect { 5, [1:3] }; }` with one. The clause
examples win, as in [the queue-slice repair](#when-the-pin-table-already-contradicts-itself)'s
precedent, and removing the duplicate closed a rejects-valid *and* an accepts-invalid defect at once.

Then the fix disproved its own leaf. The reproducer paired with it used `ignore_bins ib = ca with
(…)` — and after the fix it *still* rejected, for an unrelated reason it had been quietly crediting
to the first. A reproducer that fails for two reasons isolates neither.

Probing the rule around it turned out to need a specific discipline, because `select_expression`
ends in a **catch-all** alternative reaching the general expression hierarchy. That makes a great
many inputs parse without the intended alternative ever firing:

| probe | verdict | what it proves |
|---|---|---|
| `binsof(ca) && binsof(cb)` | accepts | **nothing** — the whole thing is a legal expression |
| `binsof(ca) intersect {1} && binsof(cb) intersect {2}` | accepts | ⛔ **nothing either** — see below |
| `( binsof(ca) )` | accepts | **nothing** — a parenthesized expression |
| `( binsof(ca) intersect {1} ) && binsof(cb)` | rejects | the `&&` continuation is inert |
| `x with (a == 1)` | rejects | the `with` continuation is inert |

The trick is to force the alternative with a **keyword the catch-all cannot swallow** — `intersect`
here. The same trap sits one rule lower: `intersect { … }` has *literal* braces in the standard and
EBNF repetition in the grammar, yet `intersect { 5, 6 }` parses, because `{5, 6}` is read as a
concatenation. Only `intersect { 5, [1:3] }` — a range is not an expression — reveals that the
braces were lost, and that the rule is simultaneously under- and over-accepting.

Row 2 of that table is the one worth dwelling on, because it shipped in this book claiming the
opposite. The reasoning behind it was that both operands carry the keyword `intersect`, so the input
could not be passing as one ordinary expression — and that was true, and it was not the accidental
route that was actually taken. **Dumping the AST settles what an exit code cannot:** one `condition`
node, *zero* `and` nodes, with `binsof(cb)` parsed as a plain subroutine call and `intersect` as a
hierarchical identifier, all of it swallowed by the seed's own `covergroup_range_list*` — the
repetition that should have been literal braces. The `&&` continuation was dead the whole time.

**Ruling out one accidental route is not ruling out the accidental route.** There is no general
argument that finishes this job; the only reliable move is to read the arm that fired out of the
AST. That is now mechanical: rows in the reproducer manifest may pin an `arm` — a `>`-separated chain of
AST `kind` values, optionally negated — and an accept down any other route fails the oracle. The
masking pin above now carries `condition,!and`: it must keep parsing, and it must keep producing no
`and` node, which is the falsified claim written down as a check. The kinds an `arm` names have to be
*unique to the alternative under test*, which is itself a grammar-authoring constraint worth knowing.

#### Left recursion that the linter says is handled, and is not

All three of those inert alternatives turned out to be one defect. IEEE 1800-2017 A.2.11 writes
`select_expression` with three **directly left-recursive** alternatives — `&&`, `||`, and
`with ( … )` — and transcribed literally, all three were dead code. PGEN's LR elimination rewrites
only the **indirect wrapper** shape: an alternative that is a bare reference to a rule which itself
begins with the base rule. A self-reference in *first position inside a choice* matches nothing the
planner looks for, so the alternative reaches codegen intact and the runtime cycle guard meets it at
the seed:

```
🚪 Entering branch 3/8 for rule 'select_expression' at position 127
💥 Infinite recursion detected in rule 'select_expression' at position 127
…
🏁 Rule 'select_expression' selected branch 7/8 consuming 2 chars (branch_policy=longest_match)
✅ Rule 'select_expression' successfully parsed from 127 to 129 (consumed 2 bytes: ' x')
```

The seed won and nothing extended it — which is exactly what a missing continuation looks like.

⭐⭐ **The obvious repair is the wrong one, and rejecting it is the most transferable thing here.**
Flattening the recursion by hand in the grammar — `seed ( continuation )*`, the shape this grammar
already uses for `expression` — works, and it was implemented and verified before being thrown away.
It is wrong because it hand-compiles into an EBNF a transform that is *objectively common to every
EBNF*: it stops the grammar transcribing Annex A, it yields a flatter AST than the eliminator's own
left-nested fold, and it costs a schema break that the real fix would have to break again. A grammar
should carry only what is specific to its language. The repair belongs to the engine, where it fixes
every grammar at once and costs this one **zero bytes** — tracked as `A2.5`.

✅ **`A2.5` landed (2026-08-11), and the engine half is done.** A pre-pass
(`normalize_direct_left_recursive_alternatives`) hoists each directly left-recursive alternative into
a synthetic rule and leaves a bare reference behind, which is precisely the shape the existing planner
already eliminates — so one tested transform now covers both spellings, and the author's `$N` indices
ride along untouched. Measured on SystemVerilog: **4 dead alternatives → 0**, `&&` / `||` /
`with ( … )` and `block_event_expression`'s `or` all parse, each returning the AST its annotation
declares, and the grammar still transcribes Annex A verbatim.

⭐ **The engine had to clean up after itself, and a gate is what said so.** Elimination *rewrites* the
wrapper rules it consumes rather than deleting them, so the four synthetic rules survived as
**defined-but-referenced-by-nothing** — useless symbols emitted as dead parser code.
`sv_syntax_closure_gate` failed with `unreachable_rules=4 > max_unreachable_rules=0` and named all
four. The fix is a retraction pass, **not** a raised cap: this contract's own history drove that cap
from 1 to 0, and engine litter does not get a waiver a grammar would not get. The gate now passes with
the contract byte-unchanged.

✅ **`A2.6` then landed the linter half (2026-08-12) — and the "unearned" message turned out to be
false about thirty more cycles.** The verdict is now DERIVED from the elimination pass's own outcome
rather than asserted, and the derivation is stronger than the one `A2.5` sketched. Asking
`detect_left_recursive_chain_plan` "would you eliminate this rule?" cannot work here at all: the lint
sees the grammar **after** the pass, where a rewritten base rule no longer holds the wrapper
alternatives the planner matches, so that call returns `None` for every rule — including the ones it
had just eliminated. The pass has already run; its **result** is the ground truth. So the pass now
reports what it did, the loaded grammar carries that record, and the lint headline reads:

⛔ **The block below is the state that motivated this section, not today's output.** It is quoted at
the point the defect was found, when the indirect pass declined SystemVerilog's two remaining knots;
since the admission flip the same command reads `(1608 rules) — left_recursion_unhandled=0`. The
argument the block illustrates is unchanged and is why the counter can be trusted now.

```text
grammar lint: 'systemverilog' (1485 rules) —   ← historical: today this reads 1608 rules / …=0
  left_recursion_unhandled=30 (warning — the LR-elimination pass ran and these cycles survived it;
                               only the runtime guard is left, and it REJECTS same-position re-entry),
  left_recursion_eliminated=2  (info — derived from the pass's own outcome), …
  [info]  … ELIMINATED 2 left-recursive rule(s) on this grammar: block_event_expression, select_expression
```

⛔ **Thirty of thirty.** The pass rewrote 2 rules; the linter told all 30 survivors they were
*"handled by PGEN's LR elimination + runtime cycle-breaking"*. It is worth being precise about why
that was so wrong: the guard does not handle a surviving cycle, it **rejects** re-entry at the same
input position, so the derivations that need it are unreachable. The demonstrated case is SV's first
printed cycle, `casting_type -> constant_primary -> constant_cast -> casting_type` — IEEE 1800-2017
A.8.4 makes `int'(2)'(3)` a legal cast chain, and PGEN rejected it (`furthest_position=40`,
`💥 Infinite recursion detected in rule 'casting_type'`). Class size when `A2.6` measured it: SV
**30**, the raw Annex A transcription **23**, `ebnf` **5**, every other grammar **0**.

✅ **PGEN now eliminates indirect left recursion too** (`ENGINE-UNIVERSAL-SERVICES.13` slice 5,
`ast_pipeline::indirect_lr_elimination`). The pass runs after the direct/wrapper planner, on what
that planner left behind, and rewrites a whole **route** rather than a single hop:

```text
X            := X_lr_base ( X_lr_suffix )*
X_lr_base    := <the author's alternatives, each CYCLIC one replaced by a sheared CLONE>
X_lr_suffix  := <one branch per route: the route's residuals, innermost first>
```

Post-slice-5 class size: `ebnf` **5 → 0**, SystemVerilog **30 → 28**, every other shipped grammar
still **0**. ⛔ SystemVerilog's cast/call and SVA property knots are **declined**, and the reason is
measured rather than unfinished — see *what the pass refuses, and why it says so* below.

⛔⛔ **A HAZARD FOR GRAMMAR AUTHORS, MEASURED 2026-08-25 ON THIS EXACT CYCLE: A `@profiles` TAG ON A
RULE INSIDE AN ELIMINATED ROUTE CAN SILENTLY UN-ELIMINATE IT, FOR EVERY PROFILE.** A route exists only
where every rule on it exists, so the pass gives each route the **intersection** of the `@profiles`
lists along it — and it copies that gate **verbatim** from whichever rule on the route declares
exactly the intersection, never synthesizing one. That works while dialect gates **nest**, which they
did in every grammar here until `SV-CORPUS-GRAD.13e.10`(c4) tried to gate the assignment-pattern
apostrophe out of `verilog_2005`. Tagging `constant_cast` with `["sv_2017", "sv_2023"]` makes its list
**cross** `constant_primary_sv_2017`'s `["sv_2017", "verilog_2005"]`; the intersection is
`["sv_2017"]`, no rule on the route declares that set, and the pass refuses the whole `casting_type`
candidate:

```text
⛔ REFUSED 'casting_type': the route's @profiles intersection is ["sv_2017"],
   which no single rule on the route declares, so the gate cannot be copied verbatim
```

⚠️ **What makes this worth a warning rather than a footnote is how it READS.** The measured effect is
`left_recursion_unhandled` **0 → 15** and the rule count **1537 → 1513** — i.e. the 30-of-30 state
above, restored — while `profile_orphans`, the ERROR-class counter such an edit is normally steering,
goes **11 → 0** and `--lint-grammar` exits **0**. A warning-class counter moving is the only signal,
and it moves in the direction that makes the grammar declare more than the parser accepts. ⇒ **diff
the whole lint headline across a `@profiles` edit, not the counter you are aiming at**, and check
`--report-indirect-lr-plan` if the rule count moved. ✅ The engine-side repair landed as
`ENGINE-UNIVERSAL-SERVICES.50`(b) (2026-08-26): the pass now **synthesizes** the intersection onto the
route's clone instead of refusing it, so `REFUSED-CROSSING` is unreachable and the tagged grammar
lints `left_recursion_unhandled=0`, `left_recursion_eliminated=4`, 1537 rules — exactly the untagged
reading; the seventeenth gate then shipped in `1.0.199`. The per-profile proof on BOTH engines is the
six-rule synthetic P6 (`docs/tasks/artifacts/engine_universal_services/indirect_lr/probe_profiles.sh`,
`.50`(c)): `PGEN_INDIRECT_LR_GATE_DUMP=1` reads the crossing route's gate as the synthesized `x`
(`donor=false`) and the non-crossing route's as the verbatim `x,z` (`donor=true`), and the driver holds
18 (input × profile) cells to a pre-registered verdict AND outer `kind` on the generated parser and
the interpreter alike, exiting nonzero on any disagreement. Until it landed, a crossing dialect gate
on an eliminated route was a trade — one profile's over-acceptance closed, fifteen cycles' derivations
lost in two others — and `.13e.10`(c4) declined it, shipping its other sixteen gates and leaving the
seventeenth pinned and watched.

⭐ **Three properties are worth knowing as a grammar author.**

- **Your declared AST survives.** The route's per-hop return annotations are **composed** into one
  template — each hop's `$1` filled by the hop below it, every other `$N` remapped into the
  flattened suffix — and the existing chain fold (`ENGINE-UNIVERSAL-SERVICES.8`) applies it per
  iteration. The tree you get is byte-identical to the left-nested one your un-eliminated grammar
  declared.
- **The pass verifies itself before it commits.** Each plan is applied to a *copy*, the left-recursion
  lint is re-run, and the rewrite is kept only if the base rule's cycle is actually gone and the
  total row count strictly fell. A plan that would half-shear a cycle is refused with the surviving
  path printed.
- **A hop with a residual and no return annotation is refused**, because its undeclared value is the
  engine's default shaping of the whole alternative and no template can reproduce that. Annotate the
  hop and the pass will take it.

⛔ **What the pass refuses, and why it says so.** `--report-indirect-lr-plan` prints
`indirect_eliminated_base_rules=/indirect_clone_rules=/indirect_refusals=` followed by one line per
rewrite and per refusal, and — the line to read first on SystemVerilog —
`starvation-safe candidates: 0/28`.

⛔⛔ **A rule can only absorb a chain if nothing else can be STARVED by its new greed, and that
check is TRANSITIVE.** After `X := X_base ( X_suffix )*`, PGEN's `*` is greedy and never retries at a
lower iteration count. So any rule holding `X` at its left corner *with more elements after it* can
lose — and so can any rule holding something **transparent** to `X`, because an alternative that is
a bare reference consumes exactly what it forwards to:

```text
casting_type := … | constant_primary                          ← bare reference: transparent
cast         := casting_type tick lparen expression rparen     ← holds it WITH a residual
```

Absorbing SystemVerilog's cast chain at `constant_primary` makes `casting_type` greedy too, so
`8'(1)` is swallowed whole as a cast of its own and `cast` can never match its trailing
`tick lparen expression rparen`: `initial k = 8'(1);` stops parsing while
`parameter logic [7:0] K = 8'(1);` still works. Absorbing it **unguarded** therefore trades one
defect for another, and for several releases the engine simply declined the knot.

⭐⭐ **It no longer declines it — it guards it.** Everything from here to
[The guarded admission is what PGEN ships](#the-guarded-admission-is-what-pgen-ships) describes the
census the engine reports when a knot is *unabsorbed*, and on SystemVerilog that census is now empty
because both knots were absorbed with call-site guards. **Read this section with
`--indirect-lr-admit-starvation-safe-only` in mind**: it is the view of the problem, and the last
section is the view of the fix. Every figure quoted below — `0/28`, `16/28`, the verdict censuses —
is what that lever prints today, unchanged from when it was the shipped policy.

⇒ **If your grammar reports `verdict=STARVED`, read the `guard:` line next** (below): a starved
candidate that is guard-feasible is one the engine will absorb *with* a guard. If it is starved and
not guard-feasible, the fix is usually to give the holder a form that does not need the residual —
or to accept that this construct is not chain-absorbable. The report names the holder, its
alternative and the exact residual at risk.

### `verdict=STARVED` is not the last word — read the `guard:` line next

`STARVED` says *this base rule cannot be absorbed unguarded*. It does not say the construct is
hopeless, and the report prints a second, independent verdict beside it — the one the shipped
criterion reads:

⛔ The block below is the SystemVerilog census under `--indirect-lr-admit-starvation-safe-only`. On
the shipped path both of these knots are absorbed, so the same report prints `candidates=0` and the
guards themselves instead.

```text
starvation-safe candidates: 0/28
guard-feasible candidates: 16/28 (option (iii): a call-site follow-restriction guard on the sheared clone)
guard-verdict census over surviving starvation sites: guard_incomplete=68 guardable=29 residual_nullable=29
seed-verdict census over the same sites (the TRAILING guard position): no_seed_tail=65 seed_residual_nullable=29 trailing_guard_required=32
candidates needing the TRAILING guard emitted: 15/28

[candidate] constant_primary  routes=10  seeds=0  clone_cost=14  verdict=STARVED
    guard: FEASIBLE  suffix_first={'/}~  variants=1 {'/}~  max_hops=1
    seed: TRAILING GUARD REQUIRED  seed_first={'/}~  seed_routes=10/10
    ⛔ starved by cast alt#0 — residual 'tick lparen expression rparen'
       [guard=guardable seed=trailing_guard_required first={'/}~ hops=1]
```

The idea is the PEG-native repair: commit a chain iteration only when the position after it can
still start the holder's residual.

```text
X_guarded := X_lr_base ( X_lr_suffix &FIRST(residual) )*      # the first cut — see below
```

⛔ That first cut is **not** the shape PGEN would emit, and both halves of it were corrected by
measurement: the byte test `&FIRST(residual)` is defeated by a comment at the iteration boundary,
and one guard position leaves a second starvation open. The measured form is two structural
lookaheads — *The guard, measured* below. The byte sets stay, as the inputs that DECIDE whether a
guard is owed; they are not what gets emitted.

It has to be written on the **call site**, not on the rule — `constant_primary` must reserve the
trailing `'( … )` when it is reached from `cast` and must *not* when it is reached from an ordinary
expression — which is why the guard lands on the sheared clone the eliminator already emits, and why
the report prices the clone chain (`max_hops`) and how many distinct byte tests it needs
(`variants`).

⛔ **Both of those numbers are LOWER BOUNDS, and the report prints what they under-count beside
them.**

- **`variants` under-counts the CHAINS.** It counts distinct residual *byte sets*, which is what the
  byte-test form above would have compared — and that form is measured dead. The emitted guard is a
  structural sub-parse, so two residuals sharing a FIRST set are two different rules: `casting_type`
  reports `variants=1` and the planner emits **two** chains, one for `cast`'s `'( expression )` and
  one for `constant_cast`'s `'( constant_expression )`. Read the `🛡` lines for the real count.
- **`max_hops` under-counts the CLONES.** It is the *shortest* transparency distance, while each
  site's `chain=` lists every rule on any transparent path — and they differ wherever transparency
  branches. SystemVerilog's dialect twins branch: `primary` reaches `cast` through both
  `primary_sv_2017` and `primary_sv_2023`, so the guard clones five rules where `hops=3` reads as
  four, and leaving either twin unguarded would leave a live unguarded route to the same starvation.
  Measured: 6 of 129 sites here, 5 of 77 in the LRM wrapper.

**How to read each site's verdict:**

| verdict | meaning |
|---|---|
| `guardable` | `FIRST(suffix) ⊆ FIRST(residual)` — the guard refuses the fatal iteration and provably no earlier one |
| `no_competition` | the suffix and the residual can never start on the same byte ⇒ this holder cannot be starved; **no guard owed** |
| `residual_nullable` | the residual can match empty ⇒ the holder succeeds anyway; **no guard owed** |
| `guard_incomplete` | they compete but containment fails ⇒ the guard would cut the loop short at an intermediate iteration |
| `undecidable` | a FIRST set could not be resolved, or the suffix is nullable ⇒ nothing may be concluded |

⭐ **Why `guardable` is safe in both directions.** Wherever the loop continues, the suffix matched
there, so that position begins with `FIRST(suffix)` — and containment makes the guard pass there.
The only iteration it can refuse is the last one. And because the guarded rule accepts a *subset* of
what the unguarded one does, the holder still only accepts strings the declarative grammar already
licensed: the guard **recovers** derivations, it never invents them.

⛔ **`FEASIBLE` means sound, not closed — and the report tells you which.** A trailing `~` on a byte
set (`suffix_first={'/}~`) marks it as an **over-approximation**: the guard passes at positions the
residual cannot actually start from, so it silently declines to refuse the iteration you wanted it
to refuse. It never becomes unsound — an over-permissive guard can only fail to fire, never
over-accept — but it is not a proof.

On SystemVerilog **every** site is `~`, for two compounding reasons:

1. a FIRST set is exact only for single-byte-decided shapes, so any multi-token residual
   (`tick lparen expression rparen`) is approximate by construction; and
2. `trivia := (line_comment | block_comment)*` is nullable and leads every token, so `/` belongs to
   every FIRST set — concretely, `int'(2)/*c*/'(3)` slips a byte-test guard.

⇒ if you are relying on this, the exact form is a **structural** lookahead over the residual rather
than a byte test: precise, at the cost of a per-iteration sub-parse instead of one byte compare.

⛔ **This census is reported, not applied.** The verdict the eliminator acts on is still the
structural one, so nothing about which knots PGEN absorbs has changed.

### The guard, measured — and why one guard is not enough

The census above says a guard is *expressible*. Running one says whether it *works*, and the answer
has three parts. All of them are measured on a synthetic that carries a real layout model — a
nullable `trivia` rule leading every token, the way SystemVerilog writes it — on both the generated
parser and the interpreter
(`docs/tasks/artifacts/engine_universal_services/guard_effectiveness/`).

**1. The structural form works; the byte form does not.** Take the starvation case and put a comment
at the iteration boundary:

```systemverilog
k = n'(n);          // byte guard: ACCEPT     structural guard: ACCEPT
k = n'(n)/*c*/;     // byte guard: REJECT ⛔   structural guard: ACCEPT
```

`/` is in `FIRST(residual)` because `trivia` is nullable and leads the tick, so the byte test passes
at exactly the position it had to refuse. The loop commits the fatal iteration and the holder
starves. The structural lookahead re-parses the residual there, comment and all, and refuses
correctly.

**2. A guard on the loop closes only half the problem.** The rewritten rule is
`X := X_lr_base ( X_lr_suffix )*`, and `X_lr_base` carries the *sheared clones* — copies of the
intermediates with the cycle edge removed. One of those clones can match the holder's whole text on
its own, without the loop running at all:

```systemverilog
k = t'(n);          // the loop takes ZERO iterations; the clone in X_lr_base ate the cast
```

That parse starves the holder just as badly, and no guard on the `*` can see it. The over-long match
came from an *alternation*, and — this is the part that surprises people — **PGEN's choice does not
give back either**:

```text
ch := "a" | "ab"
scratch := ch "bc"          on "abc"  ⇒  REJECT
```

The default `longest_match` policy evaluates every alternative and keeps the longest in a single
winner slot; the losers are discarded, not remembered. When `"bc"` then fails there is nothing to
retry, even though `"a"` would have worked. (Under `@branch_policy: ordered` the same grammar
accepts, because it commits to a *different* single alternative — not because it backtracks.)

⛔ **Do not read `|` as "try each until one works".** It is *"evaluate all, keep one, commit"*.

**3. So the repair has two positions, on the same clone.**

```text
X_guarded := X_lr_base ( X_lr_suffix &( residual ) )* &( residual )
                        └── stops the LOOP ──┘        └── refuses an over-long SEED ──┘
```

They close **disjoint** starvations, and dropping either one loses those cases outright:

| | `k = n'(n);` (loop) | `k = t'(n);` (seed) |
|---|---|---|
| per-iteration guard only | ACCEPT | REJECT |
| trailing guard only | REJECT | ACCEPT |
| **both** | **ACCEPT** | **ACCEPT** |

The trailing guard cannot rescue the loop case because by the time it runs the possessive `*` has
already committed to its maximum count, and there is no give-back to a shorter one. The
per-iteration guard cannot rescue the seed case because the loop never ran.

⭐ **Neither guard needs backtracking**, which is what keeps the repair affordable: refusing an
over-long seed makes that alternative *fail* rather than win, and a failed alternative is simply one
fewer candidate for the tournament that was going to run anyway.

⛔ **Both belong on a clone, never on the shared rule.** `constant_primary` must reserve a trailing
`'( … )` when it is reached from `cast`, and must **not** when it is reached from an ordinary
expression. Writing the guard onto the rule breaks every caller that wants the whole run — measured,
not assumed: a residual-free holder of a rule-guarded base rejects `k = n;`.

**4. So what does "on a clone" actually look like?** One guarded clone per *transparent hop* between
the holder and the base, plus the guarded base itself — the census reports that depth as
`max_hops` — and only the holder's **left corner** is repointed, so every other element of its body,
and therefore every `$N` in its annotation, is preserved:

```text
outer_cast := ct_guard tick lparen lit rparen     # the holder: left corner repointed, nothing else
ct         := kw | prim                           # the originals stay, untouched…
prim       := prim_base ( prim_suffix )*          # …so a residual-free caller still gets the whole run
ct_guard   := kw | prim_guard                     # the guarded chain, reachable only from outer_cast
prim_guard := prim_base ( prim_suffix &( … ) )* &( … )
```

⭐ **The fallback is the mechanism, and it is why the guard sits inside a choice rather than at the
holder's own call.** On `k = t'(n);` the seed matches the whole cast, the trailing guard refuses it,
and `prim_guard` *fails* — at which point `ct_guard`'s other alternative wins with the short match
and the holder gets its `'(n)` back. A guard that made `outer_cast` itself fail would have had
nothing to fall back to. That is the single-winner tournament from result 2 used as the recovery
path rather than fought.

This shape accepts all six starvation inputs **and** `k = n;` — the input the rule-guarded version
rejects. One grammar, both properties.

⭐ **PGEN synthesizes this shape.** The planner reconstructs the transparent chain, clones each hop
with its non-chain alternatives copied verbatim, and repoints the holder's left corner — you can see
exactly what it would emit in the dry run below. One detail differs from the hand-written form above,
and it is not cosmetic: the loop guard is hoisted into a named rule rather than written inline.

```text
X_lr_guard0        := X_lr_base ( X_lr_guard0_suffix )* &( residual )
X_lr_guard0_suffix := X_lr_suffix &( residual )
```

Written inline as `( X_lr_suffix &( residual ) )*`, the quantifier would iterate a *sequence* rather
than the suffix rule, and the left-recursion chain fold reads that quantifier's result as its list of
suffix records. Naming the group keeps the guarded rule's body **positionally identical** to the
unguarded one — same first element, same quantified rule reference, one appended lookahead — so the
AST it returns is the same by construction rather than by an argument about what a group's content
becomes. That is what lets a holder reach either rule and get the same value.

### Which candidates actually need the trailing guard — the `seed:` line

The two positions cost differently, so the report prices them separately. Beside every candidate's
`guard:` line there is now a `seed:` line, and beside every site's `[guard=…]` a `seed=…`:

```text
[candidate] casting_type      routes=10  seeds=4  clone_cost=14  verdict=STARVED
    guard: FEASIBLE  suffix_first={'/}~  variants=1 {'/}~  max_hops=0
    seed: no trailing guard owed  seed_first={}  seed_routes=0/10

[candidate] constant_primary  routes=10  seeds=0  clone_cost=14  verdict=STARVED
    guard: FEASIBLE  suffix_first={'/}~  variants=1 {'/}~  max_hops=1
    seed: TRAILING GUARD REQUIRED  seed_first={'/}~  seed_routes=10/10
```

Two rules on **one knot**, opposite answers — which is the whole reason the term exists.

**What `seed_first` is FIRST of**, and it is not the suffix. The sheared clone chain derives *the
closing rule's other alternatives*, then every step's residual on the way back out — every step
**except the cycle-closing one**, whose alternative the shear deletes outright rather than
redirecting. So the seed's tail is the route suffix minus its innermost residual, and a route whose
whole suffix comes from the closing step contributes no seed at all.

**`seed_routes=N/M`** is how many of the candidate's `M` routes contribute such a tail. A route
contributes only when both hold:

1. that tail is non-empty; and
2. its clone chain **survives** the shear — a rule whose alternatives were all sheared away yields no
   clone, and the alternative that referred to it vanishes from its parent in turn.

Condition 2 is what separates the two rules above. `casting_type`'s routes close at `cast` and
`constant_cast`, and each of those has exactly **one** alternative — the cycle-closing one — so the
shear leaves nothing to clone. Read it off the dry run's own clone set: it contains
`casting_type_lr_seed_constant_primary` and eleven siblings, and no `casting_type_lr_seed_cast`.

| `seed=` verdict | meaning |
|---|---|
| `trailing_guard_required` | the sheared clone can eat this holder's residual with the loop at zero iterations ⇒ **the trailing guard is mandatory here** |
| `no_seed_tail` | the rewrite adds no over-long seed at this base rule; **no trailing guard owed** |
| `seed_no_competition` | the seed tail and the residual can never start on the same byte; **none owed** |
| `seed_residual_nullable` | the residual can match empty ⇒ the holder cannot starve; **none owed** |
| `seed_undecidable` | a FIRST set could not be resolved ⇒ nothing may be concluded, and feasibility is blocked |

⭐ **There is deliberately no `seed_incomplete`.** The loop guard can cut a chain short at an
intermediate iteration, which is what `guard_incomplete` names. The trailing guard runs once, at rule
exit, on a clone reached only from a holder that wants the residual next — so refusing an over-long
seed there cannot lose a derivation that holder had.

Measured on the shipped grammars, under the pre-flip admission: SystemVerilog **15 of 28**
candidates need the trailing guard, the LRM wrapper **13 of 18**, and `ebnf` **0 of 5**. ⭐ Of the
two SystemVerilog candidates the engine now absorbs, `property_expr` is one that needed it and gets
`[loop+trailing]`; `casting_type` does not and gets `[loop]` alone. The engine emits the positions
each site actually owes rather than both by default.

### And "a guard is expressible here" is still not "this knot would close"

`guard-feasible` is a verdict about the **starvation gate**. Three more refusals live behind that
gate — a hop that declares no return annotation (the chain's AST could not be composed faithfully),
the trial re-lint, and the ambiguity comparison — and none of them is observable for a starved
candidate, because the planner is only ever reached for candidates the gate already admitted.

`--indirect-lr-plan-guard-dry-run` closes that blind spot by admitting the guard-feasible candidates
into the real elimination driver **on a clone of your grammar**, and reporting what it did:

```text
--- GUARD DRY-RUN: which guard-feasible candidates actually reach a PLAN ---
    inputs: annotations=present rules_with_branch_return_annotations=1069
    would_absorb=2 would_refuse=0 clone_rules=24 guard_chains=3 guard_rules=6
        left_recursive_rule_rows 28 -> 0
    ✅ would absorb 'casting_type'
    ✅ would absorb 'property_expr'
    🛡  guard 'casting_type_lr_guard0' [loop]  chain: casting_type  residual 'tick lparen constant_expression rparen'
        sites: constant_cast alt#0   rules: casting_type_lr_guard0_suffix, casting_type_lr_guard0
    🛡  guard 'casting_type_lr_guard1' [loop]  chain: casting_type  residual 'tick lparen expression rparen'
        sites: cast alt#0   rules: casting_type_lr_guard1_suffix, casting_type_lr_guard1
    🛡  guard 'property_expr_lr_guard0' [loop+trailing]  chain: property_expr  residual 'implies property_expr'
        sites: prop_primary_sv_2017 alt#13, prop_primary_sv_2023 alt#13   rules: property_expr_lr_guard0_suffix, property_expr_lr_guard0
```

Three things are worth reading carefully here.

**The row count is measured on the rewritten clone**, by the same detector the lint runs — not
inferred as *before minus absorbed*. That is why two rewrites can clear twenty-eight rows: both land
on a **dominator**, and a dominator's rewrite clears every rule on its knot. A large
`guard-feasible` count is a count of affected *rules*, and the number of *rewrites* is usually far
smaller.

**The `inputs:` line is not decoration.** A chain's AST only needs composing if your grammar declares
return annotations at all, so on an unannotated grammar every candidate passes that check
vacuously — and `would_refuse=0` would mean "nothing to compose" rather than "it composes". The
annotation census is printed next to the verdict so the two readings can never be confused. It is
also what explains a result that otherwise looks like a contradiction: SystemVerilog's hand-written
grammar (1069 annotated rules) absorbs both knots, while its LRM-generated wrapper view (21) refuses
thirteen candidates, every one of them for a missing return annotation. Those two grammars are
comparable in structure and **not** comparable in annotation.

**The `🛡` lines are the guard the planner synthesized**, and they are read back off the grammar it
wrote rather than off the plan that intended it. Each names the guarded stand-in rule, which of the
two positions it actually carries, the transparent `chain:` of rules cloned, the residual both
lookaheads test, and the holder call sites whose left corner was repointed. On SystemVerilog that is
three chains and six rules — and `property_expr` gets both positions while `casting_type` gets only
the loop, which is precisely what their `seed:` lines say.

⛔ **The dry run still parses nothing.** It answers *"would a plan be buildable here, and what shape
would it emit?"*. No parser is generated and no input is run, so nothing in its output is a claim
about what the rewritten grammar accepts or rejects.

⛔ **Since PGEN 0.1.0-`0032` this dry run reports what is LEFT to do, and on every shipped grammar
that is nothing.** The guard-feasible admission is now the shipped criterion (next section), so a
bare report arrives with both knots already absorbed and the dry run correctly answers
`would_absorb=0`. To see the census above — the population the flip absorbed — ask for the
pre-flip admission explicitly:

```bash
rust/target/debug/ast_pipeline grammars/systemverilog.ebnf \
    --report-indirect-lr-plan --indirect-lr-plan-guard-dry-run \
    --indirect-lr-admit-starvation-safe-only
```

⭐ The two blocks use different verbs on purpose. The dry run writes `🛡  would guard '…'`; the
shipped pass writes `🛡  guard '…'`. Both appear in one report, so a tool reading it can tell a
prediction from a fact without tracking which section it is inside.

### The guarded admission is what PGEN ships

Everything above was, for several releases, a description of a capability PGEN had and did not use.
The eliminator's criterion was *"absorb a knot only if no rule outliving the rewrite can starve
it"* — safe, and on SystemVerilog it admitted **0 of 28** candidates. The two knots it declined are
LRM-legal constructs, so declining them meant rejecting valid input:

```systemverilog
parameter logic [7:0] K = 8'(1);   // A.8.4 constant_cast — rejected, before
```

The criterion is now *"absorb a knot if it is safe, **or** if a call-site follow-restriction guard
makes it safe"*, and the guard is emitted as part of the rewrite. The path from decision to shipping
was deliberately four steps, because each one could have refuted the last: the guard shape was
**decided** against measurements, **modelled** as a hand-written grammar, **emitted** by the planner,
**executed** as a compiled parser, and only then made the default.

What that changed, measured on one binary with the A/B lever below:

| grammar | `left_recursion_unhandled`, before | after | generated parser |
|---|---|---|---|
| `systemverilog` | 28 | **0** | the one artifact that changed |
| `vhdl`, `regex`, `json`, `ebnf`, the RTL pair, the SV preprocessor, both annotation grammars | 0 | 0 | byte-identical |

Every other SystemVerilog lint counter is unchanged — `non_terminating=0`,
`ordered_choice_shadowing=0`, `always_succeeds_alternatives=6`, `unreachable_rules=0`,
`undefined_references=0`, `nullable_repetition=0`, `profile_orphans=0` — and the grammar grew from
1488 to 1608 rules, all of them synthesized clones, helpers and the six guard rules.

The three guards SystemVerilog ships are printed by the ordinary report:

```text
indirect_eliminated_base_rules=3 indirect_clone_rules=24 indirect_refusals=0 indirect_guard_chains=3
    ✅ absorbed at 'casting_type'
    ✅ absorbed at 'property_expr'
    ✅ absorbed at 'incomplete_class_scoped_type_sv_2023'
    🛡  guard 'casting_type_lr_guard0' [loop]  chain: casting_type (max_hops=0)  residual 'tick lparen constant_expression rparen'
        sites: constant_cast alt#0   rules: casting_type_lr_guard0_suffix, casting_type_lr_guard0
    🛡  guard 'casting_type_lr_guard1' [loop]  chain: casting_type (max_hops=0)  residual 'tick lparen expression rparen'
        sites: cast alt#0   rules: casting_type_lr_guard1_suffix, casting_type_lr_guard1
    🛡  guard 'property_expr_lr_guard0' [loop+trailing]  chain: property_expr (max_hops=0)  residual 'implies property_expr'
        sites: prop_primary_sv_2017 alt#13, prop_primary_sv_2023 alt#13   rules: property_expr_lr_guard0_suffix, property_expr_lr_guard0
```

⭐ **A wider admission is not a weaker one.** The guard admits a candidate to *planning*, not to
absorption: every refusal downstream of the starvation gate still fires. A hop that declares no
return annotation is still refused by name, so a chain whose AST could not be composed faithfully is
still declined rather than silently reshaped — measurable on the unannotated synthetic
`p1_knot_a_defect.ebnf`, where the flip adds a *third* named refusal and absorbs nothing.

#### The A/B lever — `--indirect-lr-admit-starvation-safe-only`

To measure what the guarded admission buys, ask for the older one. It runs the same pass with the
pre-flip criterion, so a before→after comes from **one binary** rather than from two builds that
differ in more than the question:

```bash
# the shipped policy
rust/target/debug/ast_pipeline grammars/systemverilog.ebnf --lint-grammar
#   → left_recursion_unhandled=0

# the pre-flip policy, same binary, same grammar
rust/target/debug/ast_pipeline grammars/systemverilog.ebnf --lint-grammar \
    --indirect-lr-admit-starvation-safe-only
#   → left_recursion_unhandled=28
```

On the worked example in
`docs/tasks/artifacts/engine_universal_services/guard_parses/` — a twenty-line grammar carrying the
same cast knot SystemVerilog has — the two arms differ on exactly the inputs the knot owns:

| input | `--indirect-lr-admit-starvation-safe-only` | shipped |
|---|---|---|
| `k = n'(n);` | accept | accept |
| `k = n'(n)'(n);` | **reject** | **accept** |
| `k = t'(n);` | accept | accept |
| `k = n;` | accept | accept |

The rejections on the left are the runtime cycle guard: the cycle was never eliminated, so the parser
refuses the derivation that would re-enter it. On the right the chain is absorbed *and* its surviving
starvation site is guarded, so all four parse — including `k = n;`, the holder that wants **no**
residual after the rule and which a guard placed on the shared rule would break.

⛔ **The lever is not a way to build a deliverable.** Nothing in `rust/Makefile`, `scripts/` or the CI
workflows passes it, and the pass prints a warning banner at default verbosity whenever it is on. A
parser built through it rejects LRM-legal SystemVerilog, on purpose — that is the point of a
measurement arm, and it is the arm that reproduces the defect the flip closed.

⭐ **One criterion had to be deleted along the way: `seeds=0` is not a disqualification.** The
direct/wrapper elimination *drops* a left-recursive alternative, so a rule whose every alternative is
on the cycle has nothing left to seed from. The indirect transform *clones* it with the cycle edge
sheared, so the seeds come from **under** the cyclic alternative — which is what makes a *dominator*
of a mutually-recursive set eligible at all.

⛔ **READ THAT COUNT CORRECTLY: it counts RULE ROWS, not cycles.** The detector starts a DFS from
every rule and reports any that closes back on itself, so one 12-rule cycle is printed 12 times —
once per rule that can start it. Canonicalising by rotation
(`docs/tasks/artifacts/engine_universal_services/lr_cycle_adjudication/canonicalize_lint_cycles.py`)
gives the real worklist: SystemVerilog's **30 rows are 7 distinct cycles** and `ebnf`'s **5 are 3**.
The headline is not wrong — it is answering *"how many rules are affected"*, which is the right
question for an author looking for a rule name and the wrong one for anybody sizing a fix.
⭐ `.13`'s per-cycle adjudication then measured what those 10 cost: **8 of the 10 reject text the
standard licenses** (a numeric size cast in a constant expression, a function-call cast size,
property-level implication, and two PGEN return-annotation forms the hand-written EBNF frontend
accepts), and 2 are *dead-but-covered* — the alternative is unreachable but a sibling rule derives
the same text. All four SV cast rows and both SV property rows reduce to **one edge each**, so the
fix surface is 3 knots rather than 30 cycles.

⛔ **The warning is deliberately NOT a `dead_branch` error.** A surviving *indirect* cycle does not
prove any one alternative is dead — the intermediate rules may still have non-recursive paths, so the
alternative can still parse something. Claiming deadness there would repeat, in the failing direction,
exactly the unsound verdict the always-succeeds correction above retired. What is sound, and what the
message states, is that the cycle's *left-recursive derivations* are unreachable.

⭐ **How much a surviving cycle costs you, measured — it is nothing until the cycle is the only
road.** `SV-CORPUS-GRAD.13c.2b` pinned this on the same `casting_type` cycle, all three inputs in the
same constant-expression position. ⛔ **Read the table as the PRE-FLIP measurement it is**: the
`casting_type` cycle no longer survives on SystemVerilog — it is absorbed with a call-site guard, so
the third row parses today. The table is kept because it is what *makes the general point*, and the
`at HEAD` column is what keeps it honest:

| input | what `casting_type` can match at the seed | before the flip | at HEAD |
|---|---|---|---|
| `parameter int K = int'(1);` | `simple_type` — branch 1/5 | ACCEPT | ACCEPT |
| `parameter logic [7:0] K = W'(1);` | `simple_type → ps_type_identifier` — branch 1/5 | ACCEPT | ACCEPT |
| `parameter logic [7:0] K = 8'(1);` | only `constant_primary` — branch 2/5 | **REJECT** | **ACCEPT** |

The guard fired in **all three** even before the flip: the `W'(1)` trace prints
`💥 Infinite recursion detected in rule 'constant_primary'` and then
`🏁 Rule 'casting_type' selected branch 1/5` and parses. ⇒ the cost of a surviving cycle is not that
it exists, it is that *no other alternative of the re-entered rule can match this text* — which is
why the class size (30 on SV) is a count of cycles and never a count of defects, and why sizing one
means hunting the inputs where every sibling alternative is dead. ⭐ **Only the third row ever moved,
and that is the confirmation**: the two control rows had another viable alternative all along, so a
fix aimed at this cycle must leave them exactly where they were — and it did.

That cycle used to block 2 vendored OpenTitan corpus files whose only unparseable construct was a
numeric size cast in a package parameter, priced before any fix existed by removing just the `N'`
prefix and watching both flip to `parse_full passed`. **Both now parse unmodified**, casts intact —
the prediction was *"exactly 2 rows and no fewer"*, and it flipped exactly 2. ⛔ And the grammar-tier
escape was closed by measurement, not by taste — that leaf's audit shows
`constant_primary_sv_2017`/`_sv_2023`/`casting_type` are **order-identical** to the Annex A
extraction, so hand-splitting the cycle would have traded a byte-for-byte standard transcription for
a workaround. The fix went into the engine instead, and the transcription is still byte-for-byte.

⭐ **And the diagnostic no longer hides its own findings.** This class printed `take(10)` with no
override, so 20 of SV's 30 were unreachable from the CLI at any verbosity — the sweep that found all
this had to go around the instrument. Every class now shares one print helper with a cap of 40 and a
`PGEN_LINT_DUMP_ALL=1` escape, and the truncation line names it (*"... and 12 more … (set
PGEN_LINT_DUMP_ALL=1 to print all 52)"*). A capped diagnostic with no "show all" is how a finding
hides.

⛔ **The linter reported all of this as clean**, in a message that tells a grammar author to look
elsewhere: *"is left-recursive (cycle: `select_expression -> select_expression`) — handled by PGEN's
LR elimination + runtime cycle-breaking (informational, not an error)"*. Runtime cycle-breaking does
not *handle* a directly left-recursive alternative; it **rejects** it. This is contract item 3 — *no
dead branches* — failing in the passing direction, and it is the mirror image of the `A2.3` finding
above, where the same check hard-failed a branch that was alive. A sweep of the post-elimination
gen-AST sizes the SV surface at exactly **two rules, four dead alternatives** out of 1 481
(`select_expression`, and `block_event_expression`'s `or` arm). Both are owned; the linter fix is
`GRAMMAR-WELLFORMED.A2.5`.

Two honesty rules fell out of that census and are worth carrying to any similar instrument:

- **The same falsification means different things per bucket.** The zero-directive test also flags 8
  rows deferred to the preprocessor lane, and reading all 8 refutes the exciting interpretation: they
  are excerpt-mode fixtures and unterminated-string tests whose preprocessor relevance is the *test's
  purpose*, not a directive in the text. The instrument now pairs every class with an explicit reading
  and refuses to run if a class lacks one.
- **A number in a tracked file with no gate behind it will be wrong when it is next quoted.** This
  artifact went stale within a day of being written, publishing the superseded 319-row bar after the
  Latin-1 fix had taken it to 318. The standing denominator gate that stops that recurring is
  `SV-CORPUS-GRAD.13b`.

#### When the pin table already contradicts itself

The pinned rulings are not just an override list — they are the project's accumulated reading of the
standard, and **an inconsistency among them is itself a defect**. `SV-CORPUS-GRAD.3.15` found one.

Two fixtures from the same suite use the same construct, a `begin … end` block placed where IEEE
1800-2017 A.4.2 has no production for one:

```ebnf
generate_region ::= generate { generate_item } endgenerate
generate_item   ::= module_or_generate_item | interface_or_generate_item
                  | checker_or_generate_item
generate_block  ::= generate_item
                  | [ id : ] begin [ : id ] { generate_item } end [ : id ]
```

`generate_block` is reachable only from `loop_generate_construct`, `if_generate_construct` and
`case_generate_item` — so `for (…) begin : A … end` and `if (P) begin : A … end` are legal and do
parse, while the same block sitting *directly* in a generate region or a module body has no
production at all. It is the pre-2005 "legacy generate region".

One of those fixtures was pinned `must_reject` years earlier, because its author had written
`// LRM-invalid syntax` in the file. The other was `must_accept`, counting against the graduation
bar as a parser defect — **for no reason except that nobody had written the comment.** The verdicts
differed by an upstream annotation, not by anything in the standard.

The lesson generalizes past this construct: **before adjudicating a family, search the pin tables
for the construct itself.** A contradiction already sitting in the table is stronger evidence than
a fresh reading of the clause, because it means the question was answered once and then re-asked
under a different name. Twenty-five rows across four suites and both LRM editions moved to
`must_reject` on that basis, and no parser byte changed.

⛔ **And the lane a task names is not the lane a construct lives in.** That sweep was written
parameterized by lane rather than hard-coded to the one the task was cut from. Run against the
second profile lane it surfaced six further rows, none of them among the first nineteen. A
diagnostic copied per lane only ever covers the lane it was pasted into; a parameterized one asks
the whole question.

#### When the verification cannot fail, it is not a verification

Reclassifying a family carries one specific risk, and it runs the opposite way from the "lowering
the bar" worry: **a file can reject for more than one reason.** Pin it on construct X and it leaves
the defect population for good — including the unrelated, real defect it *also* contains. So every
pin needs a per-file proof that the parser is stuck at X **and nowhere earlier**.

The trap is that this proof is trivially satisfiable. You already know every row rejects — that is
why they were in the population — so a check written as "confirm each row rejects near X" returns
N/N for any predicate loose enough to find X somewhere in the file, and reports nothing. **A checker
whose only observed outcome is PASS has not been tested; it has been run.**

`SV-CORPUS-GRAD.3.23` (nine rows of `enum [N:M] { … }`, a packed dimension with no base type, which
IEEE 1800-2017 A.2.2.1 cannot derive) is the worked example. Its instrument locates the construct's
header in **bytes** with comments and string literals blanked, runs the real probe, and requires
`furthest_position` to land *inside that header* — refusing the pin on ACCEPT, on stuck-earlier and
on stuck-later alike. Three controls run before any row verdict is printed:

| control | what it proves | what its absence would allow |
|---|---|---|
| a known-good reproducer classifies AT-CONSTRUCT | the anchor logic works at all | a detector matching nothing, reporting 0/N as N/N |
| the same reproducer with a defect **planted before** the construct classifies EARLIER | the checker can still **refuse** | rubber-stamping every row, masking second defects |
| a legal near-miss (`enum logic [2:0]`) yields zero matches | the detector discriminates | "the population" meaning every file containing the keyword |

Only the planted one exercises the refusing branch — the branch the whole argument rests on. It is
the same control the [frontend⟷meta-parser envelope
differential](gate-flow.md) uses, where a planted mutation must be caught exactly once at exactly
its index or the run aborts before publishing a number. **When every input you have yields the same
verdict, the control cannot be found; it has to be manufactured.**

⭐ **And the same question, asked of the whole population, has a decision-changing answer.** Before
cutting more construct leaves, `SV-CORPUS-GRAD.3.24` sized how much of the remaining defect signal
is *adjudicator* work rather than *parser* work — because getting that wrong in either direction is
expensive. Classifying every remaining row by the stage claim its own suite metadata makes:

| upstream stage claim | share | what it means for the burn-down |
|---|---|---|
| upstream asserts the unit **compiles** | 70 % | parser work (or a real upstream-vs-LRM disagreement) |
| upstream names a **post-parse** failure (elab / lint / type / name) | 25 % | parser work — the text parses by upstream's own testimony |
| upstream says only **"Unsupported"** | 5 % | testimony about the *tool*, not the language — supports neither verdict |
| upstream names a **lexical/syntactic** failure | 0 % | adjudicator work — and there is none left the recorded reasoning can surface |

**95 % is parser work.** The tempting shortcut — "these files are named `_bad`, they must be
negatives" — is refuted outright: not one of that population is reclassifiable from its name, and
trusting it would have injected over-acceptance across dozens of files.

⛔ **Two bounds on that number, both load-bearing.** A census of recorded reasoning inherits
whatever the adjudicator was blind to: it classifies the *derivation*, so a row derived wrongly is
classified confidently as what the adjudicator believed. And no metadata census can ever see the
case above, where upstream is a *tool* and the oracle is the *standard* — a row can carry
impeccable "this compiles" testimony and still be LRM-underivable. So the honest reading is
"nothing left that the recorded reasoning can surface", never "nothing left".

That bound is not theoretical: the three rows that *did* move in that leaf were invisible to the
census and were found by enumerating the upstream tool's own error vocabulary instead. Verilator's
stage test was a grep for the literal string `syntax error` — which its **lexer never emits** — so
one construct family carried two different verdicts depending on whether the message happened to
contain those two words. A prefix rule over the obvious `EOF in …` family would have been wrong too:
four of the ten spellings belong to the preprocessor or to a `-f` command file, not to the source
text. The rule that landed is an enumerated allowlist, and the guard now *refuses* when upstream
grows a spelling nobody has ruled on, rather than silently under-reporting.

⚠️ Two smaller habits fall out of the same leaf. A diagnosis instrument needs a *resolved* state —
one here ended with an unconditional "this is the mis-adjudication", so re-running it after the fix
produced a tracked artifact asserting a finding that no longer existed. And a tracked number whose
predicate lives only in prose is a claim, not a measurement: "71 rows with a `_bad` basename" was
reproducible two ways that disagree (64 vs 71), so the predicate now lives in code behind a control
that refuses unless it still reproduces the recorded figure.

#### When the standard's own productions contradict its own footnote

The `must_reject` test above — *"the text has no derivation in Annex A"* — assumes Annex A is
self-consistent. It is not always, and the difference between "the LRM does not license this" and
"the LRM licenses it in prose but forgot to write the production" decides whether a rejection is
correct behaviour or a defect. Getting that backwards is expensive in both directions: fix a
correct rejection and you inject over-acceptance; pin a real gap as `must_reject` and you make a
defect permanent.

`SV-CORPUS-GRAD.3.25` is the worked example. The queue slice `q = q[1:$]` is written five times in
IEEE 1800-2017 §7.10.4's own normative example block, and §7.10.1 says outright that the bounds of
`Q[a:b]` *"may be arbitrary integral expressions and, in particular, are not required to be
constant expressions."* Yet the production tree cannot derive it:

```ebnf
select              ::= … bit_select [ [ part_select_range ] ]
part_select_range   ::= constant_range | indexed_range
constant_range      ::= constant_expression : constant_expression
constant_primary    ::= …                        -- no `$` alternative
```

The deciding evidence is **A.8.4 footnote 42**: *"The `$` primary shall be legal only in a select
for a queue variable, in an open_value_range, …"* — a rule that only makes sense if a select can
contain `$`, which the productions above cannot produce. ⇒ the contradiction is *inside the
standard*, and the parser's rejection is a defect rather than fidelity.

Three habits generalise from it:

- **Look for a footnote before concluding "no derivation".** Annex A's constraints on where a
  construct is legal live in its numbered footnotes, not in the productions, and a footnote that
  presupposes a derivation is evidence the production is the transcription error. This is the
  opposite verdict from `SV-CORPUS-GRAD.3.23`, where the same question was asked about
  `enum [N:M]` and *nothing* in the LRM licensed it — so that one was pinned `must_reject`.
- **Let the annex's own asymmetries testify.** One line below `constant_range`, Annex A writes
  `indexed_range ::= expression +: constant_expression` against
  `constant_indexed_range ::= constant_expression +: constant_expression` — i.e. it *does*
  distinguish the select form from the constant-select form on exactly the `expression` vs
  `constant_expression` axis, and then has `part_select_range` share `constant_range` anyway.
  A local inconsistency with a neighbouring production is a much stronger signal than a reading of
  the prose.
- **Repair the minimum the contradiction licenses, and price the wider fix.** The tempting
  correction is to follow the evident intent and make the bounds full `expression`s. Measured, that
  also takes `v[a++ : b]` and `v[a inside {1,2} : 0]` from REJECT to PASS — over-acceptance in a
  parser whose default posture is strict-LRM. Adding `$` and nothing else keeps every non-`$` bound
  on the existing `constant_range` path, so no previously-accepted or previously-rejected input
  changes verdict. Profile gating matters here too: IEEE 1364-2005 has neither queues nor a `$`
  primary, so the new alternative is declared `@profiles: ["sv_2017", "sv_2023"]`, and the
  `verilog_2005` manifest staying byte-identical is what proves the gate held.

⭐ **And a partial fix is reported partial.** Of the seven corpus rows the tell collected, five
flipped to PASS; the other two kept rejecting with their `furthest_position` moved *deeper*, having
cleared the `$` bound and stopped at the next construct. That is progress and a new finding, not
a seven-row win — the leaf claims five and routes the rest.

#### When Annex A is not the whole standard — and the standard says so, in its own captions

The section above is about Annex A contradicting itself. There is a second, larger case: Annex A
being **silent** where the clause bodies are not. IEEE 1800's normative text is Annex A *plus* the
clauses, and PGEN's SystemVerilog grammar is extracted from **Annex A alone**
(`tools/extract_systemverilog_lrm_profiles.py`). Everything the clauses define and Annex A omits is
therefore invisible to the extraction pipeline by construction — not by oversight, but as a property
of where the input comes from.

⭐ **This is measurable without reading a word of prose, because IEEE labels it.** Each clause
reprints the syntax it discusses in a numbered box, and each box is captioned with its provenance:

```text
Syntax 10-5—Assignment patterns syntax (excerpt from Annex A)
Syntax 18-11—Scope randomize function syntax (not in Annex A)
```

In the 2017 edition, **304** boxes say *excerpt from Annex A* and **60** say *not in Annex A*.
`stimuli/sv/lrm_annex_a_gap_census.py` turns the second population into a worklist
(`docs/tasks/artifacts/sv_corpus_grad/lrm_annex_a_gap/`), and its shape is the useful part:

| bucket | 2017 | 2023 | what adjudicating it means |
|---|---:|---:|---|
| `system_task_function` | 110 | 109 | clause 20/21 — Annex A models these generically through `system_tf_call`, so the clause box is documentation rather than a gap |
| `compiler_directive` | 23 | 24 | clause 22 — the **preprocessor's** language, owned by the `systemverilog_preprocessor` family |
| `formal_semantics_metavariable` | 7 | 7 | Annex F rewriting rules (`P ::= strong ( R )`), not syntax at all |
| **`sv_source_syntax`** | **7** | **7** | ⭐ SystemVerilog *source* constructs — the only bucket a source parser owes anything to |

⇒ **294 clause-only productions collapse to a 7-row-per-edition question.** Six of those seven were
already reachable through a general Annex A rule. The seventh, `scope_randomize` (Syntax 18-11), was
not: `std::randomize(a, b) with { a < b; }` was rejected in **every expression**, because PGEN
renders `primary`'s call alternative as the postfix-chain rule its left-recursion lift authored, and
that rule's alternatives do not include `randomize_call`. The statement path and the constant path
both had it; only expressions did not.

⛔ **It is DIAGNOSED, not fixed, and the reason is worth reading.** The repair is written, measured
and *held* — `widen=6 narrow=0 shape=0` over 180 pinned checks, six third-party corpus files
`fail → pass`, zero the other way — because it costs **+1 917 021 rule entries** and
**+1 012 779 memo hits** with `committed` unchanged, and PGEN's parse-cost ratchet accepts a rise
only under a **coded invariant that arithmetically explains it**. Its three existing invariants are
identities over three totals, and none of them fits this shape. ⇒ the defect is pinned as a
`class=defect` reproducer (so the fix cannot land silently), the patch is tracked beside its leaf,
and the blocker is the named leaf that owns teaching the ratchet to express *"the rise is confined
to the sub-graph the change introduced"*. **A correctness fix does not get to trade away a
non-negotiable; it waits for the instrument that can price it honestly.**

⛔⛔ **And the first spelling of that fix broke something else silently, which is the more useful
half of the story.** Every part of `randomize_call` is optional, so the rule matches a *bare*
`randomize` — a legal user identifier, because Annex B reserves `rand`, `randc`, `randcase` and
`randsequence` and not `randomize`. Placed in the middle of `primary`'s alternatives it captured
exactly that. **No verdict moved.** The control file parsed before and after, the linter was
identical on all nine counters, and both fixed reproducers were green. The only instrument that saw
it was the **AST axis**: `shape=2`, with the typed-AST diff naming the node (`hierarchical` 4 → 3,
`scope_randomize` 0 → 1). Making it `primary`'s **last** alternative returns the control's tree to
byte-identical and is cheaper besides. ⇒ *the guard you write for the direction you do not expect to
break is the one that earns its keep*, and it is why the reproducer manifest pins **arms**, not just
verdicts.

Three habits generalise from this one too:

- **Check whether the artifact already states the property before building a detector for it.** The
  first two attempts here diffed Annex A against the clause boxes textually and produced 172
  "divergences" that were overwhelmingly PDF-conversion noise. The caption was one `grep` away.
- **Never key a census on a converted document's file names.** The PDF→markdown splitter titles
  sections from nearby lines: the 2017 Annex A holds **zero** productions in the file named for it
  and **736** in `section-41-data-read-api.md`. The clause number IEEE prints inside the caption is
  the only stable key.
- **A worklist generator must refuse rather than guess.** The census exits non-zero on any
  clause-only production it cannot attach a caption to. That is what surfaced the Annex F
  metavariables on its first run instead of shipping them as seven mystery productions.

## The decidability boundary (an honest limit)

Full reachability and language-inclusion are undecidable, so the linter only ever proves the
*decidable* forms (structural reachability, exact-duplicate and FIRST-domination shadowing,
termination, profile consistency, attribute circularity). It **never guesses** a rule is unreachable
— if it cannot prove it, the rule is presumed reachable and must be witnessed. Anything that is
neither linter-provable-unreachable nor generator-witnessable is a *loud, specific flag* on that
exact rule — "fix the constructor, or this is a subtle dead branch" — never a silent acceptance.
This is what keeps the coverage number honest: it can never be gamed by quietly reclassifying a
branch as "doesn't count."

## Where PGEN stands

The linter (`--lint-grammar`) already proves: termination, profile-orphan freedom, exact-duplicate
shadow freedom plus fixed-terminal-prefix shadow freedom in its sound (`ordered`-policy) sub-case,
**structural reachability** ("no unreachable rules", multi-entry-aware), and **no undefined
references** — all hard gates — plus **attribute non-circularity**, which holds by construction
(the annotation language is synthesized-only).

The **undefined-reference** gate (`undefined_references=N (error)`, since
`UNDEFINED-REF-DIAGNOSTICS.2`, 2026-07-06) is the *other half* of "no useless symbols": a rule that
references a rule that is never **defined**. Before it, codegen silently synthesized a
never-matching stub for such a reference — the grammar compiled clean and every parse rejected at
`furthest_position=0` with nothing pointing at the cause (a real session-#47 incident: a suite
grammar accidentally omitted its `word` rule). Now `--lint-grammar` names the exact referencing
rule and missing name, and `--generate-parser` additionally prints an unconditional warning at the
moment it emits a stub. Two deliberate design points: the check runs against the **unfiltered**
grammar (codegen always compiles the *full* grammar — profile selection is a runtime guard — so
`@profiles`-gated definitions deliberately stripped from a filtered lint view must not read as
dangling), and the allowlist of intentionally-undefined names is **codegen's own native-builtin
set** (`builtin_any_char`, `builtin_ascii_char`), consumed
from the single `NATIVE_UNRESOLVED_REFERENCE_BUILTINS` constant and locked to the dispatch by an
oracle test — the linter can never drift from what codegen actually synthesizes.

That coupling has a sharp edge worth stating plainly, because it cost a whole leaf's evidence
(`LANG-CAPABILITY-AUDIT.10.1`): **every name on that list is also removed from this check's sight.**
Sharing the const is what stops linter and codegen drifting apart, but it means allowlisting a name
*for codegen* necessarily blinds the diagnostic *to that name* — so `undefined_references=0` says
"no dangling reference **outside the allowlist**", not "this grammar is sound". At the time of that
audit `grammars/ebnf.ebnf` reported 0 while carrying three live references to a rule nothing
defines.

**All three non-primitives are now gone, and the two statements have converged.** `true` and
`false` compiled to matchers that always succeeded and consumed nothing while being invisible
here; both were removed in `LANG-CAPABILITY-AUDIT.10.4` (measured on one probe grammar:
`undefined_references` 0 → 2, with the linter naming both). `semantic_annotation` was the third:
it compiled to an `@`-to-end-of-line slurp that existed only to stand in for the meta-grammar's
broken `include`, and it was a *correctness ceiling* as well as a blind spot — a line-bounded
matcher cannot express the multi-line `@dispatch: { … }` payload, which is what held self-hosting
at 11/12 (see the self-hosting section below). `LANG-CAPABILITY-AUDIT.10.2` gave `ebnf.ebnf` its
own `semantic_annotation` rule and `.10.3` removed the allowlist entry and the synthesized
matcher, measured on the same probe grammar (`undefined_references` 2 → 3, the linter naming it)
and — the sharper oracle — leaving `generated/ebnf.rs` **byte-identical**, which is what proves
the fallback was genuinely unreached rather than merely believed to be.

The list is now **two names**, both `builtin_`-prefixed, and beside it the family `builtin_unicode_<CATEGORY>`
(`ENGINE-UNIVERSAL-SERVICES.144`), whose suffix is checked against the Unicode Standard's categories: `builtin_unicode_Letter`
is reported like any undefined name, and the message shows the form that exists. The standing rule is that a name goes
on it only when it genuinely is a codegen primitive — never to quiet a diagnostic. The payoff is
that `grammars/ebnf.ebnf` still reports `undefined_references=0`, but now *because the grammar is
sound* rather than because a name was allowlisted — a distinction the check could not previously
make about itself.

It *also* observes — but no longer as a *verdict* — an **earlier alternative that always succeeds**.
In an ordered choice `a | b`, if `a` can never fail (it is `e?`, `e*`, an all-optional sequence, or a
reference to such a rule), a *pure* PEG would commit to `a` and leave `b` unreachable. PGEN once
gated on exactly that reasoning; the 2026-07-05 audit (see the Correction under the worked example)
found it **unsound for PGEN's backtracking / longest-match engine** — after `a` succeeds by matching
*empty* and then fails downstream, the engine re-enters `b`, so `b` is *live*. It flagged
proven-live branches (the `interconnect` port form) as dead. So as of **A2.2** the always-succeeds
*shadowing verdict was removed*: it no longer emits a "shadowed/unreachable" finding and there is no
gate-promotion path. What survives is a **non-verdict note** — `--lint-grammar` reports
`always_succeeds_alternatives=N (note)` and prints each as a `[note]` that says explicitly *"not a
deadness verdict"* — because a nullable earlier alternative is still a genuine grammar smell (it was
the tool that surfaced the dropped-delimiter extraction bugs above). On SystemVerilog the former 8
always-matches *warnings* are now 6 informational *notes*; every fully-certified grammar is at 0.
(This is distinct from nullability — a lookahead `&e`/`!e` consumes nothing but *can* fail, so it
never triggers the note; no false positives on that axis.)

A note on what is **left out on purpose:** the *general* "FIRST-set domination" heuristic — "if
everything `b` could start with, `a` could also start with, then `b` is dead" — is **unsound for
PEG** and is intentionally not implemented. `a` might match the first token and then fail later, in
which case PGEN *does* backtrack and try `b`, so `b` is live. That is the *same* argument that
retired the always-succeeds verdict. Implementing either as a verdict would falsely accuse live
branches of being dead — the opposite of an honest linter.

The same argument caught one more verdict — **fixed-terminal-prefix itself** (**A2.3**,
2026-07-07). The classical claim "`a | a b` — the earlier alternative is a fixed-terminal prefix of
the later, PEG commits, so `a b` is dead" implicitly assumes a *first-success-commit* selection
semantics. PGEN's tournament has three (`@branch_policy`): the **default `longest_match`** tries
*every* alternative and keeps the longest match — the parse harness proved the engine **selects**
the supposedly-dead later alternative on `a | a b` over input `ab` (its own trace:
`🏁 selected branch 2/2 … branch_policy=longest_match`) while the old unconditional verdict
hard-failed the same live grammar. `priority_first` likewise lets a later alternative win. Only
`ordered` genuinely commits to the first success. So the fixed-prefix verdict is now
**policy-conditional**: it fires (and hard-gates, with its proof certificate) only for a rule whose
effective `@branch_policy` is `ordered` and which carries no branch-phase `@predicate` (a branch
predicate can block the earlier alternative after it matches, reviving the later one). Under
`longest_match`/`priority_first` the pattern is the normal longest-match idiom — live, correct, and
deliberately not even a note. The certificate checker re-derives the policy condition too: a
fixed-prefix certificate presented for a `longest_match` rule is *rejected as false*, not
re-verified on structure alone.

The **exact-duplicate** verdict turned out to hide the *same* assumption (**A2.4**, 2026-07-07). "The
later of two identical alternatives is unreachable" is true only if the earlier twin always beats it —
and in PGEN's tournament that depends on the tie-break. The parse harness proved three ways the engine
**selects the later twin** on `r := "a" | "a"` over input `a` (each its own `🏁 selected branch 2/2`
trace): under **`@associativity: right`** an equal-length/equal-priority tie picks the *later* branch;
under a **later-higher `@priority`** the later twin wins outright (priority is compared before
associativity); and under **`@deterministic_group`** the tournament's evaluation order is *rotated* by a
group-keyed offset, so which twin is the incumbent flips. A fourth case, **`@associativity: nonassoc`**,
is subtler: equal-priority twins *always* tie, and a nonassoc tie **fails the whole choice** — so neither
twin is ever selected (the twins *reject* the very input their body matches, while the deduplicated
control accepts it). The later twin is still unreachable there, but *removing one duplicate would change
acceptance* (the survivor then wins), so that verdict carries its own message — "restructure
deliberately," not "merge or remove." The duplicate verdict (and its proof certificate) now reads the
rule's effective `@associativity` / `@priority` / `@deterministic_group` — through the **same** shared
resolver codegen's tournament uses, so the two can never drift — and fires only where the earlier twin
provably wins (or the nonassoc tie provably fails the choice). A2.4-D also tightened the A2.3
fixed-prefix condition: partition rotation reorders `ordered` first-success too, so that verdict now
additionally requires no `@deterministic_group`.

So the *gating* shadow forms are: **exact-duplicate** (where the earlier twin provably wins the
tie, or a `nonassoc` tie provably fails the choice) and **fixed-terminal-prefix under `ordered`**
(no branch-phase predicate, no partition rotation).

On the **well-*defined*** layer, all three axes are now enforced. Attribute non-circularity holds by
construction (synthesized-only annotations). Attribute completeness for synthesized attributes (`$N`)
is a hard validation error (above). And data-dependent **binding-before-use** is now checked: every
fact a `@predicate` consults must be establishable by some `@emit_fact`. Its sound, decidable core —
a consulted fact-*kind* that nothing ever emits — is a hard gate: `has_fact`, `lacks_fact`,
`fact_attribute_equals`, and `fact_count_at_least` all read the exact store `@emit_fact` populates, so
consulting a kind with no producer means the predicate can never be satisfied (the rule is dead, or
the kind is a typo). The check enumerates emitters across every annotation surface (so none is missed)
and only flags *literal* consulted kinds (a dynamic kind is skipped, never falsely accused). As with
the FIRST-domination exclusion, the *undecidable* refinement — proving a fact is established **earlier
in some actual parse**, not merely somewhere — is left out on purpose; the kind-existence core is the
sound part. With this, **the linter proves the decidable core of every axis in the contract above.**

On the **constructive side**, the generator's coverage measurement is now **deterministic**: the
generation budget was changed from a wall-clock timeout to a fixed step counter, so a seeded run
produces the *same* residual every time. That matters because a *completeness* number that wobbled
run-to-run could never be driven to a hard zero — it has to be a stable signal first. With that in
place, the static proof (linter) and the constructive proof (generator) can finally be compared on
equal, reproducible footing. The design rationale and ordered build plan live in the
`GRAMMAR-WELLFORMED` task tree.

### What the deterministic number then revealed

Making the measurement stable was worth doing for its own sake, but the first thing a trustworthy
number bought was an honest diagnosis. Applying the attribution rule above to SystemVerilog's
closed-loop residual (`SV-EXH-PROOF.7.4.6.8`) produced three results worth recording, because each
is the *opposite* of what the campaign had been assuming.

**The failure mode that dominated for months is gone.** Every earlier attempt to drive the residual
down was fighting generation *timeouts* — 91–99 % of uncovered targets. Under the deterministic
step budget, together with a backtrack-free witness constructor and an allocation fix, that class
measures **zero**. What remains is a different thing entirely: a witness *was* generated, without
error, and the target still was not credited. The work changed shape, so the tools aimed at the old
shape stopped being the right ones.

**The residual is not a fog — it is three named defects.** The remaining targets partition exactly
and totally, and near-identically across both LRM profiles, into: the transitive cone of one rule
(`property_expr`, the SVA property cascade); inner ordered choices sitting under an optional or
repeat group that never expands; and one store-gated rule whose predicate cannot be satisfied from
an empty semantic store. That is the attribution rule doing its job — a bounded ticket list, not a
shrug. Notably the largest class is *one* defect wearing forty faces: in the rule at its centre,
every alternative that re-enters the recursion cycle is uncovered and every alternative that does
not is covered, with no exceptions in either direction.

**And a completeness number nobody is allowed to accept can still drift.** The residual rose while
the lane was parked, because the gate *reports* it and never *compares* it: the count is echoed into
the summary and comparison stops there, and an uncovered target makes a family "Mostly Done" rather
than making the gate fail. So a grammar change can add coverage obligations faster than they are
discharged and every gate still passes. This is the same lesson the project keeps relearning about
instruments — **an instrument that reports without refusing will eventually report something false**
— and the fix is the two-sided ratchet PGEN already uses elsewhere: fail above the pinned ceiling
*and* fail below it, so wins are banked instead of quietly lost.

### EBNF self-hosting: the meta-grammar models itself

The EBNF *meta-grammar* (`grammars/ebnf.ebnf`) is held to the same gen↔parse duality as every
parser family: the parser generated *from* it (`generated/ebnf.rs`) must be able to parse the very
grammar files PGEN ships. Every EBNF-format construct a shipped grammar uses — per-branch return
annotations, the `**` flatten-spread, dotted `$ref` property access, the `::N*` extraction-spread,
`null` literals, and so on — must therefore be modelled *in* `ebnf.ebnf`, or the generated EBNF
parser cannot self-parse that grammar. This is the EBNF meta-grammar lockstep rule: a new EBNF
feature is not "done" until it is also expressed in the meta-grammar.

**The generator asks the meta-grammar every time.** Whoever runs PGEN on a grammar file gets two readings: the reader written by hand
makes what the generator works on, and the parser generated from `ebnf.ebnf` reads the same file and every file that it includes. If that parser
refuses one, no parser is generated, and the message names the file, the line and its text. Until 2026-12-16 this was a warning, and two of the
tracked grammars, `regex` and `systemverilog_preprocessor`, were refused under it unnoticed.

**A gate compares the two readings.** An accept or a refuse says that the meta-grammar *reads* a grammar; it does not say that it reads it the *same
way*. So `make -C rust SHELL=/bin/bash ebnf_frontend_dual_run_gate` brings the tree of the generated parser into the token list of the hand-written reader
and compares them token by token, text included, over every grammar file of the repository. One differing token fails the gate. On 2026-12-16:

| | |
| --- | --- |
| grammar files compared | 15, and every file they include |
| tokens, the largest file | 17,846 (`systemverilog`) |
| differing tokens | 0 |
| constructs the comparison cannot map | 0 |

Three files under `grammars/` are not compared because they are no PGEN grammars: the `*_lrm_extracted.ebnf` files hold the productions of the
IEEE standards in the notation of those standards, and both readers refuse them.

Each run first proves that the comparison works: a small grammar with every construct must come out equal, and the same grammar with one planted error
must come out with exactly that error. If either control fails, no number is printed.

**What it was before, and what moved it.** From July to December 2026 eight of fourteen grammars differed, and the gate held one allowance per grammar,
from 2 rows (`json`) to 1,399. Eight causes were behind them, all in the meta-grammar or in the comparison:

| Cause | What a reader of the file was told |
| --- | --- |
| an `@` line was read into the rule **above** it | the annotation steers the wrong rule |
| trailing letters were read as the options of a regex literal, across white space | `/x/ members` refers to a rule `embers` |
| `[> … ]` lines were read as optional elements | a follow restriction is part of the rule |
| `@30%` was read behind an element only | a weight before an alternative is an error |
| the template of a return annotation was defined a second time | `$1 + $2` is allowed and `$1[$2]` is not |
| a comment inside a return annotation was kept in its text | the comment is part of the template |
| an `include` directive was read as a file of its own | nothing about the included rules |
| text that no rule of the notation reads was skipped | nothing at all |

The last one was a defect of the hand-written reader: `a := b % c` gave a rule `a := b`, without a message. It is refused now, with the place
(`EBNF-FRONTEND-SILENT-TRUNCATION.7`, `.8`).

The report lists at most 40 differences; `PGEN_ENVELOPE_DUMP_ALL=1` lifts that cap.

> ⛔ **This number went DOWN before it came back, and both moves were the measurement getting
> honest.** From 2026-06-25 (`GRAMMAR-WELLFORMED.H.14.3`, release `1.0.147`) this chapter
> published **12/12**. `LANG-CAPABILITY-AUDIT.10.5` measured that claim and found it false:
> `grammars/ebnf.ebnf`'s `single_quoted_string` regex opened a `'` and **never closed it**, so a
> lone quote swallowed input to the next `'`/`\` — across newlines. `regex.ebnf:1048`'s
> `class_safe_special` is written in **29 single-quoted terminals**, not one of which the broken
> rule could close, so the parse desynchronized there and ate the two multi-line `@dispatch`/
> `@dispatch_table` payload blocks 200 lines further down — and the parser reported a clean parse
> over all 157,319 bytes. The twin rule one line above (`double_quoted_string`) always had its
> closing quote and always rejected the same shapes — which is how the typo was pinned. Closing
> the quote dropped the honest count to **11/12** and named the real gap: **the meta-grammar
> could not express a multi-line annotation payload**, because `ebnf.ebnf` defined no
> `semantic_annotation` rule at all and codegen substituted an `@`-to-end-of-line slurp.
>
> ✅ **`LANG-CAPABILITY-AUDIT.10.2` closed that gap and the count is 12/12 again.** `ebnf.ebnf`
> now defines `semantic_annotation` itself, as a **delimiter with an opaque payload** — `@` +
> name + `:` + either a brace-balanced body (which may span lines and nest) or the rest of the
> line. That mirrors what the authoritative hand-written frontend already does
> (`ebnf_frontend.rs:1410` finds the top-level colon and carries the payload as an opaque
> `String`), and it leaves the payload's real specification where it belongs — with the
> annotation parsers. ⭐ The general lesson, and the reason it is written here rather than buried
> in a task tree: **a proof surface that cannot fail is not reporting, it is agreeing** — the
> `regex` row of `ebnf_frontend_dual_run_gate` was green *because of* a defect, and only removing
> the defect could say so.

## Extending: adding a new annotation tag-kind

Profile tags (`@profiles`) are the first *tag-kind* whose values **compose across rule references**
— a rule present under a profile must be *satisfiable* under it (else it's an orphan), and the
linter both checks that and suggests the derived minimal fix. The composition machinery is written
to be **tag-agnostic**: a tag-kind is defined by four things — its value domain, its composition
algebra (how a sequence/alternation/quantifier/reference combine the tag), its consistency
invariant, and its resolution policy. A second tag-kind plugs in by following the same shape — a
*derive* function (cf. `derive_rule_profiles`) and a *check* function (cf. `detect_profile_orphans`)
over the AST, wired into the linter — with no rewrite of the existing checks. The concrete recipe
and the worked `@profiles` instance live in the composition-doctrine decision record; a generic
runtime registry is deliberately deferred until a second real tag-kind exists (so the abstraction is
extracted from two instances, not guessed from one).

## Sources

- B. Ford, *Parsing Expression Grammars: A Recognition-Based Syntactic Foundation*, POPL 2004.
- S. Medeiros et al., *Left Recursion in Parsing Expression Grammars*, 2012.
- Hopcroft & Ullman, *Introduction to Automata Theory* — reduced grammars / useless symbols.
- D. Knuth, *Semantics of Context-Free Languages*, 1968; Jazayeri, Ogden & Rounds, *The
  intrinsically exponential complexity of the circularity problem for attribute grammars*, CACM 1975.
- T. Jim, Y. Mandelbaum, D. Walker, *Semantics and Algorithms for Data-Dependent Grammars*, POPL 2010.
