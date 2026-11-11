# Schema Versioning

This chapter explains how the PGEN sv_preprocessor parser's AST shape is versioned, what guarantees consumers can rely on, and how to pin to a known shape. The authoritative numbers come from `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md`; where this chapter and the contract disagree, **the contract wins**.

## Two versioning axes

The sv_preprocessor parser carries **two** version numbers:

1. **Parser release version** — currently `1.0.16`. Tracks the parser library's release identity. Bumped on every functional change to the parser, including bug fixes, perf work, and grammar changes.
2. **AST-dump schema version** — currently `8`. Tracks the AST output shape. Bumped only when the output shape changes in a way consumers may need to adapt to. (Schema `4` lands at release `1.0.5`: `condition_text` gained a `-> $text` annotation, so a `condition_atom` "text" atom's `body` is now a flat matched-text string instead of the raw envelope — see the timeline's schema-`4` row. **Release `1.0.6` keeps schema `4`**: the `SVPP-0003` `condition_text` comment-awareness fix accepted strictly more input — a block comment with an operator char inside an `` `ifdef``/`` `elsif`` condition now parses — without changing any observable output shape, so it did **not** bump the schema. Schema `3` spanned releases `1.0.3`–`1.0.4`: the `1.0.4` `SVPP-0002` macro-comment correctness fix was the same shape-neutral kind.)

A single parser release can carry the same schema version as the previous release (no shape change) or a bumped schema version (shape changed). The two numbers move independently.

These numbers are taken from the integration contract's "Contract Identity" section, which records:

- Contract version: `1.0.10`
- Parser release version: `1.0.10`
- systemverilog_preprocessor AST-dump schema version: `7` (first release `1.0.9` — per-edition profiles, lexed passthrough text, directives anywhere on a line, a conditional group's unparsable line recorded, the `` `elsif `` condition an identifier; see the contract's schema-`7` row)
- Annotation count: **112** (across 60 distinct rules — 95 `return_object` + 14 `return_scalar` + 3 `return_array`)

The contract document `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md` is the authoritative source for all of these per release.

## What "shape change" means

Any of these triggers a schema version bump:

- A new return annotation lands on a previously-unannotated rule.
- An existing return annotation is restructured.
- A grammar rule changes shape in a way that's user-visible (new branch added, branch removed, a sub-rule renamed in a way that affects shape, the `macro_formals` `{first, rest}` list flattened — exactly what the `1.0.3` POST-SV-AUDIT fix did, see the schema-`3` row below, etc.).
- The default fall-through behavior of unannotated rules changes.

These do **not** trigger a schema bump:

- Pure performance optimizations that produce the same AST.
- Internal codegen reorganization that doesn't reach the output.
- Parser-side bug fixes that produce the same shape consumers were already relying on.
- **Strictly-more-permissive correctness fixes** that make previously-*rejected* valid input parse, without changing the AST shape of any input that already parsed. The `1.0.4` `SVPP-0002` macro-comment fix is exactly this: `` `define X a /*`*/ `` (a backtick inside a block comment in a macro body/default — valid SystemVerilog) was wrongly rejected at `1.0.3` and now parses to the **standard** `{kind: "text", body: $1}` `macro_body_fragment` shape; every input that parsed at `1.0.3` yields a byte-identical AST at `1.0.4`. A consumer never has to adapt — it can only see *more* inputs succeed — so this is a release bump with **no schema bump** (schema stays `3`). The `1.0.6` `SVPP-0003` fix is the direct sibling: `` `elsif x /* a || b */ `` (a block comment with an operator char inside an `` `ifdef``/`` `elsif`` condition — valid SystemVerilog) was wrongly rejected at `1.0.5` and now parses to the same `{kind: "text", body}` shape; every input that parsed at `1.0.5` yields a byte-identical AST at `1.0.6` (release bump, **no schema bump**, schema stays `4`).

The `1.0.2` `SVPP-0001` correctness fix **did** bump the schema (`1` → `2`): although it fixed a bug, it changed the user-visible `pp_if_branch.keyword` shape (was the malformed `"<invalid_sequence_access>"` object, now the typed `{kind: "ifdef"|"ifndef"}` `pp_if_keyword` polarity discriminator) and added two return annotations. It restructured a shape a consumer could have observed, so it is a breaking change under the policy below, not a transparent fix.

The `1.0.3` POST-SV-AUDIT `macro_formals` Category-A correction **also** bumped the schema (`2` → `3`): the static-conclusive audit (`docs/POST_SV_AUDIT_LEDGER.md`, `PGEN-POST-SV-AUDIT-0002`) found `macro_formals` exposed the raw `{first, rest}` iteration envelope — `rest` was the raw `[[comma, macro_formal], …]` separator envelope a consumer had to walk past. It was corrected to the canonical extraction-spread `[$2, $3::2*]` so `pp_define.formals` is now a **clean flat `macro_formal[]` list**. This restructured `pp_define.formals` in a consumer-visible way (a `1.0.2` consumer that walked `formals.first` + `formals.rest[][1]` must repin), so it is a breaking change. It did **not** change the annotation count: `macro_formals` is still one rule / one annotation — only its `annotation_type` changed `return_object` → `return_array` and its `normalized_text` `{first: $2, rest: $3}` → `[$2, $3::2*]`. This is **not** a released-parser bug (no `<invalid_sequence_access>`, no crash — it is a clean Category-A shape improvement); it is a deliberate audit-driven shape correction and is **not** logged in `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`.

The sv_preprocessor grammar was typed in a single comprehensive batch (SVPP-Slice-1, 64 annotations / 27 rules) rather than the long slice-by-slice cadence used by the main SystemVerilog campaign, so the sv_preprocessor schema timeline is short. A follow-up correctness fix (parser release `1.0.2`, schema `2`, landed 2026-05-16) brought the inventory to 66 annotations / 28 rules; the POST-SV-AUDIT `macro_formals` Category-A correction (parser release `1.0.3`, schema `3`, landed 2026-05-17) kept the inventory at 66 annotations / 28 rules but changed `macro_formals` from `return_object` to `return_array` — see the schema-`3` and schema-`2` rows below and the contract's Highlights. Subsequent shape-affecting slices each get their own contract-version row and a [Changelog Index](changelog-index.md) entry.

## Byte-equivalence guarantee

For any input the parser accepts, the AST dump is **byte-deterministic** for a given parser-release version: object keys in canonical (alphabetical) order, canonical number formatting, no embedded timestamps or hashes. Re-running the parse on the same input produces an identical JSON value. Whitespace is configurable via `AstDumpOptions.pretty` but the underlying JSON value is the same.

This determinism is a **hard guarantee** of the schema. Any non-determinism is a bug — please report via `docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md`.

## Schema version timeline

This table mirrors the "Schema Versioning" table in `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md`. The contract is authoritative for the live state.

| Schema version | First parser release | Notable changes |
|---|---|---|
| 8 (unchanged by `1.0.12`, `1.0.13`, `1.0.14`, `1.0.15` and `1.0.16`) | 1.0.11 | **The carrier holds the bytes it dropped, the file's end belongs to the grammar, and a macro default closes where §22.5.1 says (`SV-CORPUS-GRAD.13c.2v.22`; ledger `SVPP-0017` – `SVPP-0021`).** Additive: `end` on a text run, a `malformed_directive` and a `define` (the terminator as a string); `body` on `blank_line`, `celldefine`, `endcelldefine` and on the nine fragment kinds and four default-atom kinds that had none (`[trivia, spelling]`); `text` on `blank`; `open` / `close` on `paren_group`; the default-atom kinds `square_group` and `curly_group`. Changed without losing a byte: an `inline_trivia` slot holds one string where it held several (`[" ", "/* c */", " "]` is now `[" /* c */ "]`; join it, as the list always promised); a file whose last bytes are layout with no newline gains a final `blank_line`. Verdicts: `` `undef `` and the `` `ifdef `` family accept an escaped name; a default may hold a comma or `)` inside a matched pair or an escaped identifier; `` `define W(a = x[1) ] `` is refused, its `)` the pair's. |
| 7 | 1.0.9 | **Per-edition profiles (`sv_2017` default, `sv_2023`, `sv_2023_tolerant`, `verilog_2005`), lexed passthrough text, directives anywhere on a line, and five corrected trees (`SV-CORPUS-GRAD.13c.2v.8` – `.14`; ledger `SVPP-0010` – `SVPP-0014`; breaking for conditionals and macro text).** An `` `elsif `` branch is `{macro, tail, items}` (was `{condition: {atoms}}`); a conditional's `tail` holds only a trailing comment, any other text being the group's first item; a group line that does not parse is a `malformed_directive` item; a condition may be a macro usage or (under `sv_2023`) an expression tree; a directive in macro text is a `directive` fragment; a formal list never falls back to an object-like define; a formal default's `text` atom carries a comment it opens with in its text (`[[], "/*c*/ 1"]`, was the comment in its layout — `.13c.2v.16`, so a default that is only a comment parses); a macro usage's `arguments` span is lexed per §22.5.1 (`SVPP-0015`). See [Editions and Profiles](profiles.md) and the [Changelog Index](changelog-index.md). |
| 6 | 1.0.8 | **Every IEEE 1800 clause-22 directive, a line that opens with a macro usage, and three corrected trees (`SV-CORPUS-GRAD.13c.2v.1` – `.7`, ledger `SVPP-0005` – `SVPP-0009`; breaking for the corrected classes).** Found by the first corpus reading of this parser: the generated parser refused 4,477 of the 16,336 SystemVerilog corpus files at `1.0.7`. **New `pp_item` kinds** (`resetall`, `undefineall`, `unconnected_drive`, `nounconnected_drive`, `pragma`, `line`, `begin_keywords`, `end_keywords`), a third `include_path` kind (`macro`), two `macro_body_fragment` kinds (`line_continuation`, `escaped_quote`); a passthrough line may open with a macro usage. **Changed trees:** a backslash-continued define body is one define (was cut at its first line, the rest a stray passthrough item); `` `define M (x) y `` is object-like (was function-like); a plain string literal and a `//` comment are each ONE text fragment of macro text (were split at `(` `)` `,` `?` `:`); a quoted comma in a default no longer breaks the formals; `` `include "a.sv" x `` is refused (was accepted). Branch indices of `pp_item` and `macro_body_fragment` shift (dispatch on `kind`, never on the index). Annotation inventory `68 → 100`, distinct rules `31 → 46`. |
| 5 | 1.0.7 | **`SVPP-0004` macro-default balanced-parentheses correction (breaking for the two buggy shapes).** A default on the LAST formal (`` `define M(a=x) y``) parsed to `formals: []` with the `(…)` routed into the body; now structured formals, and a parenthesized default is one `{kind: "paren_group", atoms}` atom. |
| 4 | 1.0.5 (also spans 1.0.6) | **`1.0.6` addendum — `SVPP-0003` `condition_text` comment-awareness fix (schema-neutral, `GRAMMAR-WELLFORMED.H.5.5`).** `condition_text := inline_trivia /[^`(),?:!\|&\r\n]+/` was not comment-aware (its content class admits `/` and `*`), so it ate a comment's `/*` then halted at an operator char (`(`,`)`,`?`,`:`,`!`,`\|`,`&`) or backtick *inside* the comment — `condition_expr` could not span the comment and a valid `` `ifdef``/`` `elsif`` condition containing such a comment was wrongly rejected at `1.0.5`, so the enclosing `pp_conditional` could not close. Fixed in `1.0.6` by making the rule comment-aware with the proven `SVPP-0002` idiom (`/(?:\/\*([^*]\|\*+[^*\/])*\*+\/\|[^`(),?:!\|&\r\n])+/`, the `/*…*/` alt tried FIRST) **and** dropping its now-redundant leading `inline_trivia` (keeping it would re-consume, as trivia, a comment-only `condition_text` the generator emits as content). `condition_text` stays `-> $text`; the `$text` span is byte-identical for every previously-parseable input (`` `elsif abc`` → `body:" abc"`). Accepts strictly more, narrows nothing → **no schema bump** (inventory unchanged `67`/`29`); released-parser bug `SVPP-0003` (status `Released`, fixed `1.0.6`), locked by the `condition_comment_special_char` sample. **`1.0.5` (original schema-`4` change) — `condition_text` annotated `-> $text` (consumer-visible, `GRAMMAR-WELLFORMED.H.5.1.3.2`).** `condition_text := inline_trivia /[^`(),?:!\|&\r\n]+/` previously had **no** return annotation → it produced the raw `inline_trivia`+content envelope, so a `condition_atom` text atom `{kind:"text", body:$1}` surfaced `body` as that envelope (for `` `elsif abc`` → `body` was `[[" "], "abc"]`). It now declares `-> $text`, so `body` is the **flat matched-text string** (`" abc"`). This is the long-anticipated "annotate the literal-text runs" milestone — realized for `condition_text` specifically because it is a flexible **same-line** `condition_atom+` list element (its successors are excluded-delimiter atoms that self-delimit, or another text run that merges harmlessly), so it needs no line terminator; the line-oriented runs `directive_tail` / `non_directive_text` (which DO need a terminating newline) deliberately stay raw-envelope. **Motivation:** the un-annotated rule made the stimuli generator inject a spurious trailing `\n` after a generated `condition_text` (its `\n`-excluding content class drove the word-boundary trailing guard to emit a newline), prematurely ending a `` `elsif`` line and stranding a following `` `"`` stringize at a `pp_item` boundary — the lone svpp certificate-coverage `sample_parse_failures` residual. The `$text` annotation marks the rule one atomic lexical span (LEXICAL-ANNOTATIONS.6), which suppresses that trailing guard (declarative Level-1 fix, no engine change). **Result:** svpp `--report-certificate-coverage` `sample_parse_failures` `1 → 0` (deterministic, seeds 0 and 7); annotation inventory **66 → 67** (the new `return_scalar`); distinct annotated rules **28 → 29**. Same accept set (no grammar acceptance change — only `condition_text`'s emitted shape). Gate-locked by the `condition_text` `return_scalar` entry in `systemverilog_preprocessor_v1.json`. AST-dump schema version field value: `4`. |
| 3 | 1.0.3 | **`macro_formals` Category-A AST-shape correction (POST-SV-AUDIT, breaking, not a parser bug).** `macro_formals` no longer exposes the raw `{first, rest}` iteration envelope. The POST-SV-AUDIT.2.1 static classification (`docs/POST_SV_AUDIT_LEDGER.md`, `PGEN-POST-SV-AUDIT-0002`) found `macro_formals := lparen macro_formal (comma macro_formal)* rparen -> {first: $2, rest: $3}` was a static-conclusive Category-A raw-envelope misuse — `rest` surfaced the raw `[[comma, macro_formal], …]` separator envelope, forcing consumers to index past the `comma` separator. Corrected to the canonical extraction-spread `macro_formals := lparen macro_formal (comma macro_formal)* rparen -> [$2, $3::2*]` (drop the semantically-irrelevant `comma`; emit a clean flat `macro_formal` list — the `object_properties` reference idiom). For input `` `define M(a, b, c) a+b+c `` `pp_define.formals` was `{"first": {"default": [], "name": [[], "a"]}, "rest": [[[[], ","], {"default": [], "name": [[" "], "b"]}], [[[], ","], {"default": [], "name": [[" "], "c"]}]]}`; it is now `[{"default": [], "name": [[], "a"]}, {"default": [], "name": [[" "], "b"]}, {"default": [], "name": [[" "], "c"]}]` — a clean flat list of `macro_formal` `{name, default}` objects. No `<invalid_sequence_access>` (a clean Category-A shape improvement, **not** the inline-alternation corruption class of `SVPP-0001`). Annotation count **unchanged 66 / 28 distinct rules** — `macro_formals` is still one rule / one annotation; only its `annotation_type` changed `return_object` → `return_array` and `normalized_text` `{first: $2, rest: $3}` → `[$2, $3::2*]`, so the surface is now **65 `return_object` + 1 `return_array`** (was all 66 `return_object`). Same accept set. This is **not** a released-parser bug (not logged in `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`) — a deliberate audit-driven correction. **`1.0.4` addendum (schema stays `3`, `SVPP-0002`):** `macro_default_text` / `macro_body_text` were `:= inline_trivia /[^`(),?:\r\n]+/` — the content regex was not comment-aware, greedily eating a `/*` then halting at a backtick *inside* the `block_comment`, so valid SV with a backtick inside a comment in a macro body / function-macro default (e.g. `` `define X a /*`*/ ``) was wrongly rejected at `1.0.1`–`1.0.3`. Fixed in `1.0.4` by making both rules comment-aware (`/(?:\/\*([^*]\|\*+[^*\/])*\*+\/\|[^`(),?:\r\n])+/` — the proven `systemverilog.ebnf` `timeunit_separator_trivia`/`block_comment` idiom): a `/* … */` comment is matched atomically; the unchanged `[^`(),?:\r\n]` branch still excludes a bare backtick. **No schema bump** — un-annotated rules (inventory unchanged `66`/`28`); every input that parsed at `1.0.3` yields a byte-identical AST at `1.0.4`; only previously-*erroring* inputs now succeed, with the standard `{kind:"text", body:$1}` shape. A released-parser bug (`SVPP-0002`, status `Released`, fixed `1.0.4`) — logged in `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`; locked by the `macro_body_comment_backtick` sample. AST-dump schema version field value: `3`. |
| 2 | 1.0.2 | **`SVPP-0001` correctness fix (breaking).** `pp_if_branch.keyword` no longer emits the malformed `"<invalid_sequence_access>"` object for `` `ifdef`` / `` `ifndef`` conditional input. The inline alternation `(kw_ifdef \| kw_ifndef)` that was the lead element of `pp_if_branch` (corrupting the positional model so the bare `keyword: $1` mis-recursed) is lifted into a **named** rule `pp_if_keyword := kw_ifdef -> {kind: "ifdef"} \| kw_ifndef -> {kind: "ifndef"}` — the proven `rtl_const_expr` RTL-CE-Slice-2 / `systemverilog.ebnf` op-chain idiom. `pp_if_branch`'s annotation is **unchanged** (`{keyword: $1, macro: $2, tail: $3, items: $5}`); only `$1` now binds the clean named rule, so `if_branch.keyword` is now the typed polarity object `{kind: "ifdef"}` (or `{kind: "ifndef"}`). Annotation inventory **64 → 66** (the 2 new `pp_if_keyword` `return_object` branches); distinct rules **27 → 28** (the new `pp_if_keyword`). Same accept set (no grammar acceptance change — purely the alternation lift + its 2 branch annotations). AST-dump schema version field value: `2`. |
| 1.0.0 | 1.0.1 | **SVPP-Slice-1** — initial 64-annotation baseline (27 distinct rules). `pp_item` dispatch (10 kinds), 7 directive shapes (`define` / `undef` / `include` / `timescale` / `default_nettype` / `celldefine` / `endcelldefine`), `include_path` / `nettype_value` / `time_literal`, conditional-compilation tree (5 nodes), `condition_expr` / `condition_atom` (12 kinds), `macro_formals` / `macro_formal` / `macro_default_value` / `macro_default_atom` (8 kinds) / `macro_body` / `macro_body_fragment` (9 kinds), passthrough lines — all typed in one comprehensive batch. Same accept set as the pre-typing baseline. **NOTE:** the `pp_if_branch.keyword` shape in this baseline was defective (`SVPP-0001`, the inline-alternation-`$N` `"<invalid_sequence_access>"` malformation) — see schema `2` for the correction. AST-dump schema version field value: `1`. |
| 0.1.0 | 1.0.0 | **Foundation baseline.** Grammar (`grammars/systemverilog_preprocessor.ebnf`) un-annotated except for the `systemverilog_preprocessor_file -> {type, items}` root. AST dump is the recursive-envelope shape across all other rules. |

> Note on the version columns: the contract's "Schema version" column uses the integer `6` / `5` / `4` / `3` / `2` rows plus the `1.0.0` / `0.1.0` milestone labels above; the AST-dump schema version consumers pin against is the integer **`4`**. That integer is **not** a runtime field of `AstDumpPayload` (the real struct is `dump_json`/`truncated`/`full_bytes`/`emitted_bytes`) — you pin it from this contract/book at integration time, not by reading the payload (see [Walking the AST](walking-the-ast.md)); use the contract's milestone labels when reading the changelog.

## How to pin to a known shape

1. **Record the parser-release version** your downstream code was written against — `1.0.10` as of this writing. It is recorded in `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md` § "Contract Identity".
2. **Pin the AST-dump schema version you built against** — currently `8`, from `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md` § "Contract Identity". This is a *compile-time constant in your consumer*, **not** a field of `AstDumpPayload` (that struct exposes only `dump_json`/`truncated`/`full_bytes`/`emitted_bytes`). Check `truncated`, parse `dump_json`, then walk against the schema you pinned; re-validate the pin against the contract whenever you bump PGEN:

   ```rust
   // Schema version you integrated against, from the contract:
   const SVPP_AST_SCHEMA_VERSION: u32 = 7;

   let payload = outcome.ast_dump.expect("Success carries an AstDumpPayload");
   if payload.truncated {
       return Err("sv_preprocessor AST dump truncated (dump_json holds the diagnostic envelope)".into());
   }
   let root: serde_json::Value = serde_json::from_str(&payload.dump_json)?;
   // SVPP_AST_SCHEMA_VERSION drives which walker you compiled;
   // re-check the contract's Schema Versioning table on every PGEN bump.
   // (schema 2 added pp_if_keyword: if_branch.keyword is now
   // {kind: "ifdef"|"ifndef"}, was the SVPP-0001 malformed object at 1.
   //  schema 3: pp_define.formals is now a clean macro_formal[] list,
   //  was the raw {first, rest} envelope at schema 2 — POST-SV-AUDIT.
   //  schema 4: a condition_atom {kind:"text"} atom's `body` is now a flat
   //  matched-text string (e.g. " abc"), was the raw [[" "], "abc"] envelope
   //  at schema 3 — condition_text gained `-> $text`, GRAMMAR-WELLFORMED.H.5.1.3.2.
   //  schema 5: a parenthesized macro default is one {kind:"paren_group"} atom — SVPP-0004.
   //  schema 7: elsif {macro, tail, items}; malformed_directive group items; condition objects;
   //  schema 6: eight new pp_item kinds, a define body continues across `\`-newline,
   //  string literals and // comments are whole text fragments — SV-CORPUS-GRAD.13c.2v.)
   match SVPP_AST_SCHEMA_VERSION {
       6 => walk_schema_v6(&root),
       7 => walk_schema_v7(&root),
       other => return Err(format!("unsupported sv_preprocessor schema version: {other}")),
   }
   ```

3. **Vendor or pin the generated parser.** The sv_preprocessor parser is on-demand-only (see [Build Recipe](build-recipe.md)); vendor `generated/systemverilog_preprocessor_parser.rs` against the recorded parser-release version, or build it in CI from the pinned `grammars/systemverilog_preprocessor.ebnf`.
4. **When you bump PGEN**, scan the [Changelog Index](changelog-index.md) for shape-change rows that affect the directives you consume, and re-run your walker's test corpus.

## Additive vs breaking changes

Within a single integer schema version, shape changes are intended to be **additive** wherever possible:

- **Additive (no integer schema bump expected):** a new optional field on an existing typed object, a new `kind` value on a dispatch rule for a previously-unparseable construct, a new typed shape on a rule that was previously raw envelope. Consumers using the unknown-shape fallthrough from [Walking the AST](walking-the-ast.md) keep working; consumers that hard-match a closed `kind` set must extend it.
- **Breaking (integer schema bump):** renaming or removing a field on an existing typed object, changing a `kind` discriminator value, restructuring the `macro_formals` `{first, rest}` list into a flat array (the `1.0.3` POST-SV-AUDIT schema-`2`→`3` change did exactly this), or changing the default fall-through of an unannotated rule in a way that moves data consumers were already reading.

The contract's bump-trigger guidance is the binding policy; this section paraphrases it for walker authors. A consumer that (a) branches on its pinned `SVPP_AST_SCHEMA_VERSION` constant, (b) treats absent optionals as `[]`, and (c) uses the unknown-shape fallthrough is resilient to additive changes and fails loudly — not silently — on breaking ones.

## The release ceremony

A release of this parser moves more than this parser. Its generated module is linked into the one `parseability_probe` every family's readings name, so a release re-derives the SystemVerilog readings on the new bytes and checks that nothing moved. The steps are one tracked script, `scripts/svpp_release_ceremony.sh`, and the release is its parameter:

```bash
bash scripts/svpp_release_ceremony.sh prep --scratch rust/target/svpp14
bash scripts/svpp_release_ceremony.sh run --scratch rust/target/svpp14 --previous rust/target/svpp13
```

`prep` runs on the release's source before a byte is generated: the doctrines, because a source breach found at the commit throws the re-key away, then the before-copies. `run` is strictly sequential, in six phases:

| phase | what it does | what stops it |
|---|---|---|
| `build` | regenerates the parser, builds the debug pair and the release probe, keeps a copy of each | the SystemVerilog fingerprint moved |
| `tests` | the family's tests on the regenerated parser | any failure |
| `family` | the corpus census under three profiles, the bank, the stress test, the certificate over 32 seeds, the family's gates, reproducibility, the library suite, clippy, parse cost | an unadjudicated rejection, a refused sample, a closure surface that is not true |
| `mirror` | the four gates only the push mirror runs that read a grammar | any of them red, because the re-key must not run after it |
| `rekey` | the three raw lanes and the three pipeline readings on the new bytes, the AST sweeps, the re-adjudication, the derived censuses | a verdict, an AST or a key that moved |
| `final` | the derived status blocks, the books, the last binary verification | any of them red |

Each step stops the chain on its own printed verdict, not only its exit code, because a closure gate exits 0 with its surface false. `--resume` skips what is recorded as passed and refuses if the source moved since; with `--rerun-from STEP` it runs that step and every one after it again, for a tool fixed after its step ran. Since `1.0.14` the three pipeline readings measure with the release probe, and the library's expansion tool is the debug `ast_pipeline` the build phase makes, test-run before the corpus. `--accept STEP=REASON` lets one named step pass red and keeps the reason in the run's `steps.tsv`.

### What "nothing moved" is compared against

`scripts/sv_rekey_movers.py compare` holds every before-copy to the digest the tracked reports at the last commit name for that dump. A copy from another release has other wall-clock columns, so another digest, and is refused. A release that rewords a preprocessor message declares it with `--messages-may-move`: a row whose only change is its message is counted apart, and a moved verdict still stops the chain.

```text
REKEY-MOVERS: IDENTICAL files=20 rows=147885 digests_held=18 baseline=09e8d87238ea rev=HEAD
```

### How long it takes

Each row is a run on this repository's 24 GB shared host, read from its logs (`docs/tasks/artifacts/sv_corpus_grad/svpp_ceremony_durations.tsv`). `python3 scripts/svpp_ceremony_durations.py estimate` prints what to quote, and the whole span is the number to quote, not a phase.

<!-- BEGIN DERIVED svpp_ceremony_durations.py markdown -->

| release | whole | build | tests | family | mirror | re-key | final | lane jobs | lane probe | note |
|---|---|---|---|---|---|---|---|---|---|---|
| `1.0.10` | 5 h 27 min | 27 min | 2 min | 49 min | 1 h 16 min | 2 h 49 min | 4 min | 5 | debug | a quieter host; the whole leaves out two sweeps that release added after final (48 min) |
| `1.0.11` | 7 h 14 min | 31 min | 1 min | 1 h 03 min | 1 h 37 min | 3 h 27 min | 4 min | 4 | debug | the family chain stopped once and was resumed 31 min later; inside the whole |
| `1.0.12` | 16 h 41 min | 44 min | 5 min | 1 h 08 min | 3 h 07 min | 5 h 26 min | 4 min | 3 | debug | two re-keys: ENGINE-NEUTRALITY refused the first at the commit (4 h 47 min). The re-key and build cells are the second run's; the whole spans both |
| `1.0.13` | 9 h 01 min | 41 min | 1 min | 1 h 32 min | 1 h 43 min | 5 h 01 min | 4 min | 3 | debug | a shared host, 85-88 % Memory Used at the lanes' peak |
| `1.0.14` | 23 h 33 min | 35 min | 4 min | 1 h 50 min | 1 h 54 min | 11 h 32 min | 4 min | 3 | release | the driver's first run and the lanes' first on the release probe; the whole holds a 7 h 33 min stop at the director's handoff and a 9 h 43 min wait for room before one lane, both since removed; each lane ran in 12 to 15 min |
| `1.0.15` | 3 h 50 min | 28 min | 3 min | 1 h 02 min | 1 h 13 min | 58 min | 4 min | 3 | release | one stop, at the AST shape gate (its rule inventory re-pinned by hand), resumed 2 min later; no wait for room; each lane ran in 12 to 14 min |
| `1.0.16` | 3 h 55 min | 25 min | 2 min | 1 h 11 min | 1 h 15 min | 58 min | 4 min | 3 | release | no stop and no wait for room; the stress step's first run under four profiles (17 min); each lane ran in 12 to 14 min |

<!-- END DERIVED svpp_ceremony_durations.py -->

The re-key has grown because its three pipeline readings were given fewer parallel jobs as other work came to share the host, not because the work grew: the counts in every row are the same.

## Reporting drift

If you observe an AST shape that disagrees with this book, the contract, or the live inventory `generated/systemverilog_preprocessor_return_annotations.json`:

1. Confirm against the machine-checkable inventory (`generated/systemverilog_preprocessor_return_annotations.json` / `rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json`, 100 entries; identical tuples — the contract-embedded copy omits only the cosmetic `raw_text` field).
2. If the inventory agrees with what you observe but the contract does not, the contract is authoritative for intended behavior — file via `docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md`.
3. Accepted released-parser bugs are tracked in `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`.

## Future major version

Schema `4` (release `1.0.5`) took the **first step** of this milestone: `condition_text` is now annotated `-> $text` (see the schema-`4` row). The remaining literal-text runs are now split by a deliberate, role-based decision: `macro_body_text` / `macro_default_text` are candidates for the same `$text` treatment if a future slice needs it (flexible same-line content), while `directive_tail` / `non_directive_text` deliberately **remain raw envelope** because they are line-oriented (they need a terminating newline, so they must not be marked atomic). The terminal/regex leaves (`identifier` / `macro_name`, …) remain raw by design. A further schema milestone will land if and when the remaining text-run decisions are made and the shape definitions move to a locked tier. Downstream integrators should treat the embedding surface as real but keep an eye on the live blocker list and the [Changelog Index](changelog-index.md). Note that, per the integration contract, sv_preprocessor does **not** yet publish a dedicated general-purpose embedding API profile the way `systemverilog`, `vhdl`, or `regex` do — the stable surface is the generic `parse_grammar_profile*` family (see [Public API Surface](public-api.md)).
