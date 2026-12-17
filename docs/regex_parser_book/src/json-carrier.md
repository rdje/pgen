# The Json Carrier

The **Json carrier** is the typed shape a grammar rule's return annotation produces — the variant downstream consumers will spend most of their time inside. This chapter explains where it comes from, when it appears, and how consumers should treat it.

> **Representation update (2026-07-16, `PGEN-RGX-0078-0105`).** The parser now carries
> this typed shape natively as **`ParseContent::Shaped(PgenValue)`** — an arena-backed,
> `Copy` value representation that replaced the eager `serde_json::Value` construction
> inside the parse (a −32% parse-time landing). Three facts keep this a non-event for
> almost every consumer:
>
> 1. **The serialized typed-AST JSON is byte-identical.** `Shaped` serializes under the
>    same `"Json"` wire tag, and `PgenValue`'s serializer mirrors `serde_json::Value`'s
>    formatter exactly (proven by a byte-identity oracle suite plus the all-grammar
>    differential-equivalence gate). If you consume the parser's JSON output — the
>    normal integration path — nothing changed, not by one byte.
> 2. **Native-Rust embedders match `Shaped` instead of `Json`.** A `match` arm reading
>    `ParseContent::Json(value)` should become `ParseContent::Shaped(value)` over
>    `PgenValue`, or call `content.to_json_value()` to obtain the same owned
>    `serde_json::Value` as before (one conversion, at your boundary instead of inside
>    the parse).
> 3. **Every shape documented below is unchanged.** The tables and examples in this
>    chapter describe the *logical* JSON shapes, which are identical in both
>    representations; where a snippet shows a `Json(value)` arm, read it as the
>    serialized view or use the `Shaped`/`to_json_value()` forms above natively.
>
> `PgenValue` mirrors the six JSON value types variant-for-variant
> (`Null`/`Bool`/`Int`+`UInt`+`Float`/`Str`/`Array`/`Object`); objects are key-sorted
> exactly like `serde_json::Map`, and its composite payloads are arena slices owned by
> the same `NodeArena` whose lifetime already governs `ParseNode`.

## What it is

The Json carrier is the runtime representation of the typed shape that a grammar rule's return annotation produces. It carries any of the six JSON value types:

- `Value::Object(Map<String, Value>)` — for `-> {...}` annotations.
- `Value::Array(Vec<Value>)` — for `-> [...]` annotations.
- `Value::String(String)` — for `-> "..."` annotations.
- `Value::Number(Number)` — for numeric literal annotations and integer-coerced `@transform` matches.
- `Value::Bool(bool)` — for `-> true`/`-> false` annotations.
- `Value::Null` — for `-> null` annotations (added in the slice that introduced typed `counted_quantifier_body` `{min, max:null}` for the unbounded `{n,}` form).

## When it appears

The codegen emits `ParseContent::Shaped(...)` (serialized as `"Json"`) whenever a rule has an explicit return annotation that lifts the rule's output into a typed shape. The current set of annotated rules in `grammars/regex.ebnf`:

| Rule | Annotation | Json shape produced |
|---|---|---|
| `regex` | `-> {type: "regex", pattern: $1}` | Object `{type, pattern}` |
| `pattern` | `-> $1` | Whatever `alternation` produced (transparent passthrough) |
| `concatenation` | `-> [$1**]` | Array (flat, via `**` flatten-spread) |
| `piece` (branch 0) | `-> $1` | Whatever `piece_quoted_run_quantified` produced |
| `piece` (branch 1) | `-> {type: "piece", atom: $1, quantifier: $2}` | Object `{type, atom, quantifier}` |
| `piece_quoted_run_quantified` | `-> [$2**, {type: "piece", atom: $3, quantifier: $6}]` | Array of piece-objects |
| `quoted_run_full_stop` | `-> {type: "escape", kind: "shorthand", char: "."}` | The atom of a full stop in such a run, since release `1.1.121` |
| `quoted_run_inner_piece` | `-> {type: "piece", atom: $1, quantifier: []}` | Object `{type, atom, quantifier:[]}` |
| `counted_quantifier` | `-> $3` | Whatever `counted_quantifier_body` produced (transparent passthrough) |
| `counted_quantifier_body` (branch 0) | `-> {min: $1, max: $5}` | Object `{min, max}` (`{n,m}` form). Index `$5` (not `$3`) since PGEN-RGX-0080 fix added `ws?` slots before/after the comma to accept PCRE2 default-mode whitespace inside `{...}`. |
| `counted_quantifier_body` (branch 1) | `-> {min: $1, max: null}` | Object `{min, max:null}` (`{n,}` unbounded form) |
| `counted_quantifier_body` (branch 2) | `-> {min: $1, max: $1}` | Object `{min, max}` (`{n}` form, max == min) |
| `counted_quantifier_body` (branch 3) | `-> {min: 0, max: $3}` | Object `{min:0, max}` (`{,m}` form) |
| `anchor` (branch 0..8) | `-> {type: "anchor", kind: "<name>"}` per branch | Object `{type:"anchor", kind:<name>}` — `kind` ∈ `start_of_line` / `end_of_line` / `start_of_input` / `end_of_input_or_before_last_newline` / `end_of_input` / `word_boundary` / `non_word_boundary` / `match_start` / `keep_out` |
| `posix_word_boundary_alias` (branch 0) | `-> {type: "anchor", kind: "posix_word_start"}` | Same anchor family as the `anchor` rule (kind = `posix_word_start`) |
| `posix_word_boundary_alias` (branch 1) | `-> {type: "anchor", kind: "posix_word_end"}` | Same anchor family as the `anchor` rule (kind = `posix_word_end`) |
| `backreference` (branch 0) | `-> {type: "backreference", kind: "numeric", index: $2}` | Object `{type, kind:"numeric", index:<int>}` — `\1`, `\2`, etc. |
| `backreference` (branch 1) | `-> {type: "backreference", kind: "named", ref: $2}` | Object `{type, kind:"named", ref:<name_string>}` — `\k<NAME>` / `\k'NAME'`. |
| `backreference` (branch 2) | `-> {type: "backreference", kind: "named_braced", ref: $2}` | Object `{type, kind:"named_braced", ref:<name_string>}` — `\k{NAME}` and (per PGEN-RGX-0081 fix) `\g{NAME}` route here uniformly. |
| `backreference` (branch 3) | `-> {type: "backreference", kind: "subroutine_named", ref: $3}` | Object — `\g<NAME>` (subroutine call, named). |
| `backreference` (branch 4) | `-> {type: "backreference", kind: "subroutine_numeric", ref: $3}` | Object — `\g<N>` (subroutine call, numeric — `ref` is `{sign,value}`). |
| `backreference` (branch 5) | `-> {type: "backreference", kind: "subroutine_named", ref: $3}` | Object — `\g'NAME'` (apostrophe variant of branch 3). |
| `backreference` (branch 6) | `-> {type: "backreference", kind: "subroutine_numeric", ref: $3}` | Object — `\g'N'` (apostrophe variant of branch 4). |
| `backreference` (branch 7) | `-> {type: "backreference", kind: "named_braced", ref: $4}` | Object — `\g{NAME}` (back-reference per PCRE2; same kind as branch 2 for `\k{NAME}`). |
| `backreference` (branch 8) | `-> {type: "backreference", kind: "numeric_backreference", ref: $4}` | Object — `\g{N}` (back-reference, numeric — `ref` is `{sign,value}`). |
| `backreference` (branch 9) | `-> {type: "backreference", kind: "numeric_backreference", ref: $2}` | Object — `\gN`, `\g+1`, `\g-2` (bare back-reference, numeric — `ref` is `{sign,value}`). |
| `backreference_digits` | `@transform: str::parse::<usize>().unwrap_or(0)` | Number (integer) |
| `name_ref` (branch 0, angle) | `-> $2` | Whatever `name` produced (typed name string) |
| `name_ref` (branch 1, quote) | `-> $2` | Whatever `name` produced (typed name string) |
| `braced_name_ref` | `-> $3` | Whatever `name` produced (typed name string) |
| `name` | regex literal `/(...)/` | Terminal of the matched name string (clean, no chain) |
| `capture_name` | `-> $1` | Whatever `name` produced, read through `group_name_text` (`-> $2`), which since release `1.1.121` notes that a name past ASCII needs UTF mode (typed name string) — the shared capture-NAME carrier of the three named-open markers (generation-side `@gen_emit_fact`; STIMULI-SIGNOFF.13.4). Since release `1.1.114` the three markers return `{name: <capture_name>}` and the group reads `$1.name`; the group's object is unchanged. |
| `scs_capture_number` | `-> $1` | Whatever `group_ref` produced (the typed `{sign, value}` object `signed_digits` produces; since `1.1.111` the default profile's syntax of a group number) — the scs list's numeric item (generation-side `@gen_predicate`; parse language identical to bare `signed_digits`). |
| `scs_capture_name_ref` (branch 0, angle) | `-> $2` | Whatever `scs_capture_name` produced (typed name string) — mirrors `name_ref` branch 0 exactly. |
| `scs_capture_name_ref` (branch 1, quote) | `-> $2` | Whatever `scs_capture_name` produced (typed name string) — mirrors `name_ref` branch 1 exactly. |
| `scs_capture_name` | `-> $1` | Whatever `name` produced (typed name string) — the scs list's name item (generation-side `@gen_predicate` name draw). |
| `subroutine_ref` (branch 0, braced) | `-> $1` | Whatever `braced_subroutine_ref` produced |
| `subroutine_ref` (branch 1, angle) | `-> $2` | Whatever `signed_digits_or_name` produced (string for name, or `[<sign?>, <int>]` for digits) |
| `subroutine_ref` (branch 2, quote) | `-> $2` | Same as branch 1 |
| `subroutine_ref` (branch 3, signed_digits) | `-> $1` | Whatever `signed_digits` produced (typed `{sign, value}` object) |
| `braced_subroutine_ref` | `-> $3` | Whatever `signed_digits_or_name` produced |
| `signed_digits` | `-> {sign: $1, value: $2}` | Object `{sign:<"+"\|"-"\|[]>, value:<int>}` |
| `escape` | `-> $2` | Whatever `escape_unit` produced — always a typed `{type:"escape", kind, ...}` object (every branch is annotated; the per-branch rows follow) |
| `simple_escape` | `-> {type:"escape", kind:"shorthand", char:$5}` | Object `{type:"escape", kind:"shorthand", char:<char>}`. Rule has negative-lookahead prefix `!"o{" !"x{" !"p{" !"P{"` (PGEN-RGX-0079 fix) blocking the brace-form fallback; `char:$5` because `any_char` is at position 5 after the 4 lookahead slots. |
| `single_byte_escape` | `-> {type:"escape", kind:"single_byte"}` | Object `{type:"escape", kind:"single_byte"}` |
| `control_escape` | `-> {type:"escape", kind:"control", char:$2}` | Object `{type:"escape", kind:"control", char:<char>}` |
| `hex_escape` (branch 0, short `\xNN`) | `-> {type:"escape", kind:"hex", digits:$2}` | Object `{type:"escape", kind:"hex", digits:<hex-string>}` |
| `hex_escape` (branch 1, braced `\x{...}`) | `-> {type:"escape", kind:"hex", digits:$3}` | Object `{type:"escape", kind:"hex", digits:<hex-string>}` |
| `unicode_escape` | `-> {type:"escape", kind:"unicode", digits:$2}` | Object `{type:"escape", kind:"unicode", digits:<hex-string>}` |
| `hex_digits` | regex literal `/([0-9A-Fa-f]+)/` | Terminal of the matched hex string (was `hex_digit+` chain) |
| `codepoint_escape_form` (read through `codepoint_escape`, default profile, since `1.1.113`) | `-> {type:"escape", kind:"codepoint", digits:$4}` | Object `{type:"escape", kind:"codepoint", digits:<hex-string>}`: `\N{U+hex}`. `digits` is at most `10FFFF` and no surrogate |
| `codepoint_scalar` | `-> $text` | Terminal of the matched hex string, leading zeros kept |
| `hex_escape_short_payload` | regex literal `/([0-9A-Fa-f]{1,2})/` | Terminal of the matched 1-2 hex digits |
| `octal_escape` (branch 0, braced `\o{...}`) | `-> {type:"escape", kind:"octal", digits:$3}` | Object `{type:"escape", kind:"octal", digits:<octal-string>}` |
| `octal_escape` (branch 1, bare `\NNN` in classes) | `-> {type:"escape", kind:"octal", digits:$1}` | Object `{type:"escape", kind:"octal", digits:<octal-string>}`. Note: at atom-level, bare `\NNN` is shadowed by the `backreference` numeric branch under PEG ordering — pre-existing. |
| `octal_digits` | regex literal `/([0-7]+)/` | Terminal of the matched octal string (was `octal_digit+` chain) |
| `octal_escape_short_payload` | regex literal `/([0-7]{1,3})/` | Terminal of the matched 1-3 octal digits |
| `property_escape` (branch 0, `\p{...}`) | `-> {type:"escape", kind:"property", name:$2, negated:false}` | Object `{type:"escape", kind:"property", name:<str>, negated:false}` |
| `property_escape` (branch 1, `\P{...}`) | `-> {type:"escape", kind:"property", name:$2, negated:true}` | Object `{type:"escape", kind:"property", name:<str>, negated:true}` |
| `property_escape` (branch 2, `\pX`) | `-> {type:"escape", kind:"property", name:$2, negated:false}` | Object `{type:"escape", kind:"property", name:<single-letter>, negated:false}` |
| `property_escape` (branch 3, `\PX`) | `-> {type:"escape", kind:"property", name:$2, negated:true}` | Object `{type:"escape", kind:"property", name:<single-letter>, negated:true}` |
| `prop_name` | regex literal `/([A-Za-z0-9 \t\n\r\f\v_:\-=&^]+)/` | Terminal of the matched property identifier (was `prop_name_chars+` chain) |
| `short_prop_letter` | regex literal `/([CLMNPSZclmnpsz])/` | Terminal of the matched single-letter shorthand (was Or-of-single-chars) |
| `posix_class` | `-> {type: "posix_class", name: $3, negated: $2}` | Object `{type:"posix_class", name:<str>, negated:<true \| []>}` |
| `posix_negation` | `-> true` | Boolean `true` (matched), or `[]` from the un-matched `posix_negation?` slot |
| `quant_base` (branch 0 `*`) | `-> {min: 0, max: null}` | Object `{min:0, max:null}` (unbounded zero-or-more) |
| `quant_base` (branch 1 `+`) | `-> {min: 1, max: null}` | Object `{min:1, max:null}` (unbounded one-or-more) |
| `quant_base` (branch 2 `?`) | `-> {min: 0, max: 1}` | Object `{min:0, max:1}` (zero-or-one) |
| `quant_base` (branch 3 `counted_quantifier`) | `-> $1` | Whatever `counted_quantifier` produced (typed `{min, max}`) |
| `quantifier` | `-> {type: "quantifier", min: $1.min, max: $1.max, greediness: $2}` | Object `{type, min, max, greediness}` |
| `quant_suffix` (branch 0) | `-> "lazy"` | String `"lazy"` |
| `quant_suffix` (branch 1) | `-> "possessive"` | String `"possessive"` |
| `quoted_literal` | `-> {type:"atom", kind:"quoted_literal", body:$2}` | Object `{type:"atom", kind:"quoted_literal", body:<array-of-chars>}`. Array elements are single-char strings; `quoted_literal_escaped_char` produces 2-char strings preserving the `\` and the escaped char. |
| `python_named_backreference` | `-> {type:"backreference", kind:"python_named", ref:$2}` | Object `{type:"backreference", kind:"python_named", ref:<name>}`. PCRE2-equivalent to `\k<name>` for matching; `kind` preserves syntax origin. |
| `comment_group` | `-> {type:"atom", kind:"comment", text:$2}` | Object `{type:"atom", kind:"comment", text:<string>}`. `text` is always a string (empty for `(?#)`). |
| `comment_text` | regex literal `/([^)]*)/` | Terminal of the comment body — any chars except `)` (was `comment_char*` chain). |
| `capturing_group` | `-> {type:"atom", kind:"capturing_group", body:$2}` | Object `{type:"atom", kind:"capturing_group", body:<pattern>}`. `body` is `[[], []]` for `()`. |
| `noncapturing_group` | `-> {type:"atom", kind:"noncapturing_group", body:$2}` | Object `{type:"atom", kind:"noncapturing_group", body:<pattern>}`. |
| `branch_reset_group` (after `branch_reset_open`, since `1.1.114`) | `-> {type:"atom", kind:"branch_reset_group", body:$2}` | Object `{type:"atom", kind:"branch_reset_group", body:<pattern>}`. |
| `atomic_group` (branch 0, `(?>...)`) | `-> {type:"atom", kind:"atomic_group", body:$2}` | Object `{type:"atom", kind:"atomic_group", body:<pattern>}`. |
| `atomic_group` (branch 1, `(*atomic:...)`) | `-> {type:"atom", kind:"atomic_group", body:$2}` | Same kind as branch 0 — PCRE2-equivalent semantics. |
| `named_group` (branch 0, `(?<n>...)`) | `-> {type:"atom", kind:"named_group", name:$1.name, body:$2}` | Object `{type:"atom", kind:"named_group", name:<str>, body:<pattern>}`. |
| `named_group` (branch 1, `(?'n'...)`) | `-> {type:"atom", kind:"named_group", name:$1.name, body:$2}` | Same kind as branch 0 — PCRE2-equivalent. |
| `python_named_group` | `-> {type:"atom", kind:"python_named_group", name:$1.name, body:$2}` | Distinct kind preserves Python-style syntax origin. PCRE2-equivalent to `named_group`. |
| `lookahead_pos` | `-> {type:"atom", kind:"lookahead", positive:true, body:$2}` | Object `{type:"atom", kind:"lookahead", positive:true, body:<pattern>}`. |
| `lookahead_neg` | `-> {type:"atom", kind:"lookahead", positive:false, body:$2}` | Same kind as `_pos`; `positive:false` for negation. |
| `lookbehind_pos` | `-> {type:"atom", kind:"lookbehind", positive:true, body:$2}` | Object `{type:"atom", kind:"lookbehind", positive:true, body:<pattern>}`. |
| `lookbehind_neg` | `-> {type:"atom", kind:"lookbehind", positive:false, body:$2}` | Same kind as `_pos`; `positive:false` for negation. |
| `non_atomic_lookahead_pos` | `-> {type:"atom", kind:"non_atomic_lookahead", positive:true, body:$2}` | Distinct kind; PCRE2 has no negative non-atomic variant. |
| `non_atomic_lookbehind_pos` | `-> {type:"atom", kind:"non_atomic_lookbehind", positive:true, body:$2}` | Distinct kind; PCRE2 has no negative non-atomic variant. |
| `alpha_lookaround` | `-> {type:"atom", kind:"alpha_lookaround", name:$2, body:$4}` | Object `{type:"atom", kind:"alpha_lookaround", name:<alpha_lookaround_name>, body:<pattern>}`. Consumers map `name` to dispatch on semantic equivalent. |
| `inline_modifiers` | `-> {type:"atom", kind:"inline_modifiers", spec:$2}` | Object. `spec` is the raw `modifier_spec` shape (sub-rule typing is a separate slice). `[]` when `modifier_spec?` is un-matched (e.g. `(?)`). |
| `scoped_inline_modifiers` | `-> {type:"atom", kind:"scoped_inline_modifiers", spec:$2, body:$4}` | Object. `body` is the inner pattern (raw). |
| `callout` | `-> {type:"atom", kind:"callout", arg:$2}` | Object. `arg` is `callout_arg`'s typed-int (`callout_number`, value-bounded to [0, 255] — REGEX-PCRE2-FIDELITY.3.16) or string (callout_string) shape. `[]` when un-matched. |
| `directive_verb` | `-> {type:"atom", kind:"directive_verb", body:$2}` | Object. `body` is the raw `directive_body` shape (sub-rule typing is a separate slice). |
| `code_block_plain` | `-> {type:"atom", kind:"code_block", lang:null, content:$2}` | Object. `lang:null` distinguishes plain form. `content` is `code_content` (raw). |
| `code_block_lang` | `-> {type:"atom", kind:"code_block", lang:$2, content:$5}` | Same kind as plain; `lang` is the matched language ident; `content` is the actual `code_content` body (per PGEN-RGX-0082 fix; was `$4` = `ws?` slot). |
| `scan_substring_group` | `-> {type:"atom", kind:"scan_substring_group", name:$2, captures:$4, body:$5}` | Object. `name` is `"scs"` or `"scan_substring"` (PCRE2-equivalent). `captures` is the raw `returned_capture_group_list` shape. |
| `script_run_group` | `-> {type:"atom", kind:"script_run_group", name:$2, body:$4}` | Object. `name` is `"sr"`/`"script_run"`/`"asr"`/`"atomic_script_run"` (atomic vs non-atomic encoded in name). |
| `subroutine_call` (branch 0, with captures) | `-> {type:"atom", kind:"subroutine_call", target:$2}` | Object. `target` is `returned_capture_subroutine` (target + capture-list). |
| `subroutine_call` (branch 1, plain) | `-> {type:"atom", kind:"subroutine_call", target:$2}` | Same kind; `target` is just `subroutine_target`. Inspect `target` shape to determine syntactic form. |
| `char_class` | 3 alts (rel `1.1.84`): `-> {type:"atom", kind:"char_class", negated:$2, initial_close:$4, body:$5}` / `{…, negated:$2, initial_close:[], body:$3}` / `{…, negated:[], initial_close:[], body:$2}` | Object (one shape from all 3 alts). `negated`/`initial_close` are `true` matched, `[]` un-matched. `body` is the flat class-item list; opening-slot invisibles (`\E`, `\Q\E`) are dropped. |
| `class_negated_open` | `-> $2` | Passthrough of `negation`'s `true` — the PCRE2 negation opening (caret with surrounding invisibles), rel `1.1.84`. |
| `class_body_nonempty` | `-> [$1*, $2, $3*]` | Array — the flat class-item list (invisible prefix ++ first VISIBLE member ++ rest), rel `1.1.84`. |
| `class_body_nonempty_nocaret` | `-> [$1*, $2, $3*]` | Array — same flatten; the no-negation body whose first visible member is structurally caret-free, rel `1.1.84`. |
| `empty_quoted_class_literal` | `-> {type:"class_quoted_literal", body:[]}` | Object — the invisible empty `\Q\E`, typed identically to an empty `quoted_class_literal` (byte-parity across routes), rel `1.1.84`. |
| `negation` | `-> true` | Boolean `true` (matched), `[]` from un-matched `negation?` slot. |
| `class_initial_close` | `-> true` | Boolean `true` (matched), `[]` from un-matched `class_initial_close?` slot. |
| `conditional` | `-> {type:"atom", kind:"conditional", condition:$2, yes_branch:$4, no_branch:$5}` | Object. `condition` is heterogeneous (typed signed_digits / "DEFINE" / `["R", ...]` / name string). `no_branch` is `[]` (no else) or `["\|", <pieces>]` (else present). |
| `conditional_branch` | `-> [$1**]` | Flat array of pieces (parallels `concatenation`). |
| `extended_class` | `-> {type:"atom", kind:"extended_class", body:$2}` | Object. `body` is a flat array of the class's items in source order (strings, escape objects, one `["[", […], "]"]` per nested class). Since release `1.1.109` the items are read by PCRE2's expression grammar (`ecx_body`); the shape is the one of `1.1.108`. The `relaxed` alternative reads the free run of `1.1.108` (`body:$3`). |
| `class_range` | `-> {type:"class_range", start:$1, end:$5}` | Object. `start`/`end` are typed class_atoms (escape / clean string / quoted_class_range_atom). `class_zero_width*` slots (rare PCRE2 `\E`/`\Q\E` markers around the dash) dropped from typed shape; consumers needing them fall back to raw. |
| `quoted_class_literal` | `-> {type:"class_quoted_literal", body:$2}` | Object. `body` is array of `quoted_class_literal_char*` matched chars (parallels `quoted_literal` slice 18). |
| `quoted_class_literal_nonempty` | `-> {type:"class_quoted_literal", body:$2}` | Object — the ≥1-char form filling the visible-member slot; same shape as `quoted_class_literal`, rel `1.1.84`. |
| `class_range_escape` | `-> $2` | Transparent passthrough — drops the leading `\` so the typed escape_unit shape (slices 14-17) surfaces directly. Mirrors outer `escape -> $2` (slice 14). |
| `subroutine_target` (branch 0, `&name`) | `-> {kind:"named", name:$2}` | Object. Surfaces inside `subroutine_call.target`. |
| `subroutine_target` (branch 1, `P>name`) | `-> {kind:"python_named", name:$2}` | Distinct kind preserves Python syntax origin (paralleling `python_named_backreference` slice 19). |
| `subroutine_target` (branch 2, `R`) | `-> {kind:"recursion"}` | Bare object; no fields. |
| `subroutine_target` (branch 3, signed_digits) | `-> {kind:"numeric", value:$1.value, sign:$1.sign}` | Inlines signed_digits' typed `{sign, value}` shape via field-access (slice 13). |
| `modifier_spec` (branch 0, `(?^...)`) | `-> {reset:true, seq:$3}` (`$2` is the optional mark of `J`, since `1.1.114`) | Object. `reset:true` distinguishes the reset-all-flags form. `seq` is raw modifier_seq shape; since release `1.1.112` it is read by `modifier_reset_seq`. |
| `modifier_reset_set_only` (the default profile's form after `(?^`) | `-> {set:$1, unset:[]}` | Object, the shape of `modifier_seq`'s set-only branch: a reset is followed by options to set and by no `-` (PCRE2's error 194). Under `relaxed`, `modifier_reset_any` passes `modifier_seq` on. |
| `modifier_spec` (branch 1, plain) | `-> {reset:false, seq:$2}` (`$1` is the optional mark of `J`, since `1.1.114`) | Object. `reset:false` for the plain form. |
| `define_condition` | `-> {kind:"define"}` | Object. Disambiguates `(?(DEFINE)...)` from a name-condition string `"DEFINE"`. |
| `version_condition` | `-> {kind:"version", operator:$2, number:$3}` | Object. `operator` is `">="`/`"="` literal; `number` is raw `version_number` shape (`digits ("." digits)?`). |
| `recursion_condition` (branch 0, `R`) | `-> {kind:"recursion", group:[]}` | Object. `group` is `[]` (no number). |
| `recursion_condition` (branch 1, `R<digits>`) | `-> {kind:"recursion", group:$2.value}` | Object. `group` is a typed int (numbered ref). |
| `recursion_condition` (branches 2 and 3, `R&name`; one per profile since `1.1.115`) | `-> {kind:"recursion_named", name:$2}` | Object. `name` is the named-recursion reference, a string. Branch 2 reads a name a group has (the default profile), branch 3 any name (`relaxed`). |
| `callout_backtick_string` | `-> {quote:"backtick", payload:$2}` | Object. `quote` is text-label discriminator; `payload` is inner string. |
| `callout_single_string` | `-> {quote:"single", payload:$2}` | Same shape; `quote:"single"`. |
| `callout_double_string` | `-> {quote:"double", payload:$2}` | Same shape; `quote:"double"`. Text-label used because bootstrap annotation parser rejects `"\""` escape. |
| `callout_caret_string` | `-> {quote:"caret", payload:$2}` | Same shape; `quote:"caret"`. |
| `callout_percent_string` | `-> {quote:"percent", payload:$2}` | Same shape; `quote:"percent"`. |
| `callout_hash_string` | `-> {quote:"hash", payload:$2}` | Same shape; `quote:"hash"`. |
| `callout_dollar_string` | `-> {quote:"dollar", payload:$2}` | Same shape; `quote:"dollar"`. |
| `callout_brace_string` | `-> {quote:"brace", payload:$2}` | Same shape; `quote:"brace"`. Asymmetric delimiters (`{` opening, `}` closing) — the `"brace"` label captures both. |
| `directive_mark_named` | `-> {kind:"named", name:$1, payload:$2}` | Object (release 1.1.83, `.3.14`: `directive_named` split into per-name-class branches; the `{kind:"named", name, payload}` carrier is unchanged). `name` = `"MARK"`; `payload` = required `{separator:":", value}`. |
| `directive_verb_named` | `-> {kind:"named", name:$1, payload:$2}` | Same carrier. `name` ∈ the 7 verbs; `payload` = optional `directive_payload_colon` (`[]` when absent). |
| `directive_limit_named` | `-> {kind:"named", name:$1, payload:$2}` | Same carrier. `name` ∈ the 4 `LIMIT_*` options; `payload` = required `{separator:"=", value:<digits string>}`. |
| `directive_option_named` | `-> {kind:"named", name:$1, payload:[]}` | Same carrier. Bare-only start options; the literal `[]` payload matches the unmatched-optional byte-shape. |
| `directive_relaxed_named` (`relaxed` profile) | `-> {kind:"named", name:$2, payload:$3}` | Same carrier ($1 is the recognized-name exclusion guard, a negative lookahead). `name` from `directive_name_relaxed`; `payload` = raw `directive_payload_suffix?` shape. |
| `directive_mark_shorthand` | `-> {kind:"mark_shorthand", payload:$2}` | Object. `payload` is a required non-empty clean string since `.3.14` (`(*:)` now rejects). |
| `directive_name_relaxed` (`relaxed` profile) | `-> $text` | Terminal of the matched name (`[A-Za-z][A-Za-z0-9_-]*`). The former `directive_name` dispatch / `directive_name_strict` enumeration were superseded by the per-class name rules (`directive_verb_name` / `directive_limit_name` / `directive_option_name`, all passthrough). |
| `directive_payload_colon_required` | `-> {separator:":", value:$2}` | Object; `value` is the required non-empty payload string (MARK forms). |
| `directive_payload_colon` | `-> {separator:":", value:$2}` | Object; `value` a possibly-empty payload string (`(*PRUNE:)` gives `""`). |
| `directive_payload_equals` | `-> {separator:"=", value:$2}` | Object; `value` the digits string (`(*LIMIT_HEAP=500)` gives `"500"`). |
| `directive_payload_digits` | `-> $text` | Terminal of the digit run. |
| `directive_payload_required` | branch 2 `-> $text` (branch 1 passes `directive_payload_core` through) | Clean payload string either way; the generatable-core/superset split is generation-only (see the rules chapter). |
| `directive_payload_core` | `-> $text` | Terminal of the `letter/digit/_` run. |
| `directive_payload_suffix` (branch 0, `:`) (`relaxed` profile) | `-> {separator:":", value:$2}` | Object. Relaxed-only since `.3.14` (reachable solely through `directive_relaxed_named`); `value` is `directive_payload_simple` (clean string); `[]` when un-matched. |
| `directive_payload_suffix` (branch 1, `=`) (`relaxed` profile) | `-> {separator:"=", value:$2}` | Same shape, `separator:"="`. |
| `directive_payload_simple` | `-> $text` | Terminal of the payload body (any char except the verb-closing `)`). |
| `condition_assertion` (branch 0, `?=`) | `-> {kind:"lookahead", positive:true, body:$4}` | Object. Surfaces inside `conditional.condition`. |
| `condition_assertion` (branch 1, `?!`) | `-> {kind:"lookahead", positive:false, body:$4}` | Same kind, `positive:false`. |
| `condition_assertion` (branch 2, `?<=`) | `-> {kind:"lookbehind", positive:true, body:$4}` | Object. |
| `condition_assertion` (branch 3, `?<!`) | `-> {kind:"lookbehind", positive:false, body:$4}` | Object. |
| `alpha_condition_assertion` (a lookahead's name; a lookbehind's has `body:$3`) | `-> {kind:"alpha_lookaround", name:$2, body:$6}` | Object. Parallels slice 23's atom-level `alpha_lookaround`. |
| `condition_callout` | `-> {kind:"callout", arg:$2}` | Object. Inside-condition variant of atom-level callout (without `(?` prefix); same `{kind, arg}` shape. |
| `condition_callout_assertion` | `-> {kind:"callout_assertion", callout:$1, assertion:$4}` | Object. Wraps the typed callout + assertion sub-shapes. Since release `1.1.108` an empty quote `\Q\E` or a stray `\E` may stand between the callout and the assertion, as in PCRE2 (`(?(?C1)\Q\E(?=a)b)`), and since release `1.1.121` a comment, and white space under the option `x`; it is read and not kept in the tree. |
| `condition_behind_comment` | `-> $6` | The condition behind a comment, `(?(?#c)(?=a)b)`, since release `1.1.121`; the comment leaves no node. |
| `version_number` (branch 0, `digits "." digits`) | `-> {major:$1, minor:$3}` | Object. Both fields are typed ints (digits @transform). |
| `version_number` (branch 1, `digits`) | `-> {major:$1, minor:null}` | Object. `minor:null` for absent-minor case. |
| `returned_capture_subroutine` | `-> {subroutine:$1, captures:$2}` | Object. `subroutine` is the typed `subroutine_target` (slice 30); `captures` is the raw `returned_capture_group_list` shape pending follow-up flattening. Inner field named `subroutine` (not `target`) to avoid `target.target.kind` collision with the outer `subroutine_call.target`. |
| `modifier_group` | `-> [$1**]` | Flat array of `modifier_item+` matches. |
| `modifier_seq` (branch 0, set+`-`+unset) | `-> {set:$1, unset:$3}` | Object. Set/unset are typed modifier_group arrays; `unset` is `[]` where nothing follows the hyphen, `(?i-)`. |
| `modifier_seq` (branch 1, set-only) | `-> {set:$1, unset:[]}` | Object. `unset:[]` for no `-group` clause. |
| `modifier_seq` (branch 2, unset-only) | `-> {set:[], unset:$2}` | Object. `set:[]` for leading-`-` form. |
| `modifier_item` (branch 0, `a` + restrict) | `-> {char:"a", restrict:$2}` | Object for ASCII-restricted `a` form (e.g. `aD`/`aS`/etc.). |
| `modifier_item` (branch 1, bare `a`) | `-> "a"` | Bare string. |
| `modifier_item` (branch 2, `xx`) | `-> "xx"` | Bare string for doubled-x form. |
| `modifier_item` (branch 3, bare `x`) | `-> "x"` | Bare string. |
| `modifier_item` (branch 4, modifier_char) | (implicit `$1`) | Whatever modifier_char matched (single char). |
| `quoted_class_range_atom` | `-> {type:"class_quoted_range_atom", char:$2}` | Object. Surfaces inside `class_range.start` / `class_range.end` for the PCRE2 `\Q...\E` quoted-class-range form. |
| `digits` | `@transform: str::parse::<usize>().unwrap_or(0)` | Number (integer) |
| `quant_bound_number` | `@transform: str::parse::<usize>().unwrap_or(0)` | Number (integer in `0..=65535`) — the counted-quantifier bound carrier, value-bounded structurally (REGEX-PCRE2-FIDELITY.3.18, rel `1.1.85`; same typed-int surface the former `digits` slot emitted). |
| `literal_open_brace` | `-> $2` | Terminal `"{"` — the guarded literal open-brace branch of `literal` (rel `1.1.85`); `$2` drops the zero-width quantifier-syntax guard so the shape is byte-identical to the former `literal_char` arm. |
| `posix_class` | `-> $1` | Whatever the matched element produced |

Rules NOT in this list produce non-`Json` content (`Sequence`, `Quantified`, `Terminal`, `Alternative`) — they inherit the legacy recursive-envelope shape pending future annotation slices.

## How a consumer should treat it

### Pattern matching

```rust
use serde_json::Value;

fn walk(node: &ParseNode) {
    match &node.content {
        // REPRESENTATION (2026-07-16): the typed shape arrives as the arena
        // carrier. Convert once at your boundary — `to_serde_value()` yields
        // the byte-identical owned `serde_json::Value` the parser used to
        // build eagerly — or walk `PgenValue` natively to skip the copy.
        ParseContent::Shaped(shaped) => {
            let value = shaped.to_serde_value();
            walk_json(&value)
        }
        ParseContent::Sequence(nodes) => nodes.iter().for_each(walk),
        ParseContent::Alternative(boxed) => walk(boxed),
        ParseContent::Quantified(nodes, _marker) => nodes.iter().for_each(walk),
        ParseContent::Terminal(s) => leaf_terminal(s),
        ParseContent::TransformedTerminal(s) => leaf_terminal(s),
    }
}

fn walk_json(value: &Value) {
    match value {
        Value::Object(map) => {
            // Most-common shape — inspect "type" discriminator.
            match map.get("type").and_then(|v| v.as_str()) {
                Some("regex") => /* {pattern: ...} */,
                Some("piece") => /* {atom, quantifier} */,
                Some(other) => /* unknown — log */,
                None => /* untagged object — see per-rule shapes */,
            }
        }
        Value::Array(items) => /* iterate */,
        Value::String(s) => /* leaf string, e.g. "lazy" */,
        Value::Number(n) => /* integer or float */,
        Value::Bool(b) => /* true/false */,
        Value::Null => /* explicit absence — e.g. unbounded max */,
    }
}
```

### Discriminator convention

Most object-shaped `Json` values carry a `"type"` field as their discriminator. The current discriminators in regex output:

- `"regex"` — emitted by the `regex` rule.
- `"piece"` — emitted by all piece-emitting rules.

Counted-quantifier bodies (the typed `{min, max}` shape) and quant_suffix outputs do NOT have `"type"` discriminators because their shape is unambiguous from context (they always appear inside a `quantifier` slot).

When walking, treat `"type"` as the canonical discriminator when present. Don't rely on field-presence as a proxy for type — that will silently break when a future shape adds optional fields.

### Mixed Json + Sequence in the same level

The `concatenation` rule's `[$1**]` flatten-spread produces a `Sequence` of `ParseNode`s, where each child node may have its own `Json(piece_obj)` content. So when walking pattern's contents, you'll see:

```text
ParseNode { rule_name: "concatenation", content: Sequence([
  ParseNode { rule_name: "...", content: Json({piece}) },
  ParseNode { rule_name: "...", content: Json({piece}) },
  ParseNode { rule_name: "...", content: Json({piece}) },
])}
```

(The synthetic rule_names of children aren't important — they're codegen artifacts.) When you `to_json_value()` this, you get a flat array of piece-objects, which is what the regex JSON dump shows.

For consumers walking the typed shape via `to_json_value()`, the Sequence wrapper is transparent — you just see the array. For consumers walking the ParseNode tree, you do have to descend through the Sequence to get to each piece's Json content.

## Why typed-Json was chosen over typed Rust enums

Two reasons:

1. **Annotation flexibility.** The annotation language can produce arbitrary JSON shapes. Typed Rust enums would have required generating one Rust type per shape, which is intractable for grammars with rich return annotations.
2. **Consumer ergonomics.** Most downstream consumers either serialize to JSON anyway or want to inspect by `as_str()` / `as_object()` etc. — `serde_json::Value` is the natural ergonomic choice.

The downside is that consumers don't get compile-time type checking on the shape — they have to validate at runtime. For the regex grammar, the per-rule shape reference chapters serve as the de-facto schema documentation.

## Why the Json variant exists at all (vs just emitting the inner Value)

The `ParseContent` enum has to carry several shapes (raw `Sequence`, recursive `Alternative`, etc.). `Json` is the variant that says "this content is a fully-typed value, not a recursive AST shape." Wrapping it in a `Json` variant lets the same `ParseContent` enum carry both shapes. Consumers that want to flatten everything to JSON call `to_json_value()`.

## Stability

The set of `serde_json::Value` shapes a given rule emits is documented per-rule and per-release. The `Json` variant itself is stable across PGEN 1.1.x — once a rule is annotated, that rule's annotation is part of the contract. Removing or substantially changing the shape requires a contract version bump.
