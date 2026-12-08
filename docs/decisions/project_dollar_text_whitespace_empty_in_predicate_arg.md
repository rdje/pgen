---
name: project-dollar-text-whitespace-empty-in-predicate-arg
description: LATENT PIPELINE FINDING — a `-> $text` (MatchedText) rule that matches a BARE WHITESPACE literal reaches a `post` `@predicate` positional arg as an EMPTY string, not the whitespace char, in the regex grammar (`@whitespace_sensitive: true`). Every non-whitespace literal AND every escape spelling (`\x20`/`\t`/`\040`) resolves correctly; only a bare whitespace literal empties. Surfaced tools-first during REGEX-PCRE2-FIDELITY.4.5.c (a `value_compare_codepoint("" > "!") → None` over-block); worked around at the grammar layer (whitespace endpoints excluded from `class_range_decodable_atom`), NOT root-fixed in the engine. Recorded for a future parser-agnostic pipeline investigation.
metadata:
  node_type: memory
  type: project
  created: 2026-07-09
  owning_tree: REGEX-PCRE2-FIDELITY
---

**THE FINDING (tools-first, proven by runtime trace).** In the `regex` grammar (`@whitespace_sensitive:
true` — whitespace is significant, never auto-skipped), a rule `R = <atom> -> $text` whose `<atom>`
matches a **bare whitespace literal** (a literal space / tab / … via `class_literal → whitespace`)
reaches a `post` `@predicate`'s **positional argument** as an **EMPTY string** (`""`), not the
whitespace character. Concretely, for `descending_class_range` gated by
`@predicate { name: value_compare_codepoint, args: [$1, gt, $5], phase: post }`:

```
[ -!]  →  value_compare_codepoint(""  > "!")  → None   ← $1 (space endpoint) resolves EMPTY
[a- ]  →  value_compare_codepoint("a" > "")   → None   ← $5 (space endpoint) resolves EMPTY
[b-a]  →  value_compare_codepoint("b" > "a")  → Some(true)   ← non-whitespace: correct
[\x20-!] → value_compare_codepoint("\\x20" > "!") → Some(false) ← escape spelling: correct
[α-β]  →  value_compare_codepoint("α" > "β")  → Some(false)   ← unicode literal: correct
```

The emptiness is **whitespace-literal-specific** and **position-independent** (either `$1` or `$5`).
`$text` compiles to `ParseContent::Terminal(&parser.input[start_pos..parser.position])`
(`ast_return_transform.rs:91`) — a correct source span in the RETURN codegen — but the value the `post`
predicate's positional-arg resolution hands to the runtime for a bare-whitespace match is empty (the
whitespace-only span is not recovered on that path). `scalar_text` does NOT trim (verified), so the
empty comes from arg resolution, not a downstream trim.

**WHY IT MATTERS.** A `None`/inapplicable predicate on a NEGATIVE-LOOKAHEAD alternative is
**non-blocking**, so the guarded rule SUCCEEDS — an over-block: `descending_class_range` wrongly matched
ASCENDING whitespace ranges (`[ -!]`, `[ --]`, `[\t-a]`), which surfaced as a
`regex_pcre2_compile_oracle_gate` regression (false_reject `48→50`). This is the SAME failure mode as an
undecodable escape endpoint (`\Q..\E`/`\u{}` → decode `None`).

**WHAT WAS DONE (`.4.5.c`, NOT a root fix).** Scoped at the GRAMMAR layer, matching the existing
`\Q..\E`/`\u{}` deferral: `class_range_decodable_atom` spells out the NON-WHITESPACE `class_literal`
alternatives directly (`class_range_decodable_escape | letter | digit | class_safe_special |
unicode_char`), dropping the `whitespace` branch, so `descending_class_range` never forms for a
bare-whitespace endpoint (a whitespace ESCAPE spelling `\x20`/`\t` stays gated). Descending
bare-whitespace ranges therefore stay validator-owned (join the `.4.5.d` deferred set). Restored oracle
`2189/1867/274/48`, cert `249/249 UNKNOWN=0`. This is in-hierarchy scoping ([[feedback_no_workarounds_fix_hierarchy]]),
NOT a masking of shipped-behavior — released `--parse` verdicts are byte-identical throughout.

**THE OPEN ENGINE QUESTION (for a future investigation).** Whether the empty-`$text`-for-a-bare-
whitespace-match is GENERAL across parsers/grammars (any `-> $text` over a whitespace-matching subrule
feeding a `post`-predicate positional arg) or specific to how whitespace-sensitivity interacts with the
predicate-arg raw capture (`semantic_capture_raw_for_post` in the generated parser). If general, the fix
is a parser-agnostic pipeline correction (the raw-capture path must recover the whitespace-only span)
that would benefit every grammar — [[feedback_ast_pipeline_parser_agnostic]] /
[[feedback_features_parser_agnostic_enable_all_parsers]]. Related surfaced quirk (also deferred): a POST
predicate on a TOP/ENTRY rule with a leading literal and no `->` mis-resolves its positional args (the
`.4.5.c` direct-on-`class_range` attempt). Both are recorded here as pointers, not yet root-caused.
Relates to [[project_rule_span_value_compare_primitive]] (the `value_compare_codepoint` consumer).

**2026-12-02 (`PGEN-REGEX-PCRE2-0069`): a second spelling, and an owner.** A backslash before a whitespace character
shares the failure: its text reaches the same predicate as a LONE BACKSLASH (`value_compare_codepoint("\\" > "a") →
None`, traced on `[\ -a]` with the debug probe of regex release `1.1.114`). The sentence above, "escape spelling:
correct", holds for `\x20`, `\t` and `\040`; it does not hold for that spelling, and every release measured refused a
valid range by it (ledger `REGEX-0135`; repaired at the grammar layer in release `1.1.115` by keeping the spelling out
of the rule, as the bare character is). A variant in which the endpoint rule returns a constant `\xHH` spelling for
that form was refused the same way on the interpreter; why is not traced. The engine's side now has a leaf: `ENGINE-UNIVERSAL-SERVICES.140`.

**2026-12-08 (`PGEN-REGEX-PCRE2-0077`): the cause, proven on the interpreter.** The span is not lost: the text is
TRIMMED. A resolved argument passes through `coerce_unified_semantic_scalar` (`rust/src/parse_harness_interpreter.rs`,
and the twin that `rust/src/ast_pipeline/ast_based_generator.rs` emits, read in the generated regex parser). It trims
the text, tests the trimmed text for a boolean, a number and an identifier, and returns the TRIMMED text as the
string. A blank becomes empty, and a backslash before a blank becomes a lone backslash: both spellings, one cause.
Proof with no build: an end point made to read a blank and a letter (` q`, `q `, ` q `) reaches the check as `"q"`
(`value_compare_codepoint("b" > "q") → Some(false)`). So the open question above is answered: no span has to be
recovered, the argument has to keep the text as read; and, the trim being unconditional in the code, the defect is not
tied to a grammar's whitespace setting. The variant with a constant spelling is explained as well:
a positional argument receives what its rule returns; written `-> "\\x20"` the constant arrives with both backslashes
and the check answers nothing; written `-> "\x20"` the check decides (`[b- ]` refused, `[ -a]` accepted). The repair,
and what to measure before it, are in the leaf `ENGINE-UNIVERSAL-SERVICES.140`.
