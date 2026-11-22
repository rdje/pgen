# Diagnostic & Debug Toolbox

> **Read this BEFORE investigating any `UNKNOWN`, rejected parse, reach gap, or
> "why isn't this witnessed" question.** PGEN ships a deep, self-explaining debug
> surface. The standing rule (director directive, 2026-06-22) is that you reach
> for these tools **systematically and first** — never eyeball a grammar, never
> guess a root cause, never offer a strategy menu before the toolbox has shown
> you the exact mechanism and location. If the existing tools cannot surface the
> WHY and WHERE, the next step is to *build* a tool — not to speculate.

This chapter is the **master index** of every diagnostic capability. The
parser-level surface (trace levels, call-count dashboard, furthest-position) has
its own deep chapter — [Debugging With `parseability_probe`](parseability-probe-debug.md).
This chapter adds the surfaces that one does *not* cover: the **certificate-coverage
`UNKNOWN` diagnosis workflow**, the reach-path dump, the witness-pass knobs, and
the generation-input / memo observability.

---

## Debug toolbox at a glance

| I want to know… | Tool | One-liner |
|---|---|---|
| Does a file parse? Where does it fail? | `parseability_probe --parse` | `parseability_probe --parse <g> f --profile P` (every family's error carries `furthest_position` — the deep locus, not the shallow one; see [the chapter](parseability-probe-debug.md#furthest-position-error-diagnostic)) |
| What AST did the parse produce? | `--parse-dump-ast-pretty` | `parseability_probe --parse-dump-ast-pretty <g> f out.json --profile P` |
| **Does a SystemVerilog file parse AFTER PREPROCESSING — and what does a macro-heavy corpus suite read through the pipeline?** | `--preprocess` / the pipeline lane | `parseability_probe --parse systemverilog f --profile sv_2017 --preprocess --include-dir D…` (a rejection carries `[origin=FILE:LINE:COL]`, exit 3 = the preprocessor refused); for a suite `stimuli/run_pipeline_lane.sh <suite>…` then `stimuli/sv/pipeline_vs_raw.py` → `stimuli/sv/characterization/pipeline_characterization.md` (TOOLBOX §1.1b) |
| Which rules dominate a slow/stuck parse? | `--dump-rule-call-counts` | `parseability_probe --parse <g> f --dump-rule-call-counts 20` |
| Why did a `@predicate` reject a branch? | semantic trace | `PGEN_TRACE_VERBOSITY=debug parseability_probe --parse <g> f --trace-rules <rule>` |
| **Is a (regex) reject grammar-owned or validator-owned (load-bearing)?** | the message-source probe | `parseability_probe --parse regex f --profile pcre2` → classify by the reject MESSAGE (see [below](#is-a-reject-grammar-owned-or-validator-owned-the-message-source-probe)) |
| **What is the cert-coverage proof/witness/`UNKNOWN` split?** | `--report-certificate-coverage` | `ast_pipeline g.ebnf --report-certificate-coverage --grammar-profile P --entry-rule R --count 40 --seed 0` |
| **Union cert-coverage across entries/profiles (certify a rule witnessed-or-proven in ANY supported config)?** | `--cert-union-config` | append `--cert-union-config <entry>[:<profile>]` (repeatable) to the cert command → extra `CERTIFICATE-COVERAGE-UNION:` line |
| **The FULL list of `UNKNOWN` rules (not the truncated 25)?** | `PGEN_CERT_COVERAGE_DUMP_ALL=1` | prefix the cert command |
| **WHY each `UNKNOWN` rule failed to witness (the forced sample + verdict)?** | `PGEN_CERT_COVERAGE_DEBUG_PROBES=1` | prefix the cert command → `[plannable-probe]` lines |
| The reach path (BFS hop chain) the planner installs for a target? | `PGEN_REACH_PATH_DUMP=1` | prefix any generation/cert command |
| **The plan forced branch N — did the render OBEY, or fall back to a sibling silently?** | `PGEN_REACH_FORCED_OVERRIDE_DUMP=1` | prefix any generation/cert command → `[forced-override]` lines |
| **Which residual `UNKNOWN`s are profile-excluded by construction (vs genuine)?** | `PGEN_CERT_RESIDUAL_CLASSIFICATION=1` | prefix the cert command → `RESIDUAL-CLASSIFICATION` block |
| Is an `UNKNOWN` a dead rule, a reach gap, or a store-gate rejection? | the 3-step protocol below | dump-all → debug-probes → semantic trace |
| The normalized grammar IR the generators consume? | `--dump-gen-ast` | `ast_pipeline g.ebnf --generate-parser --dump-gen-ast gen.json …` |
| Static well-formedness (LR / non-terminating / shadowing)? | `--lint-grammar` | `ast_pipeline g.ebnf --lint-grammar` (add `PGEN_LINT_DUMP_ALL=1` to print every finding of every class) |
| `left_recursion_unhandled=N` — which rule absorbs the chain, and what does it cost? | `--report-indirect-lr-plan` | `ast_pipeline g.ebnf --report-indirect-lr-plan` |
| Packrat memo hit/miss statistics? | `PGEN_REPORT_MEMO_STATS=1` | prefix a parse/generate command |
| Why did the recursion ceiling refuse, in BYTES? | `PGEN_REPORT_STACK_PROBE=1` | prefix a parse command |
| EXACT per-rule entry counts for a parse (machine-readable JSON)? | `--dump-rule-entry-counts-json` | `parseability_probe --parse <g> f --dump-rule-entry-counts-json c.json` |
| How much parse work is DISCARDED (failed speculation), per rule? | `--dump-rule-outcome-counts-json` | `parseability_probe --parse <g> f --dump-rule-outcome-counts-json o.json` |
| **Did the whole SV parser get SLOWER — and would anything have told me?** ⛔ never answer with an ad-hoc timing script against a remembered number | the parse-cost **ratchet** (doctrine `PARSE-COST-RATCHET`) | `bash scripts/check_parse_cost_ratchet.sh` (~2 s identity tier, five arms) · `make -C rust sv_parse_cost_ratchet` (~2.5 min) |
| **WHERE does the parse time actually go?** ⛔ no counter can answer this — they all route to the PROTOCOL graph, and a production parse runs the FUSED one | `/usr/bin/sample` on a BARE parse | `parseability_probe --parse systemverilog big.sv --profile sv_2017 &` then `/usr/bin/sample $! 4 1 -f prof.txt` |
| **Two generated parsers differ by N bytes — what moved?** ⛔ ask FIRST whether both were written through the same `-o` spelling | normalise the embedded output path | `LC_ALL=C sed 's\|\.\./generated/<fam>_parser\.rs\|generated/<fam>_parser.rs\|g' armA.rs > armA_norm.rs` then compare sha256 (see [below](#comparing-two-generated-parsers)) |
| Which rules a derived DFA scanner could fuse + the measured ceiling? the choice-site / merged-choice surface? | `--report-fusibility-census` | `ast_pipeline g.ebnf --report-fusibility-census [--fusibility-entry-counts c.json] [--fusibility-outcome-counts o.json]` |
| **A rule whose whole body is a whitespace terminal is `UNKNOWN` with `parsed=true` — is the LAYOUT SKIP eating it?** | `--report-layout-owning-terminals` | `ast_pipeline g.ebnf --report-layout-owning-terminals` → the closed population of terminals that own their leading layout, HIR-derived (⛔ a text sweep for `\s` misses `[ \t\r\n]+` and `\r?\n`) |
| **Does a DIALECT PROFILE accept something its LRM never defined?** ⛔ a different question from *"is the profile COHERENT"* — the coherence half (`profile_orphans=0`) is gated on every commit and the faithfulness half was checked only by a curated sample | the keyword-faithfulness census | `python3 stimuli/sv/v2005_keyword_faithfulness_census.py` → the CLOSED population of IEEE-1800-only keywords a `verilog_2005` parse can reach, three probe legs per row (see [below](#is-a-dialect-profile-faithful-to-its-standard)) |
| **Does every LRM keyword ENUMERATION still carry ALL its members in the shipped grammar?** — a dropped alternative resolves every name, witnesses every rule that exists and hides from the corpus until a file spells it; `net_type` shipped 10 of 12 for the grammar's whole life | `stimuli/sv/lrm_keyword_enumeration_census.py` — [the keyword-enumeration membership census](#does-every-lrm-keyword-enumeration-still-carry-all-its-members) | `python3 stimuli/sv/lrm_keyword_enumeration_census.py` (gate mode; `--self-test` fires 13 arms) — 289 members over 97 productions, three editions, 0 missing at HEAD, a RED control that replays the founding defect |
| **Does the clause number I am about to publish actually contain the line I am citing?** — the fourth, unchecked measurement in every conformance claim; `SV-CORPUS-GRAD.13p` shipped seven wrong clause labels on seven correct quotations | `stimuli/sv/lrm_clause_citation_census.py` — [the LRM clause-citation census](#does-the-clause-number-i-cited-actually-contain-the-line-i-cited) | `python3 stimuli/sv/lrm_clause_citation_census.py` — registered doctrine `LRM-CLAUSE-CITATION`, 0.43 s over 440 files, structural binding with NO allowance list and no filename trust, 18 ground-truth pairs every run, `--self-test` fires a RED control per rule on its own synthetic subject |
| Witness-pass tuning (A/B, budget, ordering)? | `PGEN_WITNESS_*` | see [witness knobs](#witness-pass-knobs) |

> Build note: cert-coverage and any `.ebnf`-direct mode need the debug binary
> built `--features "generated_parsers ebnf_dual_run"`. `parseability_probe` is the
> release binary built `--features generated_parsers`.

---

## The systematic `UNKNOWN` diagnosis protocol

A certificate-coverage `UNKNOWN` means a rule is neither proven-unreachable nor
witnessed-reachable. There are exactly three causes, and **three tool steps tell
them apart with zero guessing.** Run them in order.

### Step 0 — get the honest number and the full list

```bash
PGEN_CERT_COVERAGE_DUMP_ALL=1 \
  ./rust/target/debug/ast_pipeline grammars/systemverilog.ebnf \
  --report-certificate-coverage --grammar-profile sv_2017 \
  --entry-rule systemverilog_file --count 40 --seed 0
```

The summary line is authoritative:

```
CERTIFICATE-COVERAGE: grammar='systemverilog' ... total=1300 witness=1244 UNKNOWN=55
  (sample_parse_failures=0, proof_reverify_failures=0)
```

`PGEN_CERT_COVERAGE_DUMP_ALL=1` prints **all** `UNKNOWN` rules (the default report
truncates to "25 of N shown") plus the `WARNING ... NO reach path from the entry`
list — the dead-rule candidates. **Always confirm determinism** by re-running at
seeds `0`, `7`, `42`; a number that wobbles is a non-deterministic-metric bug, not
a coverage result.

### Step 1 — see WHY each `UNKNOWN` failed to witness

```bash
PGEN_CERT_COVERAGE_DEBUG_PROBES=1 \
  ./rust/target/debug/ast_pipeline grammars/systemverilog.ebnf \
  --report-certificate-coverage --grammar-profile sv_2017 \
  --entry-rule systemverilog_file --count 40 --seed 0 \
  > /tmp/probe.txt 2>&1
grep "rule='known_unscoped_covergroup_type_identifier'" /tmp/probe.txt
```

Each targeted rule emits a `[plannable-probe]` line:

```
[plannable-probe] rule='known_unscoped_covergroup_type_identifier' \
   parsed=false witnessed_target=false sample="localparam \foo \foo ;"
```

Read the two flags:

| `parsed` | `witnessed_target` | Meaning | Cause class |
|---|---|---|---|
| `true` | `true` | Witnessed — not in the residual | (OK) |
| `true` | `false` | The forced sample parsed but routed through **other** rules | **three different causes — see below** |
| `false` | — | The forced sample **did not parse at all** | malformed forced sample (often a store-gate rejection) |

⛔ **`parsed=true witnessed_target=false` is not one cause, and calling it "a reach gap" is how a
wrong diagnosis gets written down confidently.** The sample tells you where generation *ended up*; it
never tells you what the plan *asked for*. Always run the reach-path dump (below) before concluding:

| What the hop dump shows | Cause | Where the fix lives |
|---|---|---|
| chain missing, short, or routed through the wrong carrier | **plan-side** — a genuine reach/routing gap | the reach planner |
| chain complete but a hop lands in a branch the **profile** cannot render | **plan-side, profile-specific** — the planner steered into an alternative holding a profile-removed *mandatory sibling*, so the renderer could never execute it | cross-check the hop's branch against `--dump-rule-profiles`' `branch_satisfiable_under` |
| chain complete and correct, sample ignores it | **render-side** — generation *was* steered and then failed, and `generate_or`'s forced-first-**with-fallback** silently rendered a sibling | whatever made the forced descent fail (a re-firing forced quantifier, a depth budget) |
| sample renders the target construct correctly, still not witnessed | **parser-side** — the parser never *commits* to the target, typically a longest-match sibling spanning the same syntax | the grammar shape, or seed selection in the witness planner |

The last row is easy to misread: use `--parse-dump-ast-pretty` and check the discriminator `kind`,
because rule **entry** counts will show the target entered (speculatively) and tell you nothing.

The profile row was added after it was measured: under `verilog_2005` the planner routed
`kw_macromodule_df04b866` through `module_declaration_sv_2017`'s implicit-port alternative, whose
mandatory `.*` that profile removes, while two live sibling routes to the same target both accepted.
The planner now **prefers** a renderable route and falls back only when there is no other — so a dump
that still shows a dead branch means the target is reachable *only* that way, which is itself the
answer. Two of these can also stack: fixing the plan there left the same rule unwitnessed for a
*different*, render-side reason, so re-run the dump after every fix rather than assuming one cause.

Aggregate the whole pass to see the dominant failure mode:

```bash
echo "parsed=false:                    $(grep -c 'parsed=false' /tmp/probe.txt)"
echo "parsed=true witnessed=false:     $(grep -c 'parsed=true witnessed_target=false' /tmp/probe.txt)"
echo "parsed=true witnessed=true (OK): $(grep -c 'parsed=true witnessed_target=true' /tmp/probe.txt)"
```

### Step 2 — for a `parsed=false` rule, get the exact rejection

Feed the **forced sample** from Step 1 straight through the parser with the
semantic trace scoped to the suspect rule:

```bash
printf 'localparam \\foo \\foo ;\n' > /tmp/s.sv
PGEN_TRACE_VERBOSITY=debug ./rust/target/release/parseability_probe \
  --parse systemverilog /tmp/s.sv --profile sv_2017 \
  --trace-rules known_unscoped_covergroup_type_identifier 2>&1 | grep -iE "🚫|has_fact|fact_attribute|NEGATIVE"
```

The trace names the rejection exactly:

```
🚫 Rule 'known_unscoped_covergroup_type_identifier' rejected by post predicate
   'fact_attribute_equals [type_name, "\foo", declaration_family, covergroup]'
   ↪ NEGATIVE: 3 facts of kind 'type_name' exist (none matched name "\foo")
```

That is a **store-gate rejection**: the witness sample used `\foo` as a type
without a prior declaration that emits the `type_name`/`covergroup` fact the gate
requires. (See [The Semantic Store](semantic-store.md) and the
`@predicate`/`@emit_fact` directives in the [Annotation System](annotation-system.md).)

### Interpreting the three causes

| What Step 1/2 showed | It is a… | What to do |
|---|---|---|
| `WARNING ... NO reach path from the entry` (Step 0) | **dead-rule candidate** — unreachable from this entry (often belongs to another entry, e.g. `library_text`) | adjudicate via `--lint-grammar`; not a generation bug |
| `parsed=true witnessed_target=false` | **reach/routing gap** — the planner reaches the context but routes through a sibling | a reach-planner / grammar-shape fix |
| `parsed=false` + a `🚫 rejected by post predicate` trace | **store-gate rejection** — the gate's precondition fact was never generated | store-aware witness generation (declare-then-use), the `STORE-AWARE-GEN` lane |
| `parsed=true witnessed_target=false`, the hop chain is correct, and the target's whole body is a whitespace-only terminal | **layout-shadowed** — the skipper consumed the bytes before the rule was offered them, so nothing was routed anywhere; the tell is a typed AST spanning `0..0` on a whitespace-only input | run `--report-layout-owning-terminals`; if the rule is listed `[layout-owning]` the guard already covers it and the residual is elsewhere (`GRAMMAR-WELLFORMED.H.16.4a`) |

This protocol replaces eyeballing the grammar. It is mandatory before proposing
any fix for an `UNKNOWN`.

---

## Is a reject grammar-owned or validator-owned? The message-source probe

Most PGEN parsers drive acceptance **entirely** from their generated parser. One
family — **regex** — additionally runs an out-of-band *compile-contract validator*
(`validate_regex_compile_contract`, `rust/src/regex_compile_validation.rs`) **after**
the generated parser accepts, to reject a handful of PCRE2-invalid patterns the
grammar does not yet reject on its own. Why that validator exists, and why it is
being migrated away one check at a time, is
[THE EBNF IS THE SINGLE SOURCE OF TRUTH](quality-and-closure-model.md#-the-ebnf-is-the-single-source-of-truth-for-the-accepted-language);
its regex-specific reference (architecture, the remaining check families, the
migration roadmap) is the regex parser book's **The Compile-Contract Validator**
chapter.

The registry runs the two layers **in series** (`parser_registry.rs` calls
`parse_full_regex()` first, then — only if the grammar accepted — the validator). That
ordering makes the **rejection message name its own source**, and a one-line probe
reads it off with zero guessing:

| What you observe | Who rejected | Meaning |
|---|---|---|
| exit `0` | nobody | **ACCEPT** — grammar and validator both passed |
| `Parser did not consume full input …` | the **grammar** | **GRAMMAR-reject** — the validator was never reached (it is *shadowed* / dead for this input) |
| any other message (e.g. `… character class …`, `unknown POSIX character class name`) | the **validator** | **VALIDATOR-reject** — the grammar *accepted* and only the validator rejected → the reject is **load-bearing** |

**"Load-bearing" is the pivotal concept.** A validator-owned reject is load-bearing
precisely because *deleting the validator would make that input **accept*** — the
grammar alone does not reject it. That is the exact test the EBNF-source-of-truth
migration turns on: the capstone that deletes the validator is safe only once *every*
load-bearing reject has been re-encoded in the grammar. (A session #72 measurement
found 8 check families / 54 hand-writable inputs still load-bearing — recorded in the
decision `project_regex_validator_deletion_blocked_load_bearing`.)

### Running the probe

The release `parseability_probe` embeds the current grammar **and** applies the
validator, so it is the single authoritative command. Feed each candidate pattern as a
file and classify by the message — do this on **both** profiles (`pcre2`, `relaxed`)
when the check is profile-sensitive:

```bash
PROBE=./rust/target/release/parseability_probe
classify() {   # $1 = pattern, $2 = profile (pcre2 | relaxed)
  printf '%s' "$1" > /tmp/rgx_in.txt
  out=$("$PROBE" --parse regex /tmp/rgx_in.txt --profile "$2" 2>&1); rc=$?
  if   [ "$rc" -eq 0 ];                                     then echo "ACCEPT"
  elif echo "$out" | grep -q "did not consume full input"; then echo "GRAMMAR-reject"
  else                                                          echo "VALIDATOR-reject"   # load-bearing
  fi
}
classify '[[:foo:]]' pcre2      # → VALIDATOR-reject (grammar accepts a bad POSIX name; only the validator rejects)
classify '[\B]'      pcre2      # → VALIDATOR-reject (escape-in-class the grammar does not yet reject)
classify '\pL'       pcre2      # → ACCEPT
```

⚠️ **Classify by MESSAGE, never by exit code alone.** A grammar reject and a validator
reject are *both* non-zero exits — a first-pass classifier that reads only the exit
code reports every reject as the same thing (this exact "too-good-to-be-true, all
shadowed" mistake was made and caught in session #72). The message text is the only
thing that distinguishes the two layers.

### The two jobs the probe does

1. **Scope a validator→grammar migration.** Before encoding a validator check in the
   EBNF, run the probe over that check's inputs: the ones that come back
   `VALIDATOR-reject` are the **load-bearing set** the grammar must learn to reject; the
   ones already `GRAMMAR-reject` are shadowed (nothing to migrate).
2. **Prove a migration is behavior-neutral.** After the grammar edit + regen, re-run the
   probe: every migrated input must flip `VALIDATOR-reject → GRAMMAR-reject`, and every
   *control* (the inputs that must stay valid) must stay `ACCEPT`. Pair that with the
   `regex_pcre2_compile_oracle_gate` tuple staying byte-identical **against your own
   pre-change run** — the corpus-wide tuple evolves as fidelity fixes land (the gate
   asserts bounds, so it stays green while the tuple improves; it is
   `2256/2053/153/50` since `REGEX-PCRE2-FIDELITY` `ROUTED-IN-5`, 2026-11-22), so the
   proof is before→after equality, never equality to a constant from this book — and
   you have proven the accept/reject **set** is unchanged — only the reject's source
   (and its message) moved from the validator into the grammar.

This is the technique behind every `REGEX-PCRE2-FIDELITY.4.x` slice.

---

## Reach-path dump (`PGEN_REACH_PATH_DUMP`)

```bash
PGEN_REACH_PATH_DUMP=1 ./rust/target/debug/ast_pipeline grammars/systemverilog.ebnf \
  --report-certificate-coverage --grammar-profile sv_2017 \
  --entry-rule systemverilog_file --count 40 --seed 0 2>&1 | grep -i reach
```

Prints the BFS hop chain (`reach_hops`) the planner installs to steer generation
toward each target rule — the entry→target rule path with the chosen branch at
each hop. Use it when a `parsed=true witnessed_target=false` result needs you to
see *which* path the planner took (and therefore which sibling stole the bytes).

### Why this step is not optional

`ENGINE-UNIVERSAL-SERVICES.10` is the worked example. Two SystemVerilog rules
(`select_expression_lr_suffix`, `block_event_expression_lr_suffix`) reported
`parsed=true witnessed_target=false`, and their probe samples looked exactly like a routing
failure — one rendered `cross f, f { option.f = 3.5; }`, the `option` sibling that never enters
`bins_selection` at all. From the samples alone the cause was recorded as *"the reach planner cannot
route to a rule that did not exist when it built its graph"*, and that sentence reached both a task
leaf and a **tracked gate contract**.

The hop dump falsified it in one command. The chain was complete and correct — 21 hops ending
`("bins_selection","root/s3"), ("select_expression","root/s1/q")`, every OR steered and the
left-recursion quantifier forced. The planner was never wrong; the *render* was, one stack frame
away: a forced quantifier re-fired on every recursive re-entry of its own rule, so the forced descent
never terminated and the enclosing choice quietly fell back to a sibling.

Pair it with the generator's own decision trace when the path crosses a `?`/`*`:

```bash
PGEN_TRACE_VERBOSITY=high ./rust/target/debug/ast_pipeline grammars/<g>.ebnf \
  --report-certificate-coverage --count 1 --seed 0 2>&1 | grep "Quantifier decision"
```

A forced site prints `candidates=[1]` — exactly **one** repeat count, so a failure below it has no
fallback of its own and propagates up to the nearest choice, which *does* fall back. Counting those
lines is how a runaway forcing loop is caught: 119 at a single site in one probe was the `.10`
signature, against 5 after the fix.

---

## Forced-branch override dump (`PGEN_REACH_FORCED_OVERRIDE_DUMP`)

The reach-path dump above answers *"what did the planner decide?"*. This one answers the question
that follows it — *"and did the render actually obey?"*.

```bash
PGEN_REACH_FORCED_OVERRIDE_DUMP=1 ./rust/target/debug/ast_pipeline grammars/systemverilog.ebnf \
  --report-certificate-coverage --grammar-profile sv_2017 \
  --entry-rule systemverilog_file --count 40 --seed 0 2>&1 | grep forced-override
```

When a reach-plan-forced branch fails, `generate_or` falls back to a sibling and returns `Ok`. That
fallback is *correct for termination and wrong for observability*: the directive is lost with no
trace at any verbosity, so a probe that "did not witness" is indistinguishable from a probe that was
never actually driven down the intended branch. The flag emits two paired records:

```
[forced-override] rule='select_expression_lr_suffix' path='root' forced_branch=2/3 outcome=failed
    reason="Stimuli generation depth exceeded max_depth=67 while expanding rule 'real_number'"
[forced-override] rule='select_expression_lr_suffix' path='root' forced_branch=2/3
    outcome=overridden rendered_branch=0
```

`outcome=failed` carries **why** the directive was lost — the generator's own error string;
`outcome=overridden` carries **what** was substituted. An `overridden` line with no `failed` line for
the same site means the forced branch was never attempted at all, which is a different bug (the
self-recursion suppression, or exhausted bypass fuel) in a different place.

### Why this instrument had to exist

`ENGINE-UNIVERSAL-SERVICES.11` is the worked example, and its point is that the *existing* record was
unreachable. The per-branch `failure_reasons` map does hold this answer — but
`--report-certificate-coverage` returns before any coverage artifact is written, and
`--coverage-output` cannot even be requested alongside it (it requires `--generate-stimuli`). So on
the one path where residual `UNKNOWN`s actually live, the reason was being computed, filed, and
discarded at process exit. Two candidate mechanisms sat in the task leaf with no way to choose
between them; the flag named the winner on its first run.

⚠️ **Read the reason, then question the budget.** `max_depth=67` above is
`reach_prefix_budget + min_derivation_depths[rule]` — the depth of the rule's *shallowest*
alternative, on a pass that was at that moment forcing a much deeper one. "Needs more budget" and
"the budget is scoped to the wrong thing" produce the identical symptom, so read where the number
came from, not just that it was hit. And a bigger global `--max-depth` is not the answer either: on
SystemVerilog it buys `UNKNOWN 1→0` while `sample_parse_failures` climbs `0→8→17` — witness samples
the real parser then rejects.

That particular budget is now correct: the target-own witness tier funds the alternative it forces
(`min_full_derivation_depth_of_node(alternative) + 1`), SystemVerilog's recognized union basis
reaches `UNKNOWN = 0` with an empty residual, and no `[forced-override]` line remains for that rule.
The mandatory-child and seed-sibling tiers still use the flat rule-scoped budget, so if you meet this
signature again, that is the first place to look.

---

## Residual classification under a profile (`PGEN_CERT_RESIDUAL_CLASSIFICATION`)

Under a dialect profile (e.g. `verilog_2005` on the SystemVerilog grammar), most of
the cert residual is `UNKNOWN` **because the profile excludes it** — gated SV-only
rules whose every referencing rule was pruned, and store-gated use-sites whose fact
*producers* are profile-unreachable. This read-only surface classifies the residual
mechanically, so the genuinely-actionable remainder stands out:

```bash
PGEN_CERT_RESIDUAL_CLASSIFICATION=1 PGEN_CERT_COVERAGE_DUMP_ALL=1 \
  ./rust/target/debug/ast_pipeline grammars/systemverilog.ebnf \
  --report-certificate-coverage --grammar-profile verilog_2005 \
  --entry-rule systemverilog_file --count 40 --seed 0 \
  --cert-union-config sv_multi_entry_root:verilog_2005 \
  --cert-union-config library_text:verilog_2005
```

An extra block is printed after the `UNKNOWN` list (the default output is
byte-identical when the variable is unset — the analysis does not even run):

```
  RESIDUAL-CLASSIFICATION (read-only; PGEN_CERT_RESIDUAL_CLASSIFICATION): profile='verilog_2005' entry_universe=["systemverilog_file", "sv_multi_entry_root", "library_text"] store_analysis=active
    profile_entry_unreachable (…): […]         ← not positively reachable from ANY declared entry
    store_unproducible_under_profile (…): […]  ← a mandatory positive store-gate no live rule can feed
    genuine (…): […]                           ← the honest remainder to witness or adjudicate
```

Two sound, pure analyses back the classes. **P1** computes positive reachability from
the *declared entry universe* (the cert entry plus every `--cert-union-config` entry
present in the active tree — pass the alternate entries, or an entry-relative cohort
like `library_text`'s will honestly show as unreachable *from the single entry*) with
satisfiability-honest edges: a reference contributes nothing through an unsatisfiable
alternative, a profile-pruned mandatory sibling, or a lookahead. **P2** is a fixpoint
composed with P1: a fact-kind is producible only if some live rule emits it, a live
rule whose rule-level `@predicate` *requires* a positive fact-query (`has_fact`,
`fact_attribute_equals`, `fact_count_at_least` ≥ 1 — never `lacks_fact` or negations)
on an unproducible kind is dead, and deadness cascades until stable. If any live rule
carries `@import_from_library` the store analysis reports itself `DEGRADED-INERT`
(external artifacts could inject facts, so no unproducibility claim is safe).

The classification is diagnostic only — it never changes generation, the reach
passes, or the headline numbers. Promoting the two classes to checkable per-profile
`proof` certificates is tracked separately (`VERILOG-2005-PROFILE.6.7`).

---

## Witness-pass knobs

These tune the plannable-witness pass; default-off / default-floor, so production
runs are byte-identical without them. Use for A/B isolation.

| Variable | Effect | Use |
|---|---|---|
| `PGEN_WITNESS_NO_PURDOM=1` | Disable Purdom shortest-derivation ordering | A/B: is the ordering the cause? |
| `PGEN_WITNESS_TIMEOUT_FLOOR_MS` | Per-target witness budget floor (default 200 ms) | Give a deep target more budget |
| `PGEN_GENERATION_STEPS_PER_MS` | Steps→time calibration for the step-budget | Bound a pathological deep generation |
| `PGEN_CERT_DIVERSE_GENERATION_TIMEOUT_MS` | Per-sample step-budget for the **diverse** (PASS-1) generation (default 4000 ms = 4 000 000 steps) | Keep the cert from hanging on a deeply-recursive grammar; set `0` for the legacy unbounded pass |

The diverse-pass budget (`PGEN_CERT_DIVERSE_GENERATION_TIMEOUT_MS`) is a
deterministic safety bound, not a tuning knob: its default is far above any
well-behaved grammar's per-sample cost, so the cert headlines stay
byte-identical, but it deterministically cuts a deep-recursion runaway (e.g.
`rtl_const_expr` / `conditional_expr` at `--max-depth` 40/48, which spin
unboundedly without it) in ~15 s instead of hanging.

To confirm a witness-reach regression is **not** depth, re-run the cert at
`--max-depth 24`, `32`, `40` — if the `UNKNOWN` set is unchanged, the per-target
budget is adequate and the cause is elsewhere (a forcing/store-gate bug).

---

## Generation-input & memo observability

| Tool | Command | Shows |
|---|---|---|
| Normalized grammar IR | `ast_pipeline g.ebnf --generate-parser --dump-gen-ast gen.json --dump-gen-ast-pretty …` | the exact AST the generators consume (after LR-elimination etc.) |
| Static well-formedness | `ast_pipeline g.ebnf --lint-grammar` (`PGEN_LINT_DUMP_ALL=1` uncaps every class) | the DERIVED left-recursion verdict — `left_recursion_eliminated` (what the pass rewrote, by name, printed as `N (info — D direct + I indirect, disjoint by construction)`) vs `left_recursion_unhandled` (cycles it declined; the runtime guard REJECTS those derivations, `A2.6`). ⛔ That count was **direct-only until 2026-08-16** and under-reported every indirect elimination — `ebnf` linted `0` while its generated parser carried six `_lr_*` rules, and SystemVerilog published `2` where the true figure is `5` (`ENGINE-UNIVERSAL-SERVICES.27`) — plus non-terminating errors and ordered-choice shadowing |
| **Indirect-LR survey** | `ast_pipeline g.ebnf --report-indirect-lr-plan [--indirect-lr-plan-json out.json]` (`PGEN_INDIRECT_LR_DUMP_ALL=1` uncaps routes/sites/declines) | for each cycle the lint reports as `left_recursion_unhandled`: which rule could absorb the chain (`X := X_lr_base ( X_lr_suffix )*`), the SUFFIX it would iterate, the CLONE cost, and each **starvation site** — a rule holding the candidate at its left corner with a non-empty residual, which PGEN's greedy non-backtracking `*` can starve. ⛔ The lint names the cycle, never the fix, and eliminating at the rule it names FIRST is a measured regression (`ENGINE-UNIVERSAL-SERVICES.13`) ⭐ Since slice 5 the header ALSO reports what the pass DID — `indirect_eliminated_base_rules=/indirect_clone_rules=/indirect_refusals=`, then one `✅ absorbed at '<rule>'` per rewrite and one `⛔ REFUSED '<rule>': <reason>` per decline. ⛔ Read that first: the survey runs on the POST-elimination grammar, so a knot the pass absorbed is simply absent, and a candidate still printed `MAY-ABSORB` is one the pass REFUSED. `--no-eliminate-indirect-left-recursion` gives you the before column on the same binary. |
| Memo statistics | `PGEN_REPORT_MEMO_STATS=1 parseability_probe --parse <g> f` | packrat hit/miss counts (perf triage) |
| Stack-probe refusal | `PGEN_REPORT_STACK_PROBE=1 parseability_probe --parse <g> f` | the depth probe's cause + stack bytes spent at its last refusal; a parse can contact the ceiling and still ACCEPT, at 16.9x the cost |
| Per-rule entry counts (exact, JSON) | `parseability_probe --parse <g> f --dump-rule-entry-counts-json c.json` | every rule-method entry (successful and backtracked) — the machine-readable dual of the live dashboard; deterministic, so a re-runnable cost-model oracle |
| Per-rule outcome counts (raw + committed + memo hits, JSON) | `parseability_probe --parse <g> f --dump-rule-outcome-counts-json o.json` | the same raw counters PLUS the committed (surviving) histogram from the transactional coverage stack PLUS per-rule memo-HIT counts — `raw − committed` = failed-speculation work per rule (committed keeps C3-B successful losers); `raw − memo_hits` = body executions; the choice-site + inline census's dynamic input. ⛔⛔ **TWO MEASURED HAZARDS from `ENGINE-UNIVERSAL-SERVICES.22`, and only ONE is still live** — (1) ✅ **FIXED**: this dump could fail to TERMINATE on an input a bare parse handles in 0.1 s (13.7 GB RSS in one second on a 2 787-byte file): the memo stores and REPLAYS the coverage delta, materialising the shared parse DAG as a tree, and the growth is exponential (**×4.00 per `else if` arm** against a LINEAR parse), so a bigger timeout was never the answer. `.22`(e) made the memo store an INDEX and replay ONE marker, with a linear multiplicity fold at read-back: the file now dumps in **0.04 s**, the corpus census is **16 336/16 336**, and every reported number is byte-identical. A 3.5 hang today is a NEW defect; (2) ⛔ **STILL LIVE** — `raw − committed` is **not an invariant** and can go negative (measured `committed/entries` 0.62× → 2 173.88×) — check the sign before quoting a failed-speculation percentage |
| Fusibility census (derived-scanner gate) | `ast_pipeline g.ebnf --report-fusibility-census [--fusibility-entry-counts c1.json,…] [--fusibility-outcome-counts o1.json,…] [--fusibility-census-json out.json]` | per-rule scanner-compilability tiers, maximal fusible roots, disqualification histogram, regex-atom (`match_regex`) site count, the CHOICE-SITE census (every Or site's token-shaped branch subset), the DEGENERACY census (which rule-top-level sites qualify for the P2 degenerate-tournament byte-switch, with named blockers), the INLINE census (which rules are inline-eligible wrapper frames under the P1 gates, with named blockers + wrapper classes), the QUANT census (which min-0 quantified sites qualify for FIRST-guarded attempt elision, with named blockers), the CASCADE census (which rules can live inside a fused direct-coded region under the D2 effect-freedom gate, with roots/boundary call-outs), the CASCADE-PLAN (the shared D2-A acyclic-sub-region emission plan codegen consumes: sub-roots/internal/effect-reaching), the CASCADE-PLAN-B (the cyclic-spine increment's plan — every eligible rule fused, sub-roots = the full-fold roots, `thin_memo` = the cycle-participating fused rules that keep memo protection), the BOUNDARY-SCANNER-PLAN (the shared D3 gate the scan emitter consumes: which PLAN-B protocol boundaries get a direct-coded frameless `scan_<rule>` on the bare path, classed `text` / `span_transform` / `shaped_object`, with every dropped candidate's reasons named), and — joined with entry/outcome counts — the measured fusion ceiling, the discarded-work (merged-choice) kill surface, the degenerate-dispatch exposure, the inline frame exposure incl. the memo-hit share, the quantified-site attributable exposure, and the cascade-fold exposure with its post-fold committed floor (`PGEN_FUSIBILITY_DUMP_ALL=1` for per-rule + per-site verdicts) |
| **Per-rule memo insert/evict/replay census** | `memo_insert_evict_census.py t.log --verify o.json --rules r1,r2` (see [The Parseability Probe](parseability-probe-debug.md#is-the-memo-actually-serving-this-rule-per-rule-insert--evict--replay-census)) | splits the FUSED `rule_memo_hit_counts` into success replays vs cached failures vs stale-tainted evictions — ⛔ the aggregate hides whether packrat is working at all: 208 "hits" on one rule were 208 cached failures and **0** success replays. Cross-checks itself against the atomic counters and refuses on mismatch |
| **SV parse-cost ratchet** | `bash scripts/check_parse_cost_ratchet.sh` · `make -C rust sv_parse_cost_ratchet` · `make -C rust sv_parse_cost_rebaseline` · `make -C rust sv_parse_cost_family_share` | the standing guard (doctrine `PARSE-COST-RATCHET`) over a pinned 192-file corpus sample. ⭐ It binds on **exact integers** — rule entries, committed entries, memo hits — not wall clock, which is advisory on a ±50 % band that never fails the gate: a wall-clock-primary ratchet inherits the defect that once published `~11 %` for what was then believed to be a **+24.3 %** regression — ⛔ and that regression has since been **REFUTED** (`ENGINE-UNIVERSAL-SERVICES.20` slice 5: re-derived from raw per-file data, 7 estimator × era combinations put the ratio in **[0.9909, 1.0433]**; the figure was an artifact of running the arms in a fixed order against a drifting host). ⭐ The refutation *strengthens* the case for this gate rather than weakening it: a wall-clock number nothing watched was wrong by 20 points and stood for three sessions. ⛔ It refutes ONE AXIS — the deterministic costs of that same change stand unretracted at **+10.6 % rule entries** and **+9.3 % parser bytes**. Tier 1 (~2 s, every commit) re-hashes the four inputs the baseline names and is a *proof*, not a sample: the binding metric is an exact function of exactly those. ⭐ That tier runs **five arms**, not one: baseline identity, the LR-family classifier over all ten generated parsers, the published corpus family share re-hashed against its derivation, CO-PUBLICATION of that derived share on every designated live surface (`.21` (f) — the three added arms were on demand or ungated, which is how one figure went stale in four documents at once), and the PROBE FINGERPRINT. ⛔ **The fifth arm exists because the other four are all SOURCES** (`ENGINE-UNIVERSAL-SERVICES.24`): the numbers are produced by `rust/target/release/parseability_probe`, an untracked build artifact nothing hashed and nothing tied to the parser it was compiled from, and a probe built from an experimental arm was measured while the gate reported a fresh baseline. `rust/build.rs` — which already `rerun-if-changed`s each generated parser — now sha256s them and publishes `PGEN_<FAMILY>_PARSER_SHA256`, so `parseability_probe --parser-fingerprint` can report which parser the executable actually embeds, at **zero generated bytes**. ⭐ The gap failed in the PASSING direction, which is why it is a refusal rather than a footnote: on four sampled files the wrong binary reports **762,345** rule entries against the shipped one's **11,240,430**, and this ratchet breaches on a RISE — a FALL reads as an improvement worth promoting. Tier 1 NOTES a mismatch (it measures nothing); tier 2 REFUSES before the first file. ⛔ **Declared blind spot** — the counters tick only in the PROTOCOL graph, so they cannot price the fused `cascade_*` graph the (since-refuted) +24.3 % was measured on, and a counter counts EVENTS so a rise in the cost PER event is invisible to it on any graph. ⭐ That is stated as a **property**, not a factor: `ENGINE-UNIVERSAL-SERVICES.26` RETIRED the published `~8.9×` bound because both of its terms were wrong — a refuted wall-clock numerator over the family SHARE, which was the wrong quantity anyway (sensitivity is how much the counter MOVED, measured **+10.59 %**, 3.49× larger than the family's own entries). The one live number co-published on every run is the family share itself, and `make -C rust sv_parse_cost_family_share` (~70 s) is what re-derives it. **What Git holds of the baseline (since 2026-11-19):** the tables and the page the measurement writes are local files; Git holds one line per adopted baseline in `adopted_baselines.tsv` (the four identity digests, the three totals, the checksums of the files). The gate reads the identity from that line, refuses a local file that is not the one it names, and a re-measure on a checkout without the files writes them back when the tree has not moved |
| **Parser ARMS — compare two spellings of one fix** | `bash docs/tasks/artifacts/sv_corpus_grad/strictness_cost_arms/measure_arm.sh <arm>` then `python3 …/arm_cost.py --compare base.json arm.json` | builds a candidate grammar, regenerates, rebuilds the probe and measures it over the pinned 192-file sample, then diffs two arms **per rule and per file**. ⭐ Use it whenever a fix is refused on cost, and ⛔ **always before writing "irreducible"**: `SV-CORPUS-GRAD.13c.2k` was held back twice for a +1.78 % rise that a second spelling of the same fix turned into **−0.89 %**, verdict-identical on all 192 files. ⛔ **Never price a call-graph change from the current per-rule counters** — a rule's memo-hit rate is a property of how many places call it (that is what the generator's INLINING keys on), so the fix moves the very number the price was read from; `inline_census.sh` reads that decision out of the generated parser. ⛔ **Check verdicts before comparing costs** — `--compare` prints a per-file verdict diff, because two arms that accept different languages have incomparable costs. ⭐ A **debug** probe suffices: measured byte-identical to release on all three binding counters and all 1,077 rules, so an arm costs ~3 min instead of ~22. Full detail in `TOOLBOX.md` 3.7b |
| **Grammar-candidate pre-screen** — will my SV grammar edit move a pin or a corpus row, before a byte is generated? | `python3 docs/tasks/artifacts/sv_corpus_grad/prescreen/prescreen_pins.py --head <HEAD.ebnf> --new grammars/systemverilog.ebnf --bin <copy of the debug ast_pipeline> --out <scratch>` · `…/prescreen_corpus.py … --files <candidate list>` | every reproducer pin × its profiles (verdict AND typed-AST sha per arm) and a caller-supplied corpus list × the SV profiles (verdict + furthest), under the interpreter, HEAD grammar vs candidate — the lanes' movement and a shape-neutral claim measured in minutes instead of after a 25-minute build. ⛔ **Seed the corpus list with the rows the slice was opened on, by name, before any grep adds to it** (`SV-CORPUS-GRAD.3.38`): a broad ugrep pre-screen returned 33 files and missed 5 of the 6 known rows on a `\\` alternative inside a group, so *zero movers* over 168 files was a blind spot until the known rows ran. Full detail in `TOOLBOX.md` 1.5c |
| **Inline-alternation census** — does a rule's return template reach INTO an inline `( a \| b )` group (the `ENGINE-UNIVERSAL-SERVICES.96` shape)? | `python3 docs/tasks/artifacts/sv_corpus_grad/inline_alt_census/inline_alt_census.py grammars/<g>.ebnf` (`--self-test` replays the seven tracked synthetics) | every inline alternation inside a group of a rule with at least one template, with the branch indices a template of that rule would TYPE. ⛔ Measured on the SV grammar at release 1.0.214: a textual eyeball read 3 sites, the census 16 in 12 rules — a ONE-template host shadows branch 0 and an UNANNOTATED alternative keeps the corrupted element in its raw envelope (`SV-CORPUS-GRAD.3.42`). Text-level; liveness is Protocol D and the sweep below. |
| **AST identity sweep / liveness census** — did ANY accepted tree move between two parser builds; which corpus files make rule R commit? | `python3 docs/tasks/artifacts/sv_corpus_grad/inline_alt_lift/ast_identity_sweep.py --a <probe A> --b <probe B> --profile P --files <list>` · `…/liveness_census.py --probe <probe> --profile P --files <list> --rules r1,r2` | the measured form of a shape-neutral claim: both binaries dump every file's typed AST (scratch files on the repo volume, hashed, deleted) and every moved tree is NAMED; the census reads §3.5's outcome dump per file. ⛔ `committed > 0` is C3-B (a superset of final-tree membership) — the sweep decides whether a tree moved. GREEN (`--a X --b X`) and RED (two profiles) controls first. |
| **AST-field census** — what does the corpus actually WRITE at one typed-AST slot (every DPI import result type, every port direction, …)? | `python3 docs/tasks/artifacts/sv_corpus_grad/ast_field_census/ast_field_census.py --probe <release probe> --profile P --files <list> --kind K --field a.b.c --out <tsv> [--fallback-regex RE]` (`--self-test` replays two synthetics) | one TSV row per selected node with the field's compact JSON as the parser read it; rejected files are counted and, with the regex, scanned into tagged fallback rows; a domain classifier buckets the rows (first: `…/dpi_result_census/classify.py` against IEEE 1800-2017 §35.5.5). ⭐ Use it before narrowing a grammar slot to what the LRM admits: the accepting rows that will move are named per file and line before a byte is generated (`SV-CORPUS-GRAD.3.43`: 1 298 slots, 24 illegal, two accepting files). TOOLBOX §1.5f. Second classifier: `docs/tasks/artifacts/sv_corpus_grad/directive_census/classify.py` (`DIRECTIVE-CLASSIFY:`) — every compiler-directive line against IEEE 1800 clause 22's thirteen syntax boxes, per edition (`SV-CORPUS-GRAD.3.39`). Third: `…/tf_body_census/classify.py` (`TF-BODY-CLASSIFY:`) — every function / task body by the A.2.6 / A.2.7 alternative that produced it and whether the parser typed it or left the raw envelope (`SV-CORPUS-GRAD.3.44`, which read 2 211 of 3 411 bodies raw and pre-registered the 1 060 files a release had to move). A slot whose node carries no `kind` is selected by its exact KEY SET: `--select-keys lifetime,body` in place of `--kind`. |
| **Partial-typing census** — is this rule typed, or is only ONE of its alternatives? | `python3 docs/tasks/artifacts/sv_corpus_grad/tf_body_census/partial_typing_census.py <raw.json> --list` (`raw.json` from `ast_pipeline <grammar> --emit-raw-ast-json`; `--self-test` replays five synthetic rules) | every multi-alternative rule whose return templates cover some alternatives and not others, each untyped alternative bucketed `passthrough` (one rule reference) or `RAW_ENVELOPE` (a positional `Sequence`). ⭐ Every register that counts annotations counts a rule with one template as typed; this reads the alternatives. Measured on 1.0.217: 40 partial rules, 25 raw-envelope alternatives — one of them the ported function body, 2 211 of 3 411 bodies in the corpus (`SV-CORPUS-GRAD.3.44`). TOOLBOX §1.5g. |
| **Raw-envelope census** — how often does each UNTYPED alternative of a partial rule fire in the corpus, and which accepting files move when it is typed? | `python3 docs/tasks/artifacts/sv_corpus_grad/partial_typing_residue/raw_envelope_census.py --probe <release probe> --profile P --files <every lane row> --out <tsv> --prediction <movers.txt>` (`--self-test [--probe …]`: nine synthetic trees + the nineteen reproducers) | `RAW-ENVELOPE-CENSUS: … rows=M typed=X RAW=Y passthrough=Z unclassified=U alias_shadowed=S` + one line per `<rule>:alt<k>:<bucket>` + `PREDICTION … movers=N`. Reads every node of the eight `.3.45` rules in its parent's context where the shape alone is ambiguous; `unclassified=0` is part of the reading. ⛔ A zero can mean SHADOWED, not absent — the nettype alias form read 0 raw rows because the data-type alternative won every longest-match tie (TOOLBOX §1.5h). |
| **Paste-order / string-region probes** — does the EXPANSION stage read this macro the way a reference tool does, and which tool? | `bash docs/tasks/artifacts/svpp_expansion/paste_order/probe.sh`, `bash docs/tasks/artifacts/svpp_expansion/string_region/probe.sh` (Verilator 5.050 and Icarus 13.0 are installed on the reference host; an absent one is NOT EVALUATED for its column, never counted as agreement); `bash …/population_diff.sh <ast_pipeline.before> [<ast_pipeline.after>]` for the class | `PASTE-ORDER-PROBE: rows=N pgen_eq_verilator=… pgen_eq_iverilog=… verilator_eq_iverilog=…` + one row per input — PGEN's expansion (`ast_pipeline --preprocess systemverilog`) against `verilator -E -P` and `iverilog -E`, compared modulo layout; and `POPULATION-DIFF: needle=… files=N identical=… moved=…` — every corpus file selected by a needle (a ``` `` ``` paste, a `` `" `` marker, an empty invocation), expanded by two binaries and diffed byte for byte, the population DERIVED by grep on every run; ⚠️ a region that lives in an INCLUDED definition is not in the including file's text, so a second needle (the empty invocation) caught four OpenTitan testbenches the region needle could not. ⛔ A parse verdict cannot tell `3 , 4` from `1_MAGIC , 2_MAGIC` when the grammar tolerates a stray token — the BYTES decide; and when the two tools split (they do, on sv2v's `macro_macro.sv`) the standard's sentence decides and the split is recorded (`SVPP-EXPANSION.5`(i)). |
| **LR-family classifier check** (all ten families) | `python3 stimuli/sv/corpus_parse_cost.py --verify-families` | ~1 s, reads the generated artifacts rather than running a parse. Runs the parse-cost ratchet's left-recursion-family predicate over **every** generated parser's own `RULE_NAMES` registry and REFUSES on any declared name containing `_lr` that no emission shape claims. ⭐ Use it after touching either eliminator (`indirect_lr_elimination.rs`, `ast_pipeline/mod.rs`): the predicate is derived from their emission sites, so a new emitted shape silently under-counts the family until this refuses. Live: 10 parsers, **131** declared LR names, 131 classified — 127 in SystemVerilog, 2 each in the two annotation families, 0 elsewhere. ⛔ It is also the gate on the published SV declared-name count, which is derived here rather than carried (it was published as 128 and is 127). Rides the ratchet's tier 2, so it is **on-demand**, not every-commit |
| **Sampling a parse** (`/usr/bin/sample`) | `parseability_probe --parse <g> big.sv --profile P &` then `/usr/bin/sample $! 4 1 -f prof.txt` | the ONLY instrument that observes the FUSED `cascade_*` graph — every counter-based tool routes the parse to the PROTOCOL graph by construction. ⛔ **Four silent traps**, all measured: the denominator is the **worker thread** (the main thread is 100 % `__ulock_wait`, so the process total halves every percentage); **self-time answers "where is the CPU", not "who caused it"** (measured on SV's LR machinery: self ≈ 2 %, inclusive ≈ 24 %); the **linker folds** the generated parsers' identical helpers, so a per-family symbol name can be a lie; and a report has **four sections** — ingesting `Total number in stack …` as call-graph rows produced an **8×** wrong number whose conservation control stayed green. Full detail in `TOOLBOX.md` 3.8 |
| Well-formedness gen-AST (tests) | `PGEN_WELLFORMEDNESS_GEN_AST=<path> cargo test --lib …` | the gen-AST a well-formedness test loads |

### Reading a stack-probe row

`PGEN_REPORT_STACK_PROBE=1` prints one line per parse — the depth probe's own reading at its last
refusal. The overshoot census (`ENGINE-UNIVERSAL-SERVICES.69`(a) / `.85`) tabulates the same fields
across inputs, and every column below is a field of that reading:

| column | worked value | what it is |
|---|---|---|
| `LEVELS` | 5 120 | nesting levels in the **source file** — what the generator was asked for |
| `RC` | 0 | process exit status: **0** accept · **1** clean rejection · **124** the cap expired · **134** SIGABRT (128 + signal 6) |
| `DEPTH` | 85 493 | live **parser frames** when the probe refused |
| `CAUSE` | `BudgetExhausted` | which refusal fired |
| `USED_BYTES` | 251 661 520 | stack bytes spent from the thread's recorded base |
| `OVERSHOOT` | 3 280 | `USED_BYTES − budget` — how far past the spendable budget the parse got |
| `B_FRAME` | 2 943 | `USED_BYTES ÷ DEPTH` — the **average** per-frame stack cost |
| `MARGIN` | 5 115× | `reserve ÷ OVERSHOOT` — how many times over the parse could have overshot before running off the reservation |

The three quantities the margin is built from, at the shipped 256 MiB default: the **reservation** is
the parse thread's stack (268 435 456 B); the **budget** is the 93.75 % the guard is willing to spend
(251 658 240 B); the **reserve** is the 6.25 % it withholds as headroom (16 777 216 B).

⛔ **`LEVELS` is not `DEPTH`.** One source level costs many parser frames — 16.7 for nested assignment
patterns, ~7.5 for nested parens, ~1.6 for a ternary chain. A reader who takes the frame count for
source nesting concludes their file is nowhere near the limit when it is over it, which is why the
rejection message says so in its own words.

⛔ **`RC 0` beside a recorded refusal is not a contradiction.** The columns describe the refusal
EVENT; `RC` describes the VERDICT. A parse can contact the ceiling, have the guard refuse, backtrack
and still find an accepting derivation — which is why a crash of this class was invisible to every
pass/fail oracle until the bytes were instrumented.

⛔ **`OVERSHOOT` is signed.** A negative value is legitimate and appears in the census: cause
`NoFrameAffordable` means headroom remained but would not pay for one more frame.

⛔ **A zero byte field means NOT MEASURED, never measured-as-zero.** Which fields carry a real number
is a function of `CAUSE` alone — the probe refuses at the first thing it cannot establish, so a later
quantity was never computed rather than computed as zero.

⚠️ **`MARGIN` is censored at 1.0 by construction.** The reading is printed by the process *after* the
refusal, so a parse that overshoots past the whole reservation never reports a small margin — it hits
the guard page and dies. Sub-1 cases appear as `RC 134`, never as a number, so a measured minimum is
the worst case among the SURVIVORS and not a bound.

⚠️ **Two different quantities are called "margin" in this repository.** Here it is
`reserve ÷ overshoot` — how much headroom a parse ate. In the per-frame census
(`ENGINE-UNIVERSAL-SERVICES.79`(a)) it is `budget ÷ (4 096 × B/frame)` — whether the guard can REACH
its first sample at all. Same word, same unit, different questions; they are not comparable.


---

## Comparing two generated parsers

Not a tool — a **mandatory pre-step**, and the trap behind it has inverted three published readings
in this repository.

Every generated parser writes its own `-o` destination into the emitted source. ⇒ *the artifact's
size is a function of its own output path*, and one extra character in the `-o` spelling adds one
byte per embedded site. `rust/Makefile` generates with `-o ../generated/<fam>_parser.rs` from
`rust/` (36 characters for SystemVerilog); an ad-hoc run from the repository root passes
`generated/<fam>_parser.rs` (33). Those two produce **byte-equivalent parsers of different sizes**.

**How many sites is that? None at all today — and it was 36 346 in SystemVerilog alone until
2026-08-17.** The label the path was serving turned out to be wrong: the logger renders it as
`file:line` while the number beside it is an **input byte offset**, so a reader was shown a path to
the generated parser next to a position in a completely different file. Corrected, the label names
what the offset indexes (`systemverilog input byte`), the path lost its last consumer, and two
different `-o` spellings now produce **byte-identical** parsers. The normalisation step below is
kept as a tripwire — if a generated parser ever embeds its output path again, the reproducibility
gate breaches.

**The history, because published figures sit on one of these eras.** The path used to be emitted as a string literal at every `Logger::log_*` call the
generator writes: 36 346 occurrences in the shipped SystemVerilog parser (0.91 % of it), 60 482
across all eleven artifacts. It is now emitted once, as a module constant every site references by
name, which cost **−1 131 846 bytes (−0.48 %)** of generated source and shrank this trap's blast
radius by four orders of magnitude: a 3-character spelling difference moves SystemVerilog by **3**
bytes where it used to move it by **109 038**.

⛔ **Reduced is not removed, so the pre-step below is still mandatory.** One embedded site is still
one byte per character of difference, and the comparison helper still refuses rather than guesses.

So before believing any byte-level difference between two generated parsers:

```bash
# count the sites — occurrences, not `grep -c` lines, and -F so `.` is not a wildcard
grep -oF '../generated/systemverilog_parser.rs' generated/systemverilog_parser.rs | wc -l

# normalise arm A's spelling to arm B's, then compare
LC_ALL=C sed 's|\.\./generated/systemverilog_parser\.rs|generated/systemverilog_parser.rs|g' \
    armA.rs > armA_normalised.rs
shasum -a 256 armA_normalised.rs armB.rs
```

⭐ **Demand identity, never a matching byte count.** A count that matches is equally consistent with
*"the path explains every byte"* and with *"the path explains N bytes and something else nets to
zero"* — that is an illustration, not a test. The reference instrument, which carries a RED control
proving its comparison can fail, is
`docs/tasks/artifacts/engine_universal_services/es19_path_embedding/probe.sh`.

The three readings this trap inverted: a census identity control reporting **10/10 families
mismatching** their shipped artifacts (the census wrote to a different path); a three-arm structural
A/B that made suppressing guards look like it made the parser **203 KB larger**, the exact opposite
of the truth; and a whole task leaf opened on **99 747 unaccounted bytes** with two hypotheses that
were both wrong — the two arms differed by 3 path characters × 33 249 sites, exactly, and normalising
made them sha256-identical. All three belong to the per-site era; each would today be a 3-byte
discrepancy rather than a six-figure one, which is the point of having hoisted it.

⚠️ The **input** path is not embedded, and that was tested rather than assumed: generating with the
input JSON named absolutely and relatively yields a byte-identical parser, and no `generated_at` or
date string survives into the emitted parser either. The `-o` path is the only provenance a
generated parser carries, which is why it is the only thing to normalise.

---

## Is a dialect profile FAITHFUL to its standard?

A grammar that ships several dialect profiles — PGEN's SystemVerilog grammar ships `sv_2017`,
`sv_2023` and `verilog_2005` — has to answer two different questions about each one, and only the
first was ever gated.

**Coherence** asks: *is every rule this profile admits still usable there?* A rule whose every
production references something the profile filtered away is a `ProfileOrphan`, and
`--lint-grammar` holds that count at 0 on every commit.

**Faithfulness** asks: *is every rule this profile admits DERIVABLE from the standard the profile
names?* Nothing structural answers that. For `verilog_2005` it was checked by 85 curated
conformance cases — a sample against roughly 1 100 rules — and a sample cannot bound what it did
not think to look for. Nine over-acceptances sat behind a single `@profiles` annotation until one
of them was found by hand.

The census closes that for one lens, the reserved **keyword**, because the keyword is the one axis
with a closed normative oracle on both sides: IEEE 1364-2005 Annex B is a finite list, and PGEN
spells every keyword as its own `kw_*` terminal rule.

```bash
python3 stimuli/sv/v2005_keyword_faithfulness_census.py            # gate mode: recompute + diff
python3 stimuli/sv/v2005_keyword_faithfulness_census.py --write    # promote a baseline
```
```text
V2005-KEYWORD-FAITHFULNESS: reachable_rules=827 reachable_keywords=161 candidates=24
                            over_acceptances=14 gated=10 identifier_consumed=7 directive_argument=0
```

### A row is earned by three legs, not one — and a fourth can take it back

A keyword reaching the parser is not yet a defect. Each candidate is adjudicated on the shipped
release probe:

1. the witness is **ACCEPTED** under `verilog_2005`;
2. the same witness is **ACCEPTED** under `sv_2017` — the control proving it is well-formed
   SystemVerilog, so what is being isolated is a profile difference and not a typo;
3. replacing the keyword with a fresh identifier makes the witness **REJECT** under
   `verilog_2005` — the falsifier proving the keyword was consumed *as a keyword*;
4. when the manifest names an **identifier witness** for the row (release `1.0.217`): every
   occurrence of the keyword in the witness sits on a backtick-led line, and the identifier
   witness is **ACCEPTED** under `verilog_2005` before *and* after the same substitution — the
   word is a keyword only as a compiler-directive argument and an ordinary identifier everywhere
   else. IEEE 1364-2005 clause 19.8 spells `` `timescale ``'s `time_unit` as `s`, `ms`, `us`,
   `ns`, `ps`, `fs`, and Annex B lists no directive's arguments, so the five units the typed
   directives made reachable earn the verdict `directive_argument` rather than an
   over-acceptance. A rejecting identifier witness keeps the row an over-acceptance; a word used
   off a directive line, or an identifier witness in which the word is load-bearing, refuses the
   census outright.

⛔ Leg 3 is not a formality. Without it the founding run reported 21 over-acceptances; seven were
wrong. `type`, `this`, `super`, `new`, `null`, `randomize` and `tx_path_delay_expression` are not
reserved words in IEEE 1364-2005, so `x = type(y)'(1);` is a perfectly legal call to a function
*named* `type` — and dumping the AST puts the literal in a `plain_tf` function-call slot, exactly
where a user identifier belongs. The parser was right and the witness was lying.

### Two instruments that look like they answer this, and do not

`--dump-rule-profiles` reports a `satisfiable_under` set per rule, which reads like reachability
and is not. It is a **bottom-up** fixpoint — *can this rule derive a string under this profile* —
and it never consults an entry rule. The measured consequence: `kw_void_e9cede9b` reports
satisfiable under `verilog_2005`, while `function void f;` is correctly **rejected** there,
because both rules that reference the terminal are profile-gated and the terminal itself is not.
Its per-alternative companion `branch_satisfiable_under` refines *which* alternatives are live — and
inherits this limitation verbatim, because it is the same fixpoint read one branch at a time. A
narrower satisfiability answer is still not a reachability answer.

`--lint-grammar`'s `unreachable_rules` is the missing top-down half, but it runs on the
**unfiltered** grammar, so it cannot see a profile either. Crossing the two is what the census does,
and the population it exposes is large: of the 1 128 source-grammar rules satisfiable under
`verilog_2005`, **805 are reachable and 323 are not** — against 5 and 4 unreachable under `sv_2017`
and `sv_2023`, and 0 on the unfiltered grammar.

⛔ **What that number is NOT is a hole in the certificate accounting — and this book said it was.**
The engine crosses those directions too, and has since `VERILOG-2005-PROFILE.6.7`:
`gather_verified_profile_proof_covered_rules` classifies the *whole* active rule set and issues
every profile-entry-unreachable rule an explicitly **re-verified** `ProfileEntryUnreachable`
certificate, treating a re-verify failure as a linter bug rather than covering it silently.
Measured: all 323 of those rules land in the certificate pass's `proof` category, exactly. Counting
them as certified is sound — a rule no accepted parse can reach cannot be witnessed, so demanding a
witness for it would be impossible by construction.

### What the census cannot see, stated in its own report

This is lens **L1**, keyword admission. Two classes are structurally invisible to it because
neither introduces a keyword the standard's list lacks:

| lens | what it catches | measured instance |
|---|---|---|
| **L1** | an IEEE-1800-only keyword is reachable | `chandle c;` |
| **L2** | a genuine 1364-2005 keyword in a position the LRM never allows | `automatic integer i;` at module scope — `automatic` is Annex B, but Annex A allows it only on `function`/`task` |
| **L3** | the right keywords in the wrong arity | `reg [7:0][3:0] r;` — `reg_declaration` carries exactly one `[ range ]` |

The report prints that bound rather than implying it, alongside the census's own red control: the
identical computation under `sv_2017`, where these keywords are native, reaches 136 of them — so
`verilog_2005` gates 112 and leaks 24. A census blind to the profile would print one number twice.

---

## Does every LRM keyword ENUMERATION still carry ALL its members?

The `verilog_2005` keyword census above asks whether a profile admits a keyword its standard never
reserved. The **mirror-image** question went unasked for the whole life of the flattened grammar:
when the standard ENUMERATES keywords — `net_type ::= supply0 | supply1 | tri | triand | trior |
trireg | tri0 | tri1 | uwire | wire | wand | wor` — does the shipped rule of that name still reach
every member?

For `net_type` the answer was no for the grammar's entire history (`SV-CORPUS-GRAD.13n`, ledger
`SV-0075`): ten of twelve branches shipped, `tri0` and `tri1` were absent. Nothing structural
noticed, and it is worth being precise about why, because each instrument was doing its job:

| instrument | what it holds | why it could not see a dropped member |
|---|---|---|
| `--lint-grammar` | every referenced name resolves | a branch that does not exist references nothing |
| the certificate pass | every rule that EXISTS is witnessed | it cannot demand a witness for a rule nobody declared |
| the corpus lanes | every vendored file gets a verdict | the defect is visible only where a file happens to spell the missing word |

The membership census closes that class with a population, not a rule of thumb. It joins two
oracles: the vendored Annex A markdown of each edition, read with the extractor's own scraping
primitives so the shipped grammar's ancestor and the census cannot disagree about what a syntax
line is, and the shipped grammar's `raw_ast` envelope under each edition's own profile. "Reserved
keyword" is decided by IEEE's Annex B list for that edition, never inferred from a spelling.

```bash
python3 stimuli/sv/lrm_keyword_enumeration_census.py              # gate mode: recompute + diff
python3 stimuli/sv/lrm_keyword_enumeration_census.py --self-test  # 13 refusal + control arms
```
```text
LRM-KEYWORD-ENUMERATION: editions=3 productions=109 matched=97 unmatched=12 keyword_members=289 \
                         present=289 missing=0 missing_no_terminal=0 incomplete_productions=0 \
                         extra_members=9 literal_members=3
```

### What a verdict means, and what is deliberately not one

A member is `present` when the shipped rule reaches its terminal through **bare** single-reference
alternatives that are live under the profile; `MISSING` when a terminal spells the word but the
rule cannot reach it; `MISSING_NO_TERMINAL` when nothing spells it at all — the shape `net_type`
shipped in. The closure is strict on purpose (`kw_x kw_y?` is not a bare `x`), because erring toward
reporting is the direction nothing else catches, and each reported row is then settled on the
release probe with a two-sided bisect: the input rejects, and substituting a sibling member accepts.

Two columns are printed and **never scored**. A production with no shipped rule by name or
profile-variant suffix is `unmatched` — the shipped grammar is a hand-annotated synthesis, so a
lifted production is an adjudication row, not a defect; of the twelve at HEAD, nine are VCD,
directive or `$`-task productions outside the source language and the three that are source syntax
all parse. And `extra` — the shipped closure reaching a keyword the enumeration does not name — is
a worklist rather than a verdict, because *"the annex does not derive it"* is a measured known-bad
classifier for over-acceptance (three constructs flagged that way were all legal). The
`assignment_pattern_key` extras `string`, `chandle` and `event` are legal by §10.9.2's own example
and serve as the column's built-in negative control. The column still earned its place on the first
run: `edge` in 1364-2005's `edge_identifier ::= posedge | negedge` became, three probe legs later,
a confirmed `verilog_2005` over-acceptance.

### A trailing digit is a footnote only when nothing uses that spelling

IEEE prints footnote numbers on definitions (`class_item_qualifier10 ::=`) and on uses
(`assignment_pattern_expression37`), but never spells one production with the same digits in both
places. A real name — `strength0`, `delay2`, and every keyword such as `tri0` — is defined and used
verbatim. The extractor's own canonicaliser used to strip trailing digits unconditionally, and the
census measured the cost: `strength0`/`strength1` merged into one `strength` and `delay2`/`delay3` into
one `delay` in all three editions, and the generated profiled grammar carries `strength := kw_supply |
kw_strong | kw_pull | kw_weak` with the digits gone from the keywords too. The shipped hand-synthesised
grammar has the pairs right; the generated ancestor does not. **Since `LRM-GRAMMAR-FIDELITY.1f`
(2026-09-03) there is one discriminator, not two**: the extractor imports the census's
`make_canonicalizer` and judges every file against its edition's whole Annex A (a clause-body syntax
box is an *excerpt*, so `class_new19` in §8 is Annex A's footnote-19 production, not a new name). A
fresh extractor run now splits both pairs, keeps the digit on every `*0`/`*1` keyword (`tri0`,
`supply1`, `bufif0`, …) and restores `unique0` to `unique_priority`, which the merged run had silently
dropped; the census's parity arms hold the two readers equal on all three editions. The
hand-maintained ancestor itself is not regenerated — the tool refuses to overwrite what it did not
produce — so the fix protects the next seeding, and the shipped grammar's `delay2` came separately
(`SV-CORPUS-GRAD.13p`).

### The control replays the founding defect on the real tree

`--self-test` removes the two `net_type` branches from a copy of the shipped grammar and must read
`MISSING` six of six (three editions, two members) with exactly six rows moving; removes the two
terminals and must read `MISSING_NO_TERMINAL` six of six; and reads HEAD green. Determinism, the
Annex B count pin, the canonicaliser, reader parity against the extractor on all three editions and
an unterminated-snapshot refusal make thirteen arms. The report carries its own bound: name-matched,
under-acceptance only, text-level, and blind to a production neither LRM surface carries — which is
the Annex A gap census's business.

## Does the clause number I cited actually contain the line I cited?

A conformance claim in this repository is normally four measurements wearing one sentence: the
**quoted text**, the **LRM file**, the **line number**, and the **clause number**. The first three
are checkable by anyone with `grep`. The fourth is not, and it went unchecked for as long as the
project has been citing clauses.

`SV-CORPUS-GRAD.13p` is the case that made it visible. It located the gate-delay cardinality
sentence correctly — *"The delay specification shall be zero, one, or two delays"*, IEEE 1800-2017
`section-28-…md:396`, IEEE 1364-2005 `section-7-…md:376` — quoted it correctly, and labelled it
**§28.16 / §7.14**. Seven cited lines carried that label. Not one of them falls inside those
clauses: they sit under §28.4, §28.5, §28.6 and §28.3.3, and under §7.2, §7.3 and §7.4. §28.16 is a
real clause, *"Gate and net delays"*, and its number was sitting four lines from the located text
in §28.3.3's own cross-reference — *"Delays are discussed in more detail in 28.16."* A line number
was measured; a clause number was carried.

Nothing was wrong with the grammar fix that claim supported, which is exactly what makes the class
worth a census: a wrong label on a right claim survives every gate, ships to a release ledger and a
downstream contract, and is repeated by everything that quotes them.

It is a **registered doctrine** — `LRM-CLAUSE-CITATION`, enforced by
`scripts/check_lrm_clause_citation.sh` on every commit at ~0.43 s.

```bash
python3 stimuli/sv/lrm_clause_citation_census.py              # the census; rc 1 on a disagreement
python3 stimuli/sv/lrm_clause_citation_census.py --self-test  # a RED control per structural rule
```
```text
LRM-CLAUSE-CITATION: files_scanned=440 agree=35 disagree=0 no_heading=0 no_line_ref=1560 \
                     no_edition=37 annex_ref=4 unaddressable_section=0 unresolved_file=0
```

### It binds structurally, or it declines to judge

A line reference is judged only when the census can say **which file it is in** — an explicit
`…/section-….md:N` path (whose directory also fixes the edition), the clause-adjacent forms
`§X.Y:N` and ``§X.Y (`:N`)``, or a bare `` `:N` `` continuing one of those inside a bounded span.
Everything else is counted in `no_line_ref`, `no_edition`, `annex_ref` or `unresolved_file` and
printed, so the reach is never mistaken for the population.

That discipline was learned the expensive way. The first cut resolved the file from the clause's
own major number and swept every `:N` up to the next `§`, and reported **160** disagreements. Read
row by row, most were the tool attributing a `furthest_position=`, a source-line reference or the
neighbouring citation's line to the wrong clause — a bug-ledger row is one physical line thousands
of characters long, so *"the next `§`"* is not a boundary. 160 was never a defect count. Tight
binding gives 31 judged rows: 24 real, all of them the one delay class, and 7 of a shape that
breaks the premise.

### The enclosure premise belongs to a citation shape — and both exceptions are structural

Two shapes are legitimately exempt. The first cut carried them as **seven hand-written exceptions**
keyed by `(citing file, clause, LRM file, LRM line)` — a key whose last component moves whenever the
LRM corpus is re-extracted. That is not a gate; it is a promise. Both are now recognised
**structurally, never by path**, and the table is deleted:

| shape | example | the structural signal |
|---|---|---|
| defined-here / absent-there | *"`interface_class_declaration` is defined (§8.26.1) but NOT referenced in `class_item` (`section-8-classes.md:95`)"* | **bracket scope** — two correct parentheticals about deliberately different places, and the clause's own group *closes* before the ref's group opens |
| a file that cannot answer | a §11.4 citation pointing into the clause-28 file | **addressability**, asked per *(file, cited clause)* — does this file carry any heading of that clause's major at all? |

Removing the list cost **zero reach**: `agree` is 33 with it and 33 without.

### A filename is a claim — and so was my first attempt to check it

The first version of that second rule tested a **file** against its own **filename**, using the
clause major most of its headings carried, and reported that *"17 of 124 vendored section files
carry a filename their own headings refute."* **That number is withdrawn.** The modal major
measures which clause is *biggest* in a file, not whether its name lies, and the two part company
the moment a file legitimately spans clauses:

| file | the first cut said | measured, member by member |
|---|---|---|
| `section-15-interprocess-synchronization-and-communication.md` | mis-titled; holds clause 16 | opens at **15.1**, runs to **16.18**, carries **26** clause-15 headings — *correctly named*; the defect is a missing **split** |
| `section-29-user-defined-primitives.md` | mis-titled; holds clause 0 | **29.1 → 29.10** — *not defective at all*; stray `## 0` / `## 1` noise dragged the modal |

And the control that was never run: **spanning is the norm, not a signal** — 34 of 55 files in
1800-2017, 25 of 41 in 1800-2023, and **17 of 28 in the edition the first cut reported as clean**.
What survives is at most **5** files in 1800-2017 and **2** in 1800-2023 whose filename number is
not a clause they hold a heading for, and each of those still owes individual adjudication before
it can be called a defect (`SV-CORPUS-GRAD.13t`).

The repair is to ask the question the census actually needs, which is about a **citation**, not a
file: *can clause X be checked against this file at all* — does it carry any heading of X's major?
That needs no filename, no threshold, and no claim about what the file is "for". The filename's
number is now read **nowhere** in the census; the section-vs-clause comparison went with it, having
fired on two perfectly correct citations of §11.4.12 into a file that carries 35 of its 39 headings
in clause 11.

⭐ The corrected rule judges **more**, not less: `agree` went 33 → 35 and `unaddressable_section`
fell 2 → 0. The "permanent hole in the doctrine's reach" the first cut reported was **the
instrument's, not the corpus's**.

A third rule guards the enclosure read itself: a heading whose major differs from the **cited**
clause's cannot be a subheading of it, and is skipped. `docs/verilog/2005/md/section-7-…md` carries
four stray `## 2 delays` / `## 3 delays` headings — fragments of §7.14's own delay-cardinality
prose, the very sentence this chapter opened with. Unfiltered, line 2328 resolves to clause `3`;
filtered, to §7.14. Keying that filter on the *file's* modal major, as the first cut did, was
latently wrong for a spanning file: in `section-15-…md` it would have skipped all 26 clause-15
headings and judged §15.x citations against clause 16.

### The census audited its own fix

Writing the correction, one clause was split into two — `§28.4 (:396) / §28.5 (:454)` — and the
first cut bound only `§X.Y:N` and explicit paths, not this repository's dominant `§X.Y (:N)`
spelling. Judged rows quietly fell from 35 to 17 while `no_line_ref` rose by 27: **the fix was
making the tree less checkable and the census was reporting it as clean.** Binding the
clause-adjacent form restored the reach and immediately failed three rows of that same new text — a
`§28.6` whose nearest edition token was `1364-2005`, so it resolved against a real but unintended
clause 28 in the other standard, and two bare line refs chained to the wrong neighbour, one of them
an Annex A line attributed to §7.4. All three were ambiguities in freshly written prose, caught
before the commit.

A census that gets cleaner because it stopped looking is the failure mode that looks most like
success. Ground truth therefore runs on **every** invocation — **18 pairs** covering all three
structural rules, including the two files the first cut got wrong (pinned in both directions), the
founding known-bad `§28.16 → :396` and an ancestor-citation known-good `§28.3 → :243` — and a miss
exits `7`, MISCALIBRATED, rather than printing a clean tree. It caught its own author immediately:
the noise-heading pair was written against the *first* stray heading rather than the innermost one,
and the census refused to run. That pair now asserts its own naive leg too, so it refuses once stale
instead of quietly proving nothing.

`--self-test` adds a RED control per structural rule, and each arm **carries its own subject**. That
too was learned rather than designed. The first version mutated each rule on the real tree and
asserted the census noticed; when the addressability rule was corrected, no citation in the
repository landed on an unaddressable pair any more, so the mutation changed nothing and the arm
reported itself **inert** — and failed, rather than passing. *A green mutation is a question about
the configuration before it is a verdict about the lock.* Each rule now has a synthetic probe driven
through the real pipeline and asserted in both directions, with the tree-level run kept as
corroboration that says **NOT EXERCISED** rather than *pass* when the repository does not contain
the shape.


---

## Cross-references

- [Debugging With `parseability_probe`](parseability-probe-debug.md) — trace
  levels, `--trace-rules`, the call-count dashboard, furthest-position, the
  predicate self-explaining trace (the parser-level detail this chapter builds on).
- [Grammar Well-Formedness & Well-Definedness](grammar-wellformedness.md) — what
  proof / witness / `UNKNOWN` mean and why `UNKNOWN`→0 is the trustworthiness number.
- [The Quality & Closure Model → THE EBNF IS THE SINGLE SOURCE OF TRUTH](quality-and-closure-model.md#-the-ebnf-is-the-single-source-of-truth-for-the-accepted-language)
  — why the one out-of-band validator exists, why it is a defect class being migrated
  away, and the load-bearing / deletability distinction the message-source probe measures.
- [The Semantic Store: Parser Memory](semantic-store.md) — the facts/scope model the
  store-gates query.
- KM card `cert-coverage-unknown-diagnostics` (`docs/knowledge/`) — the same
  protocol as a retrieval-indexed knowledge card.
- Decision `feedback_systematically_use_debug_toolbox` (`docs/decisions/`) — the
  standing directive that makes this protocol mandatory.
