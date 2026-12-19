# docs/contracts/PGEN_REGEX_PARSER_INTEGRATION_CONTRACT.md

## Purpose
Define the downstream integration contract for PGEN's `regex` parser family.

This is the document downstream projects such as RGX should read first when deciding how to embed the PGEN regex parser.

## Contract Identity
- Contract version:
  - `1.1.125`
- Parser release version:
  - `1.1.122`
- Embedding API contract baseline:
  - `1.2.0`
- Regex AST-dump schema version:
  - `1`
- Current grammar family label:
  - `regex`
- Current stable host profile:
  - `regex_default`
- Current live status:
  - `In Progress` in the done-bar register since 2026-11-30: the released-parser bug ledger holds open entries of the family. After release `1.1.122` it is two: `REGEX-0160` (the speed of the releases since `1.1.117`; no verdict and no tree is wrong), whose way around the section *The current PCRE2-conformance snapshot* names, and `REGEX-0188` (a verb name of 65,536 characters or more is accepted; planned for `1.1.123`). Release `1.1.122` released `REGEX-0189`. `REGEX-0168` (this contract and the books named fields that embedding API `2.0.0` had moved) is closed since 2026-12-17: the Rust that the regex book shows is code that a test compiles and runs. Release `1.1.121` released `REGEX-0133`, `REGEX-0136`, `REGEX-0151`, `REGEX-0152`, `REGEX-0161`, `REGEX-0166`, `REGEX-0170`, `REGEX-0171`, `REGEX-0172` and the last form of `REGEX-0163` (its section below). Release `1.1.119` released `REGEX-0125`, `REGEX-0153`, `REGEX-0164`, `REGEX-0165` and three of the four open forms of `REGEX-0163`. Release `1.1.118` released `REGEX-0129`, `REGEX-0143`, `REGEX-0157`, `REGEX-0158`, `REGEX-0162` and most of `REGEX-0163`. Release `1.1.117` released `REGEX-0137`, `REGEX-0140`, `REGEX-0141`, `REGEX-0142`, `REGEX-0144`, `REGEX-0145`, `REGEX-0147`, `REGEX-0148`, `REGEX-0149`, `REGEX-0150`, `REGEX-0154`, `REGEX-0155`, `REGEX-0156` and the first part of `REGEX-0153` (its section below); `REGEX-0128` is released in `1.1.113`, `REGEX-0131`, `REGEX-0132`, `REGEX-0134` and `REGEX-0135` in `1.1.115`, `REGEX-0138` and `REGEX-0139` in `1.1.116`. The platform book's roadmap page publishes the status and how it is derived. (This line read `Done` until release `1.1.112`; the register had not said so since 2026-07-29.)

## Current Trust Statement
- PGEN currently treats the published regex flavor, when consumed through the stable `pgen::embedding_api` host surface, as closure-grade and fit for downstream parser consumption.
- That statement applies to the published regex parser contract documented here and in the regex-flavor section of `PGEN_USER_GUIDE.md`.
- It does not automatically cover every regex dialect or every future contract widening.

## Companion Documentation — Regex Parser Integration mdBook
- The regex-parser integration mdBook lives at `docs/regex_parser_book/` and is the **canonical AST reference** for downstream consumers (RGX in particular).
- The book documents: cold-clone build recipe, public API, the full AST envelope, every annotated/un-annotated rule shape, worked examples for every regex feature, migration from the pre-1.1.30 recursive envelope, schema versioning, glossary, and a release-by-release index.
- Build it with `make regex_parser_book_gate` (uses `mdbook build docs/regex_parser_book`).
- Where the book and this contract disagree, **the contract wins** for compliance — but please report the disagreement as a documentation bug.

## Maintenance Update 2026-12-18 — RGX verified the repairs of release `1.1.121` that it reported, and found `REGEX-0189` (DOCUMENTS ONLY; release/contract/schema versions UNCHANGED)

RGX's readings, on its pin of `1.1.121` (`30723736d`), against PCRE2 10.48, as RGX reported them:

| Ledger | RGX's reference | What RGX read |
| --- | --- | --- |
| `REGEX-0136` (a letter escape at an end of a class range) | `PGEN-RGX-0098` | 84 generated rows agree on every engine; RGX's own converter had read the new `\b` node at a range end as a word boundary, repaired on RGX's side |
| `REGEX-0174` (verbs in lookbehinds) | `PGEN-RGX-0099` | 892 generated rows agree in verdict and match |
| `REGEX-0183`, with `REGEX-0176`, `REGEX-0181`, `REGEX-0184` (a repeat behind `\Q…\E`) | — | 13,214 rows agree |
| `REGEX-0170` (the exact count of open groups) | — | 62 generated rows agree in verdict and match: 25 kinds of opening at 250 and 251 levels; nine lookalikes of 2,000 brackets each in a comment, a class, a quote, `\c(`, a verb name, a callout string, a POSIX class or a `(?x)` comment; siblings past the limit; a chain of conditions. RGX dropped its own scan of the text |

RGX closed its reports. Beside `REGEX-0170` it found that the AST-dump entries say less in a refusal than the verdict entries:
`parse_regex_default_ast_dump` gives "generated regex parse failed: Parser did not consume full input at position 0" and location byte 0 for
251 nested groups, where `parse_regex_default` names the limit and byte 251. That is ledger `REGEX-0189`, measured here on the release
probe and repaired for `1.1.122` (`ENGINE-UNIVERSAL-SERVICES.179`); RGX tracks it as `PGEN-RGX-0100`.

## Maintenance Update 2026-12-16 — no pattern ends the host process any more, and the stack a call may use is stated (`PGEN-ENGINE-UNIVERSAL-SERVICES-0222`; embedding API `2.4.1`; ledger `REGEX-0169`; release/contract/schema versions UNCHANGED)

- **What changed.** The AST dump is written on the stack the parse ran on. The parse stays on the calling thread only when that thread has the stack the pattern may need, and the choice no longer rests on a scan that loses count. The recursion guard knows the caller's stack. No verdict, tree or dump byte changes.
- **The bound, release build:** 64 KiB, and 16 KiB more for each `(` in the pattern (and for each `[`, when it holds `(?[`), and never more than 64 MiB. With less than that left, the parse takes a thread of its own with 64 MiB for that call. A pattern without a group therefore stays on any thread with 64 KiB left. Debug build: 256 KiB and 128 KiB. `rust/docs/EMBEDDING_API_CONTRACT.md`, *Stack-Robustness Contract*, has the measurement; the constants are public in `pgen::families::regex`.
- **For a consumer:** a stack mapped for PGEN's sake is no longer needed. A tree that the consumer builds from the dump, and its own recursion over it, still need the consumer's own care.
- **`REGEX-0170`, open here, is released in `1.1.121`:** the grammar counts the groups it has opened, so a parenthesis in a quote or a comment no longer counts, and the parser refuses the 251st open group itself, as PCRE2 does.

## Maintenance Update 2026-12-16 — two reports of RGX on release `1.1.117`: `REGEX-0167`, a quantifier after an empty quote and a stray `\E` is accepted; `REGEX-0168`, this contract named fields that embedding API `2.0.0` had moved (`PGEN-REGEX-PCRE2-0099`; DOCUMENTS AND TESTS ONLY; release/contract/schema versions UNCHANGED)

- **`REGEX-0167` (`PGEN-RGX-0096`), open that day, released in `1.1.120`.** `\Q\E\E+` is accepted since release `1.1.117`, with a wrong tree: an atom `\` and an atom `E` that carries the quantifier. PCRE2 refuses it (error 109), and so did the releases to `1.1.116`. The same holds in a group, after a `|`, in a lookahead and with more stray ends. Releases `1.1.118` and `1.1.119` read it alike; the repair is planned for `1.1.120` and narrows both profiles on these forms. Way around: an empty quote `\Q\E` means nothing and can be left out.
- **`REGEX-0168` (`PGEN-RGX-0097`), corrected here.** Embedding API `2.0.0` (2026-09-28) was a breaking change of the Rust surface that no update of this contract named. The regex convenience calls stand in `pgen::families::regex::embed`; `parser_embedding_api_contract()` gives `generated_backends["regex"]` and `family_contracts["regex"]` where it gave a flag and three fields with the family's name in their own. The table from the old names to the new ones: `rust/docs/EMBEDDING_API_CONTRACT.md`. A consumer that builds against a commit after 2026-09-28 needs the new names; the JSON form of an outcome did not change.
- **`REGEX-0169`, open that hour, repaired the same day (the update above) and released with `1.1.120`: the nesting ceiling can be passed, and no bound on the caller's stack is stated.** Two scans of the pattern's text decide before a parse: one refuses more than 250 open groups, the other keeps a pattern of at most 4 levels on the calling thread and gives a deeper one a new thread of 64 MiB, made for that call. Both take some `)` that close nothing for the end of a group: the first those in `\Q…\E` and in a comment, the second those in a class too. So `(\Q)\E` repeated, with as many `)` after it, is read as one level at any depth and is parsed on the calling thread. RGX ran ten such patterns on `1.1.117`: six are accepted at 300 levels, three of them at 520 too, and all six are refused at 1500 by the engine's limit of 4,096 frames. It parsed them on a stack of 128 MB. On a small stack they end the process: run on `1.1.119`, debug, at 100 levels on a thread of 2 MiB and at 250 on one of 8 MiB. A plain `(` nested 250 times, which the ceiling allows, ends it on 2 MiB through `parse_regex_default_ast_dump`, because the dump is written on the calling thread. The other way, a comment that holds `\)` counts as a level: `((?#\)` 249 times is refused, and PCRE2 counts 249 groups. **For a consumer that takes untrusted patterns:** parse on a thread with a large stack and keep a nesting limit of your own; the guidance of release `1.1.77` to rely on PGEN's ceiling is withdrawn until the release that closes this entry. How much of the caller's stack a parse may use has not been measured; the bound will be stated with that release.
- **The text of a refusal is no interface.** A refusal of this grammar carries a stable `code` and, where the parser knows it, a `location`. Its `message` is written for a developer, in the engine's words (`whole-input predicate 'has_fact' not satisfied …` for a name that no group has), and will change. This grammar declares no refusal clause, so `read_grammar_refusal_named` returns `Ok(None)`; clauses and messages in the language's words are planned (`PARSE-DIAGNOSTICS.4` and `.6`).

## Maintenance Update 2026-12-15 — release `1.1.117` / contract `1.1.120` is PUBLISHED (commit `5b86e2934`); its speed entry `REGEX-0160` stays open, and speed is a later step (`PGEN-CI-PARITY-GATE-ROT-0141`, `PGEN-REGEX-PCRE2-0094`; DOCUMENTS ONLY; release/contract/schema versions UNCHANGED)

- **Published.** One push on 2026-12-15, 13:54 UTC: `f1da06079..5b86e2934`. Before it, the full CI mirror passed on the commit that holds the release's last parser byte, and the commits after it, documents alone, were checked on the pushed commit (the mirror's audits, its documentation jobs, the doctrines in a fresh clone). The six hosted workflows of the push are recorded in the task record `CI-PARITY-GATE-ROT`, leaf `.125`.
- **Speed.** The release's speed gate is refused and the release is published with that said (`REGEX-0160`): +16.2 % and +21.3 % instructions per parse against `1.1.116` on the oracle's two lists. The director's instruction of 2026-12-15: functionality first, speed second; keep speed reasonably fast; a speed repair is taken when it is quick and removes a slowdown, and is postponed otherwise, as long as the functionality is right; speed gets task-trees of its own later. So the entry stays open and stops no release, and each release's section states its measured speed beside the release before it.
- **For a consumer.** Re-pin to `1.1.117` / `1.1.120` as the release's own section says. RGX, told the same minute, answered that it has no parse-speed bound of its own (the raw parse was about 4 % of its compile time at its pin) and adopts the release. It was also told of the two narrowings planned for the next release (a value outside Unicode's scalar values under `(*UTF)`, and a value wider than 32 bits: `REGEX-0162`, `REGEX-0129`) and of the third condition of `REGEX-0161`; it answered that neither narrowing removes a text it reads and that the bounds serve a leaf of its own.
- **Standing instruction, the director, 2026-12-15, verbatim:** *"Just keep RGX aware of your choices and results that may affect it directly or indirectly, that's all."* So: a message before a build that the host will feel, each release's measured speed beside the release before it, each ledger entry, narrowing and push that touches the regex parser.

## Maintenance Update 2026-12-15 — the open entry `REGEX-0161` holds a third condition: a back reference in a lookbehind to a group without a length limit is accepted where PCRE2 refuses it (`PGEN-REGEX-PCRE2-0093`; DOCUMENTS ONLY; release/contract/schema versions UNCHANGED)

Read beside the full CI mirror that precedes the push of release `1.1.117`: 121 more forms, each in eight PCRE2 readings and on the five kept releases. No parser byte moves. 58 forms are accepted where no PCRE2 library compiles (error 125), 63 agree, and none is refused that a library compiles.

- **A third condition of the same paragraph of PCRE2's manual.** "Of course, the referenced group must itself match a limited length substring." The parser accepts `(a+)(?<=\1)z`, `(.*)(?<=\1)z`, `(?<=\1)(a+)z`, `(a+)(b)(?<=\1\2)z` and `(a\1)(?<=\1)z`; PCRE2 refuses each. With a group of bounded length, `(a{2,3})(?<=\1)z` or `(a|bc)(?<=\1)z`, PCRE2 compiles and the parser agrees.
- **Where a back reference counts.** Anywhere in the lookbehind's body, in a group of any kind, in a branch of a condition, in a nested lookbehind, and in a group the lookbehind calls: `(a)(b\1)(?|c)(?<=(?2))z` is refused by PCRE2 and accepted here. Not in a lookahead or a `DEFINE` group inside the lookbehind, where PCRE2 compiles and the parser agrees. A subroutine call and a condition's test are no back references.
- **For a consumer.** Nothing changes: these are false accepts, releases `1.1.113` to `1.1.117`, both profiles; a consumer that hands such a pattern to PCRE2 gets its compile error. Owner and schedule as announced for `REGEX-0161`.

## Maintenance Update 2026-12-15 — what the repair of `REGEX-0162` and of `REGEX-0129`'s open part will read: planned, read on a candidate, NOT released (`PGEN-REGEX-PCRE2-0092`; DOCUMENTS ONLY; release/contract/schema versions UNCHANGED)

Announced before it ships, as every narrowing is. No parser byte moves with this update, and a consumer that pins `1.1.117` or an earlier release sees nothing.

- **The default profile will refuse** a braced `\x{…}` or `\o{…}` whose value is wider than 32 bits, in any pattern (`\x{100000000}`, `\o{40000000000}`), and, in a pattern whose own text states UTF (`(*UTF)`, `(*UTF8)`, `(*UTF16)`, `(*UTF32)`), one whose value is above U+10FFFF or a surrogate (`(*UTF)\x{110000}`, `(*UTF)\x{d800}`, `(*UTF)\o{154000}`). No PCRE2 library compiles any of these: 116 forms were asked of eight PCRE2 readings, and the candidate agrees with them on each.
- **`relaxed` will read what it reads today**: any run of digits between the braces.
- **No tree changes** on a pattern that stays accepted: the node is `{type: "escape", kind: "hex" | "octal", digits}` with the digits as written, leading zeros included.
- **Without the option in the text**, a value up to 32 bits stays accepted under the default profile, since a 16-bit or 32-bit library compiles it. A consumer that sets UTF mode from outside the pattern still judges the value itself.
- **When.** With the next regex release. (A condition on the repair's cost, written here earlier on 2026-12-15, is withdrawn: functionality comes first and speed second, by the director's instruction of that day, `PGEN-REGEX-PCRE2-0094`.)

## Maintenance Update 2026-12-15 — two entries opened, `REGEX-0161` (a back reference in a lookbehind that PCRE2 refuses) and `REGEX-0162` (a code point outside Unicode's scalar values in a pattern that states `(*UTF)`); both accepted, in every release measured (`PGEN-REGEX-PCRE2-0091`; DOCUMENTS ONLY; release/contract/schema versions UNCHANGED)

Found beside the full CI mirror that precedes the push of release `1.1.117`, by asking each pattern of PCRE2's thirty test inputs with its test's modifiers written inline where PCRE2 has an inline form (4,686 patterns; the parser refuses none that PCRE2 compiles). No parser byte moves. Both entries are false accepts: a consumer that hands such a pattern to PCRE2 gets PCRE2's compile error, as before.

- **`REGEX-0161`, a back reference inside a lookbehind.** PCRE2 allows one only when the pattern uses no `(?|` anywhere and, for a reference by name, when one group alone carries the name (its manual, lookbehind assertions). The parser reads neither condition. Accepted, and refused by every PCRE2 library with error 125: `(?J)(?<A>a)(?<A>b)(?<=\k<A>)z`, `(?J)(?<A>a)(?<=\k<A>)(?<A>b)z`, `(a)(?<=\1)(?|b)z`, `(?|(a))(?<=\1)z`, in every spelling of the reference and of the lookbehind (23 forms measured, eight PCRE2 readings each; 12 controls agree). Releases `1.1.113` to `1.1.117`, both profiles.
- **`REGEX-0162`, `(*UTF)` and the value of `\x{…}` and `\o{…}`.** When the pattern's own text states UTF (`(*UTF)`, `(*UTF8)`, `(*UTF16)`, `(*UTF32)`), every PCRE2 library refuses a value above U+10FFFF (error 134) and a surrogate (error 173). The parser accepts them: `(*UTF)\x{110000}`, `(*UTF)\x{d800}`, `(*UTF)[\x{d800}]`, `(*UTF)\o{154000}` (29 forms measured; 17 controls agree; releases `1.1.113` to `1.1.117`, both profiles). Without the option in the text the parser keeps such a value, because a 16-bit or 32-bit library compiles it (`REGEX-0129`): that reading is unchanged, and a consumer that takes the mode from outside the pattern judges the value itself.
- **When.** Both are scheduled after the release that follows `1.1.117`, with the oracle's rows of the class `lookbehind_length` and with `REGEX-0129`'s open part. Each repair narrows the default profile to PCRE2's verdict; what `relaxed` reads is decided in that slice and announced here first.

## Maintenance Update 2026-12-15 — the open entry `REGEX-0158` gains two forms and the rule `relaxed` will follow; how the second reading of `REGEX-0157` reaches a consumer (`PGEN-REGEX-PCRE2-0089`; DOCUMENTS ONLY; release/contract/schema versions UNCHANGED)

Read beside the full CI mirror that precedes the push of release `1.1.117`. No parser byte moves and no verdict of the release changes; this update states what the release does and what the next one is designed to do.

- **`REGEX-0158`, the value of a control escape at the end of a class range.** Two more forms of the same cause, with the escape at both ends: `[\c0-\c{]` is accepted where PCRE2 refuses it (error 108), `[\c{-\c0]` is refused where PCRE2 compiles it. Way around, as before: write the end as a hex escape.
- **What `relaxed` will read after the repair.** The default profile will order every range by PCRE2's value. `relaxed` keeps every pattern it accepts today: a range that STARTS with `\c` and one of the 37 characters whose value moves (the space to `?`, the backtick, `{` to `~`) is not ordered there. A range that only ends with one is ordered by PCRE2's value under both profiles, which refuses nothing that is accepted today, since PCRE2's value is the higher one for each of the 37. Read on a candidate grammar with today's decoder: no verdict and no tree moves under the default profile. The exemption makes `relaxed` accept some ranges it refuses today and PCRE2 refuses (`[\c?-\x01]`).
- **`REGEX-0157`, where the second reading is given.** `relaxed` will read a pattern its own reading refuses once more as the default profile reads it. A generated parser runs one whole parse, so the second reading is given where a parser is built: every entry point of the embedding API (`parse_grammar_profile_named…`, the `families::regex::embed` functions) and the parseability probe. A consumer that builds the generated `Parser` type itself gets the one reading of the profile it sets. Designed and drafted, not built (`ENGINE-UNIVERSAL-SERVICES.149`).
- **`REGEX-0143`.** RGX replayed the two lists of the update below on its pin, `1.1.106`: the four conditional forms compile there and the four `DEFINE` forms are refused, as in `1.1.113` to `1.1.117`.

## Maintenance Update 2026-12-15 — the open entry `REGEX-0143` gains two consequences of its cause; the open question of `REGEX-0157` is decided (`PGEN-REGEX-PCRE2-0088`; DOCUMENTS ONLY; release/contract/schema versions UNCHANGED)

Found while the repair of `REGEX-0143` was read on a candidate grammar, beside the full CI mirror that precedes the push of release `1.1.117`. No parser byte moves and no verdict of the release changes; this update states what the release does.

- **`REGEX-0143`, the seven other spellings of a lookbehind.** The cause was known: `(?<*` and the six alphabetic names are not read as lookbehinds. Two consequences were not: the conditional's alphabetic assertion accepts an unbounded body (`(?(*plb:a*)b)`, PCRE2's error 125), and a `DEFINE` group in the length of one of the seven is not skipped, so four patterns that PCRE2 compiles are refused (`(*plb:(?(DEFINE)(?<=a*))b)c` and three more). The section *Current PCRE2-conformance snapshot* lists every form with the way around; the ledger row has the replay on the kept probes of five releases.
- **The repair is read, not built.** A candidate of the grammar reads every form of the family as `pcre2test` 10.47 does under the default profile (93 forms asked), and `relaxed` keeps every pattern it accepts today and gains the four above. It is scheduled for the release after `1.1.117`; that release narrows the default profile on this family, and its note will say so.
- **`REGEX-0157`, decided.** `relaxed` will read a pattern that its own reading refuses once more as the default profile reads it: the whole pattern, not class by class. So `relaxed` refuses nothing the default profile accepts, by construction and for every construct, and a pattern that needs a different reading for each of its classes, `[\N{U+41}-A][\N{U+7F}-~]`, stays refused as PCRE2 refuses it. The mechanism is the engine's (`ENGINE-UNIVERSAL-SERVICES.149`); it is not built.

## Maintenance Update 2026-12-15 — REGEX-PCRE2-FIDELITY `ROUTED-IN-5`: the cost that release `1.1.117` added to every parse is taken out by the grammar's shape, +16.2 % and +21.3 % instructions per parse against `1.1.116` where the release read +104.5 % and +89.3 % (`PGEN-REGEX-PCRE2-0085`; IMPLEMENTATION-ONLY; SURFACE-NEUTRAL; release/contract/schema versions UNCHANGED)

**What this is.** A repair of the release's own speed, **not** a change of what the parser reads and not a downstream-reported bug. Release `1.1.117` was measured on 2026-12-14 at about twice the instructions per parse of `1.1.116` and was not pushed for that reason. This update rewrites the rules that made a pattern pay for readings it does not use. Every text parses or is refused as before, with the same tree.

**What changed in the grammar** (each change is explained at its rule in `grammars/regex.ebnf` and measured in the task record, `docs/tasks/REGEX-PCRE2-FIDELITY.md`, `ROUTED-IN-5`, part 3, thirteenth slice):

- `raw_control_char` lists its 28 characters where it excluded the others by lookaheads, which had cost ten rules their choice on the first byte;
- an alternative is a sequence, the ignored text and then a concatenation that opens with a piece that is not ignored text (`real_piece`, `real_inner_piece`), where it was a choice behind a lookahead to its own end (`alternative_end` and `empty_alternative_ahead` are gone);
- a group's body is written in the group's own rule (`group_body`, `group_body1` and `assert_body` are gone);
- a class item is judged by one lookahead where it was judged twice, the quoted end of a range is left-factored (`class_run_range_rest`), and a range's order is asked only where a hyphen follows (`class_range_start_ahead`);
- an option group asks about the option's scope only after a first option letter is seen (`modifier_spec_ahead`), and a lookahead leaves the length of a lookbehind only where it is in one (`lookbehind_left`).

The grammar has 541 rules where it had 540.

**Versions UNCHANGED — no re-pin beyond the one `1.1.117` asks for.** Parser release stays `1.1.117`, contract stays `1.1.120`, AST-dump schema stays `1`. Release `1.1.117` was not pushed before this update, so no consumer holds a build it replaces: the published `1.1.117` is this one.

| What downstream consumes | Release `1.1.117` after its update of 2026-12-14 | After this update |
|---|---|---|
| Accepted language (what parses, what is refused) | (baseline) | **identical**: each of 6,638 texts is accepted or refused as before under both profiles (one table, byte-identical to the release's), and so is each of the oracle's 2,309 patterns (1,824 accepted by default and 1,949 under `relaxed`, the tables byte-identical) |
| AST | (baseline) | **byte-identical**: every accepted text of those lists has the tree it had (the table of the trees that differ from those of `1.1.116`, 490 lines over the 6,638 texts and both profiles, is byte-identical to the release's, and so is the tree digest of each of the oracle's 2,309 patterns under both profiles) |
| Rule names a consumer may see in a diagnostic or a trace | 540 rules | 541: `alternative_end`, `empty_alternative_ahead`, `group_body`, `group_body1` and `assert_body` are gone; `real_piece`, `real_inner_piece`, `class_run_range_rest`, `class_range_start_ahead`, `modifier_spec_ahead` and `lookbehind_left` are new |
| The generated parser's bytes | sha256 `653a21d292c7bbe1…`, 79,423,560 bytes | sha256 `1b14f7ae577ff485…`, 77,457,517 bytes |
| Speed against `1.1.116`, instructions retired per parse | +104.5 % and +89.3 % (the oracle's patterns without a backslash and with one) | +16.2 % and +21.3 % (the same two lists, the three probes read in one run) |

**Measured after.** Instructions retired per parse (`perf_ab/instructions.py`: the three optimized probes of the whole crate read in one run, `1.1.116` as kept, the release as it stood after its first update, this build; the lowest of three repeats, the harness in every count, largest spread between repeats 0.04 %). On the oracle's patterns without a backslash: 55,952 instructions on `1.1.116`, +104.5 % on the release as it stood, +16.2 % now. With a backslash: 65,625, +89.4 % (its record printed +89.3 %: 89.327 in the run of 2026-12-14, 89.360 in this one, the same kept probe), +21.3 %. By form, against `1.1.116` (the wider table is in the task record): a single letter `a` +27.7 % then, +2.4 % now; one group `(a)` +53.3 % then, +12.8 % now; one class `[a-z]` +145.1 % then, +16.1 % now; one quantifier `a+` +35.7 % then, +12.9 % now; an option `(?i)a` +50.6 % then, +30.7 % now; a pattern under the option `x`, `(?x)a b`, which uses the release's new reading, +281.7 % then, +221.3 % now. Timed (`perf_ab/run_ab.sh` and `adjudicate.py`: the generated parser alone on the oracle's 2,309 patterns, interleaved sweeps, the lower of two a side; the two base sweeps 1.479 % apart): the geomean of a parse reads 1024.12 ns on `1.1.116` and 1258.81 ns on this build, +22.9 %, where the release as it stood read +81.2 %; 2,172 patterns are more than 5 % slower than on `1.1.116` and 2,006 more than 10 %. Against the release as it stood (its kept probe, the same instrument): -32.5 % on the geomean, 2,304 patterns more than 5 % faster.

**The release's speed gate is still not met, and what is left is not the grammar's.** The gate allows +1.0 % on the timed geomean unless a release declares another ceiling and says why. The adjudicator refuses this build against `1.1.116` (`REGEX-PERF-AB-ADJUDICATION: REFUSE cells=2309 flips=6 over_bound=2 inherited=1 cand_max_other_ns=146500 pooled_delta_pct=+22.916`): the pooled geomean moves by +22.92 %, more than the declared ceiling +1.00 %; line 725 crosses the settled bound: 373625 ns on the base, 452667 ns on the candidate. No other ceiling is declared for this release, because the patterns that use none of its new readings still pay: a single letter reads +2.4 % in instructions per parse, an alternation `a|b` +2.4 %. What a pattern still pays is paid where the release must ask something it did not ask before: whether the option `x` is in force at the two ends of a group, whether ignored text stands before a piece, whether a class range is in order, whether a quantifier stands in the length of a lookbehind. Each question is a directive on a rule. The engine decodes a question from its directive's text at every evaluation, and it enters the rule and takes a checkpoint of its store before the question can refuse. That cost is the engine's, for every grammar that asks; it is measured and owned by task leaf `ENGINE-UNIVERSAL-SERVICES.136`, and it is not removed by a path for regex alone.

**Two things added beside the repair.** Ledger `REGEX-0159`: a repetition of more than 10,000 items, refused by release `1.1.106` as built before 2026-08-28 and read by every build since, is recorded for regex and held by a lock test (it was recorded for SystemVerilog and VHDL only). And a lock test holds the patterns whose first alternative is empty (the empty pattern, `|a`, `(|)`, `(?:|a)`, `(?<n>|a)`, ten more), which every release reads and no test of their own held.

## Maintenance Update 2026-12-14 — REGEX-PCRE2-FIDELITY.4.8.1: the sample generator no longer writes a quote that ends early, nor the option letter `x` (`PGEN-REGEX-PCRE2-0084`; IMPLEMENTATION-ONLY; SURFACE-NEUTRAL; release/contract/schema versions UNCHANGED)

**What this is.** A repair of PGEN's own sample generator, the tool that writes test patterns from the grammar, **not** a downstream-reported bug and not a change of what the parser reads. Release `1.1.117` as first built let the generator write two kinds of text that are no pattern, which the parser rightly refused (PCRE2 10.47 refuses each too): a quote `\Q…\E` that ends before its own end, and text written as if the option `x` were unset after the generator had itself written `(?x)`. Measured from the pattern's entry at ten seeds, 4,000 samples each: 16 of 40,016 samples were refused, 12 for the letter `x` and 4 for an early end. Both come from rules whose validity a lookahead states, and the generator writes nothing for a lookahead.

**What changed in the grammar.** Four rules carry a generation-side gate (`@gen_predicate` on a fact that nothing emits: the generator does not write the rule, the parser and its tree do not see the gate), and each is certified by a declared witness (`@witness`): `quoted_lone_backslash`, `quoted_final_backslash`, and two rules that are NEW because a gate needs a named rule to stand on:

- `quoted_run_lone_backslash = "\\" &quoted_run_last_ahead -> $1`, read by `quoted_run_inner_piece` where the same two elements stood inline;
- `modifier_extended = "xx" -> "xx" | "x" -> "x"`, read by `modifier_item` in place of its third and fourth alternatives.

Each new rule returns what the inline alternative returned. The grammar has 540 rules where it had 538.

**Versions UNCHANGED — no re-pin beyond the one `1.1.117` asks for.** Parser release stays `1.1.117`, contract stays `1.1.120`, AST-dump schema stays `1`. Release `1.1.117` was not pushed before this update, so no consumer holds the build it replaces: the published `1.1.117` is this one.

| What downstream consumes | Release `1.1.117` as first built | After this update |
|---|---|---|
| Accepted language (what parses, what is refused) | (baseline) | **identical**: 6,638 measured texts under both profiles, the verdict table re-derived byte-identical; the PCRE2 oracle's 2,309 cells, accepted 1,824 by default and 1,949 under `relaxed`, no verdict moves |
| AST | (baseline) | **byte-identical**: the two freeze tables of those texts re-derived byte-identical (8,295 trees compared), and the sha256 of the AST dump of every accepted oracle cell under both profiles |
| Rule names a consumer may see in a diagnostic or a trace | 538 rules | two more: `modifier_extended`, `quoted_run_lone_backslash` |
| The generated parser's bytes | sha256 `4b44ab11b4af8a7d…`, 79,402,100 bytes | sha256 `653a21d292c7bbe1…`, 79,423,560 bytes (two functions more) |
| Speed | (baseline) | **unchanged by the update**: instructions retired per parse +0.012 % and -0.001 % (the oracle's patterns without and with a backslash; lowest of three runs, spread 0.09 %). The release's own speed against `1.1.116` did not pass: see *The whole-crate proof* below |

**Measured after.** The certificate at seeds 0, 7 and 42, with no profile named and with each named: `total=514 proof=121 witness=393 UNKNOWN=0 fully_certified=true` under `pcre2` and `total=529 proof=125 witness=404 UNKNOWN=0 fully_certified=true` under `relaxed`, no refused sample in the nine runs. The grammar declares 24 witnesses under the default profile and 25 under `relaxed`; every one holds in each run, and 42 to 46 rules have a declared text as their only witness. The generator, from the pattern's entry at the same ten seeds: 3 of 40,003 samples refused, none of them a quote or the letter `x` (a numbered reference to a group the pattern does not hold, twice; a group name used twice), each refused by PCRE2 too. The duality hunt's six regex lanes read no break, and the two signatures that release `1.1.117` had pinned are removed from the gate's contract.

**The whole-crate proof of release `1.1.117`: its functionality passes, its speed does not.** The release was committed on a cut-down build of the crate and owed its proof on the whole crate. That proof was run on this build. Passed: the library suite with every family compiled in (the 14 tests that a cut-down crate cannot run among them) and the release's four lock tests, `parse_harness_equivalence_gate`, `duality_hunt_gate` on all of its lanes (the three of the SystemVerilog preprocessor among them), `regex_formal_exhaustive_closure_gate`, the PCRE2 oracle gate against the pinned 10.47 tester, `regex_ast_shape_contract_gate`, `regex_parser_integration_contract_gate`, `regex_parser_family_status_gate`, `regex_parser_book_gate`, `check_generated_reproducibility.sh`, `clippy_on_rust_change` and the tests of the `ast_pipeline` binary each passed, and the certification status page of the platform book is re-derived from the whole-crate binary. The figures are in the task record (`docs/tasks/REGEX-PCRE2-FIDELITY.md`, `ROUTED-IN-5`, part 3, twelfth slice). **Its speed did not pass.** Measured that day for the first time, on optimized whole-crate probes: against `1.1.116` the release retires +104.5 % instructions per parse on the oracle's patterns that hold no backslash and +89.3 % on those that hold one (lowest of three runs, spread 0.06 %; the gate's ceiling on the timed geomean is +1.0 %). By construct: a letter +28 %, a capture group `(a)` +53 %, a class `[a-z]` +145 %, `(?i)a` +50 %, a condition `(a)(?(1)b|c)` +65 %. Timed on the oracle's 2,309 patterns (the generated parser alone; the lower of two sweeps a side; the two sweeps of `1.1.116` 0.97 % apart): the geomean moves from 1,033.64 ns to 1,872.50 ns (+81.2 %), and 2,302 of the 2,309 patterns are more than 10 % slower. One pattern crosses the bound of 425,000 ns that `PGEN-RGX-0078` settled for the slowest cell (line 725 of `testinput2`: 375,958 ns to 601,584 ns), and the one pattern that was over it already is +187.5 % slower (line 1653: 764,333 ns to 2,197,791 ns). The probe times the parser without the checks that follow a parse; the checks this release moved into the grammar cost `1.1.116` 771 instructions per pattern after the parse, about 1.3 % of the 58,458 the release adds: the moved checks do not account for the cost. A reading on the consumers' own entry, checks included, is owed with the repair. The cost is the release's as first built; the maintenance update adds +0.01 %. **The release is not pushed as it stands**: the cost is attributed and repaired first, in a further build that keeps the language and the trees (`docs/tasks/REGEX-PCRE2-FIDELITY.md`, *the speed of release `1.1.117`*).

**What the generator does not write, and who owns it.** Seven rules of the grammar are now closed to the generator under four kinds of missing capability (the end of the pattern, the order of a range's ends, the text a lookahead asks for, an option the parser records by a lookahead). Task leaf `STIMULI-SIGNOFF.16` owns the four; `REGEX-PCRE2-FIDELITY.4.8.1` keeps the generated forms that are still no pattern, with their measured rates.

## Maintenance Update 2026-12-08 — a wrong tree under the option `x` added to the open entry `REGEX-0140` (`PGEN-REGEX-PCRE2-0073`; DOCUMENTS ONLY; release/contract/schema versions UNCHANGED)

Found here on 2026-12-08, while reading for the release that repairs `REGEX-0140` and `REGEX-0141` (no downstream report; told to RGX by mail the same hour, because its builder puts `(?x)` before a pattern for its ignore-whitespace option). Measured on the kept probe of release `1.1.116` and asked of the pinned `pcre2test` 10.47.

| Pattern | The tree returned | What PCRE2 reads |
|---|---|---|
| `(?x)a +` | the piece `"a"`, then a space that carries the quantifier `+` | `a+` (subject `aa`, match `aa`) |
| `(?x)a + ?` | `"a"`, a space with `+`, a space with `?` | `a+?` (subject `aa`, match `a`) |
| `(?x)a (?#c) +` | `"a"`, a space, the comment, then a space that carries `+` | `a+`, across the comment (subject `aa`, match `aa`) |
| `(?x)a b` | `"a"`, `" "`, `"b"` | `ab` (the subject `a b` does not match) |

The cause is the one of `REGEX-0140`: the grammar does not know which option is in force at a position and returns the raw tree. A consumer can drop a blank piece; it cannot recover a quantifier that the tree gives to the blank. Every release is expected to be affected (not replayed). Way around until the repair: under `x`, no blank and no comment between an item and its quantifier, or between a quantifier and its lazy or possessive mark.

**What the repair returns, agreed with RGX by mail on 2026-12-08: the effective tree.** An ignored blank and a `#` comment are no node; a quantifier and its lazy or possessive mark are on the item PCRE2 gives them to; every node keeps the offsets of its own source text. It holds under both profiles, because it repairs a wrong tree. It changes the tree of every pattern that holds a blank outside a class under `x`. One verdict changes with it: `(?x) +` is accepted today and PCRE2 refuses it (error 109); without the blank the text is a lone `+`, which both profiles refuse. RGX stated that it has a pass of its own that moves a quantifier from ignored white space to the item before, and that this pass misses the lazy mark of `(?x)\Aa + ?`. The tree before and after enters this contract with the release.

**A second entry, `REGEX-0144`, opened the same day: a quantifier written after a comment, an option setting or a callout** (no option in the pattern; the kept probes of `1.1.113` to `1.1.116` alike, both profiles).

| Pattern | Here | PCRE2 10.47 |
|---|---|---|
| `a(?#c)+` | accepted; the tree is the piece `"a"`, then the comment carrying `+` | `a+` (subject `aa`, match `aa`) |
| `a(?#c){2}` | accepted; the comment carries `{2}` | `a{2}` |
| `a+(?#c)?` | accepted; `a+`, then an optional comment | the lazy `a+?` (subject `aa`, match `a`) |
| `(?#c)+`, `(?#)?+`, `a\|(?#c)+` | accepted | refused, error 109 |
| `(?i)+`, `a(?i)+` | accepted | refused, error 109 |
| `(?C1)+`, `a(?C1)+` | accepted | refused, error 109 |

The grammar lists a comment, an option setting and a callout among the forms a quantifier may follow. PCRE2 reads a comment as nothing, so a quantifier after it belongs to the item before the comment. Way around: write the quantifier directly after its item, and the comment after the quantifier. The repair comes with `REGEX-0140` and `REGEX-0141`, by one mechanism. It is a TREE CHANGE for an accepted pattern that holds a quantifier after a comment and a NARROWING for the seven forms PCRE2 refuses; Agreed with RGX by mail on 2026-12-08: a comment is no node of the tree under either profile, and the quantifier with its lazy or possessive mark is on the item before it. So `(?#c)+`, `(?#)?+` and `a|(?#c)+` will be refused under both profiles: without the comment each opens a branch with a quantifier, which both profiles refuse today (`+`, `?+`, `a|+`). `(?i)+`, `a(?i)+`, `(?C1)+` and `a(?C1)+` will be refused under `regex_default` and stay accepted under `relaxed`, the option setting or the callout carrying the quantifier as today. RGX stated that it depends on none of the seven forms and asks for no opt-out; the four keep it, because `relaxed` is the opt-out from every refusal taken from PCRE2. The release note will list the changed verdicts, and the tree before and after enters this contract with the release.

**A third entry, `REGEX-0145`, opened the same day: a quantifier that follows a quoted run through a stray `\E` or an empty quote** (no option in the pattern; the kept probes of `1.1.113` to `1.1.116` alike, both profiles).

| Pattern | Here | PCRE2 10.47 |
|---|---|---|
| `\Qab\E+` | the pieces `"a"` and `"b"`, the second carrying `+` (right today: the control) | `ab+` |
| `\Qab\E\E+` | ONE piece, the quoted literal `ab`, carrying `+` | `ab+` (subject `abab`, match `ab`; subject `abb`, match `abb`) |
| `\Qab\E\Q\E+` | the same | `ab+` |
| `\Qab\E\E{2}` | the quoted literal carrying `{2}` | `ab{2}` (subject `abab`, no match) |
| `\Qab\E\E+?`, `\Qab\E\E*+` | the quoted literal carrying the lazy or the possessive quantifier | the last character carries it |

PCRE2 reads a quoted run character by character, so a quantifier after it belongs to the run's last character, and a stray `\E` or an empty `\Q\E` before the quantifier changes nothing. The grammar has a rule for the quantifier written directly after the closing `\E`; with such text in between it reads the general form, where the whole quoted literal is the item. Way around: write the quantifier directly after the closing `\E`. The repair comes with `REGEX-0140`, `REGEX-0141` and `REGEX-0144`, whose question it shares: what PCRE2 skips between an item and its quantifier. It is a TREE CHANGE and no change of verdict: each pattern will return the pieces `\Qab\E+` returns today. One more shape moves with it: `\Qa\E\E+`, a run of one character, returns a quoted literal carrying the quantifier and will return the piece `"a"` carrying it, as `\Qa\E+` does. A quoted run with no quantifier after it stays one quoted-literal piece. RGX was told by mail on 2026-12-08; the tree before and after enters this contract with the release.

**`REGEX-0137` read again the same day: a class range that runs backwards to a space or a tab at the end of the class** (no option in the pattern; the kept probes of `1.1.113` to `1.1.116` alike, both profiles). The entry dates from 2026-12-07. A second entry, `REGEX-0146`, was opened for it on 2026-12-08 by mistake and is rejected as a duplicate (`PGEN-REGEX-PCRE2-0076`).

| Pattern | Here | PCRE2 10.47 |
|---|---|---|
| `[b- ]` | ACCEPTED; the class holds a range from `b` to a space | error 108, *range out of order in character class* |
| `[b-` + a tab + `]`, `[!- ]`, `[^b- ]`, `[\x62- ]`, `[b-  ]`, `[b- \E]`, `[b- \Q\E]` | accepted alike | error 108 |
| `[a- b]` | refused (the control: a member follows the blank) | error 108 |
| `[ - ]` | accepted (the control: the range is in order) | compiles |
| `(?xx)[b- ]` | accepted; the tree holds the range (`REGEX-0141`) | compiles: the blank is ignored and the hyphen is a literal |

Two readers judge a class range, and here neither does. The grammar's order check does not form for an unescaped blank end point and leaves the range to the validator. The validator, after a hyphen, skips spaces and tabs before it looks for the closing `]`, which PCRE2 does under `xx` only, and takes the hyphen for a literal. Way around: refuse a `class_range` whose start is above its end. The repair comes with `REGEX-0141`, in the release after `1.1.116`. It is a NARROWING under the default profile, where these texts will be refused. `relaxed` keeps accepting them with today's tree: the opt-out that a narrowing of this parser ships with. Under `(?xx)` the text stays accepted under the default profile and returns the members `b` and `-`. RGX was told by mail on 2026-12-08; the verdicts before and after enter this contract with the release.

**A fourth entry, `REGEX-0147`, opened the same day: inside a class, a hyphen beside a quoted run of two or more characters** (no option in the pattern; the kept probes of `1.1.113` to `1.1.116` alike, both profiles; both accept every row).

| Pattern | The class body returned here | PCRE2 10.47 |
|---|---|---|
| `[\Qb\E-z]` | the range from `b` to `z` (right today: the control) | the range from `b` to `z` |
| `[\Qab\E-z]` | the quoted literal `ab`, the member `-`, the member `z` | `a` and the range from `b` to `z` (it matches `m`, not `-`) |
| `[a-\Qyz\E]` | `a`, `-`, the quoted literal `yz` | the range from `a` to `y`, and `z` |
| `[\Qab\E-\Qyz\E]`, `[^\Qab\E-z]`, `[\Qab\E\E-z]` | the hyphen as a member, alike | a range, alike |
| `[\Qab\E-]` | `ab` and the member `-` (right today) | `a`, `b`, `-` |

Inside a class PCRE2 reads a quoted run character by character: a hyphen after the run starts a range at its last character, a hyphen before it ends a range at its first. The grammar forms a range end point from a quote of exactly one character and reads a longer quote as a list of members. On the rows of this table no verdict differs: the tree does. (Corrected 2026-12-08: this sentence said that the validator reads the bytes PCRE2's way and that no verdict differs at all. It compares the FIRST byte of a quoted run; the correction is three paragraphs below.) Way around: write the end point outside the quote (`[\Qa\Eb-z]`). The repair comes in the release after `1.1.116`, beside `REGEX-0145`, the same reading outside a class. It is a TREE CHANGE, and a change of verdict where the range is out of order (the correction below): the run's last character becomes the range's start and the characters before it stay members; the run's first character becomes a range's end and the rest stay members. RGX was told by mail on 2026-12-08; the tree before and after enters this contract with the release.

**A fifth entry, `REGEX-0148`, opened the same day: a lazy or possessive mark that follows its quantifier through a stray `\E` or an empty quote is refused** (no option in the pattern; the kept probes of `1.1.113` to `1.1.116` alike, both profiles).

| Pattern | Here | PCRE2 10.47 |
|---|---|---|
| `a+?` | accepted, lazy (right today: the control) | `a+?` |
| `a+\E?`, `a+\E\E?` | REFUSED | the lazy `a+?` |
| `.*\Q\E?` | REFUSED | the lazy `.*?` |
| `a+\Q\E+`, `a*\E+` | REFUSED | the possessive `a++`, `a*+` |
| `a{2}\E?`, `a?\E?` | REFUSED | compiles (`a??` for the second) |
| `a\E+` | accepted, `a+` (right today) | `a+` |

PCRE2 skips a stray `\E` and an empty `\Q\E` wherever they stand. The grammar lets a quantifier reach its item through such text and asks for the mark directly after the quantifier. Way around: write the mark directly after its quantifier. The repair comes in the release after `1.1.116`, with `REGEX-0144`, where a comment stands in the same place. It is a WIDENING under both profiles: each pattern will be accepted with the tree of the same pattern written without the skipped text. RGX was told by mail on 2026-12-08.

**A sixth entry, `REGEX-0149`, opened the same day: the `]` that opens a class never starts a range** (no option in the pattern; the kept probes of `1.1.113` to `1.1.116` alike, both profiles; both accept every row but the last).

| Pattern | The class returned here | PCRE2 10.47 |
|---|---|---|
| `[\]-a]` | the range from `]` to `a` (right today: the control) | the range from `]` to `a` |
| `[]-a]` | `initial_close: true`; the body is `-`, `a` | the range from `]` to `a` (it matches `^`, not `-`) |
| `[^]-a]`, `[\E]-a]`, `[]-\Qa\E]`, `[]-\x61]` | the hyphen as a member, alike | a range, alike |
| `[]-a-z]` | `-` and the range from `a` to `z` | the range from `]` to `a`, then `-` and `z` |
| `[]-]`, `[]a-c]` | `]` and `-`; `]` and the range (right today) | the same |
| `[]-A]`, `[]--]`, `[]-\d]` | refused (right today: the validator) | error 108, 108, 150 |
| `[]-a-A]`, `[^]-a-A]`, `[]-z-a]`, `[]-a--]`, `[]-a-\d]` (found 2026-12-08, later that day) | REFUSED | compiles: the range from `]` to `a`, then `-` and the last item |

In PCRE2 the `]` that stands first in a class is a literal and may start a range. The grammar reads it by a rule of its own, outside the class's items, so the hyphen after it becomes a member. The validator reads the bytes PCRE2's way, so no verdict differs on the first six rows: the tree does. **Corrected the same day (`PGEN-REGEX-PCRE2-0082`): a verdict does differ**, on the last row. With no range from the bracket, the hyphen after it is a member and the next two items around a second hyphen are read as a range of their own; in `[]-a-A]` that is `a-A`, out of order, and the class is refused under both profiles by every kept release, where PCRE2 compiles it. Nine such forms were read, two of them in a class nested in an extended class. Way around: `[\]-a]`. The repair comes in the release after `1.1.116`. It is a TREE CHANGE, and a WIDENING for the refused forms of the last row (this sentence said "no change of verdict" until `PGEN-REGEX-PCRE2-0082`; RGX is told the correction): `[]-a]` will return the tree that `[\]-a]` returns today, `initial_close` empty and one `class_range` from `]` to `a`; `initial_close` stays true where that `]` is a plain member. RGX was told by mail on 2026-12-08, with the tree before and after, and agreed the same day (it ignores an empty `initial_close` and lowers the range directly); the two trees enter this contract with the release.

**`REGEX-0147` is wider than its table above: the reading chains.** PCRE2 reads `[\Qab\E-\Qcd\E-\Qef\E]` as `a`, `b` to `c`, `d` to `e`, `f`, and `[a-\Qyz\E-~]` as `a` to `y`, `z` to `~`. Release `1.1.116` returns `[\Qab\E-\Qc\E-k]` as `ab`, `-` and a range from `c` to `k`; PCRE2 reads `a`, `b` to `c`, the member `-`, `k`. The tree after uses the same two node shapes: a `class_quoted_literal` for the characters of a run that are no end point, and a `class_range` whose ends are `class_quoted_range_atom`.

**A seventh entry, `REGEX-0150`, opened the same day: a raw control character is refused wherever it would be a literal** (found by the first comparison of the released parser with PCRE2 on its thirty test inputs, `testinput6` line 4996; the kept probes of `1.1.113` to `1.1.116` alike, both profiles). `<hh>` stands for the one raw character of that code.

| Pattern | Here | PCRE2 10.47 |
|---|---|---|
| `a<01>b`, `a<00>b`, `a<1F>b`, `a<7F>b` | refused | compiles: a literal |
| `[a<01>b]`, `[<01>-<05>]` | refused | compiles: a member, a range |
| `\Qa<01>b\E`, `\<01>`, `a<01>*` | refused | compiles |
| `a<09>b`, `a<0B>b`, `a<0D>b` (white space) | accepted (right today) | compiles |
| `\x01`, `\x{19}`, `\e`, `[\x01-\x05]` (the escapes) | accepted (right today) | compiles |

The 28 codes are U+0000 to U+0008, U+000E to U+001F and U+007F. No character rule of the grammar holds them. PCRE2's manual: "There is no restriction on the appearance of non-printing characters in a pattern". Way around: the escape. The repair comes in the release after `1.1.116`. It is a WIDENING under both profiles; the character is returned as the literal, the class member or the end of a range that any other character is, and no pattern accepted today changes its tree. RGX was told by mail on 2026-12-08 and gets the trees before the grammar is frozen.

**`REGEX-0142` has a fourth form, found the same way** (`testinput1` line 6309): a quantifier after a lookahead nested in a lookbehind is refused, `(?<=(?=.)*a)b`, `(?<=(?!.)+a)b`, `(?<=(*pla:.){2,}a)b`, where PCRE2 compiles each (its source: "Ignore any qualifiers that follow a lookahead assertion"). `(?<=a(?=.)?)b` is accepted today. PCRE2 refuses the quantifier after a nested lookbehind or a `DEFINE` group, `(?<=(?<=a)*b)c`, and so does this parser. The repair comes with the sign of a relative call, in the release after `1.1.116`: a WIDENING under both profiles, no tree change.

**Two entries that accept what PCRE2 refuses, opened the same day; both `Released` in `1.1.121`, what follows describes the older releases.** `REGEX-0151`: any name is accepted between the braces of `\p{…}` and `\P{…}`: `\p{Foo}`, `[\p{Foo}]`, `\p{sc:L}`; every PCRE2 library refuses an unknown property (error 147). `REGEX-0152`: a group name may hold any character above U+007F: `(?<a×>x)`, `(?'²ABC'...)`; PCRE2 in UTF mode allows a letter or an underscore first, then letters, decimal digits and underscores (`^[_\p{L}][_\p{L}\p{Nd}]*\z`), and refuses these in every mode (errors 142 and 162). `(?<aé>x)` is read as PCRE2 reads it. Until the repairs a consumer that needs PCRE2's verdict checks the property name and the name's characters itself. Both repairs are NARROWINGS of the default profile, with `relaxed` as the way back. The second needs a native terminal for a letter and a decimal digit, which the engine does not have (`ENGINE-UNIVERSAL-SERVICES.144`). RGX was asked on 2026-12-08 whether either refusal would change a public verdict of its own; the order follows its answer.

**`REGEX-0142` has a fifth and a sixth form, found the same day while its repair was written** (`PGEN-REGEX-PCRE2-0080`; the kept probes of `1.1.113` to `1.1.116` alike, both profiles; PCRE2 10.47 without and with UTF mode).

| Pattern | Here | PCRE2 10.47 |
|---|---|---|
| `(?<=a{,})b`, `(?<=a{x,})b`, `(?<=[a]{,})b`, `(?<!a{,})b` | REFUSED | compiles: the braces hold no quantifier and are characters |
| `(?<=a{})b`, `(?<=a{1,2,})b`, `(?<=a{,2})b` | accepted (right today) | compiles |
| `(?<=a{,}+)b`, `(?<=a{2,})b` | refused (right today) | error 125 |
| `(?<=(*scs:(1)a*))(b)`, `(?<=(*scan_substring:(1)a+))(b)` | REFUSED | compiles: a scan-substring group adds no length, as a lookahead adds none |
| `(?<=(*scs:(1)a)*b)(c)`, `(?<=(*scs:(1)a){2,}b)(c)` | REFUSED | compiles: the quantifier after that group is ignored |
| `(?<=(*scs:(1)a))(b)` | accepted (right today) | compiles |
| `(?<=(*scs:(1)a)b*)(c)`, `(?<=(*scs:(1)(?<=a*)))(b)` | refused (right today) | error 125 |

Way around for the first form: write the braces' characters as escapes, `(?<=a\{,\})b`. For the second there is none inside the lookbehind.

**An eighth entry, `REGEX-0153`, opened the same day: under the option `x` the validator reads a comment's text** (the kept probes of `1.1.113` to `1.1.116` alike, both profiles; `⏎` is a newline).

| Pattern | Here | PCRE2 10.47 |
|---|---|---|
| `(?x)(?<=a #*⏎)b`, `(?<=(?x)a #*⏎)b`, `(?x)(?<=a # b+⏎)c` | REFUSED: the comment's `*` or `+` is read as a quantifier | compiles |
| `(?x)(?<=a) # (?<=a*)⏎b` | REFUSED: the comment's text is read as a lookbehind | compiles |
| `(?x)(?<= a ? + )b`, `(?x)(?<= a {2} #c⏎ + )b` | REFUSED: the mark after a blank or a comment is read as a quantifier of its own | compiles: `a?+`, `a{2}+` |
| `(?x)(?<=a#⏎*)b`, `(?x)(?<=(?-x)a #*)b` | refused (right today) | error 125 |
| `(?x)(?<=a) #*⏎b`, `(?x)(?<=a ?? )b` | accepted (right today) | compiles |
| `(?x) # (x) ⏎ (b)(*scs:(2)a)` | ACCEPTED: the comment's parenthesis is counted as a group | error 115: the pattern holds one group |

The validator reads the pattern's bytes and knows no option; ledger `REGEX-0141` names the same cause for a class under `xx`. Way around: no `*` and no `+` in a comment under `x` inside a lookbehind, or the comment group `(?#…)`, which release `1.1.116` reads; the mark directly after its quantifier.

**A ninth entry, `REGEX-0154`, opened the same day: release `1.1.116` changed a verdict that its section did not state, and the new verdict is kept.**

| Pattern | `1.1.113` to `1.1.115` | `1.1.116` | PCRE2 10.47 |
|---|---|---|---|
| `(?<=(?(DEFINE)(?<=a*))b)c`, `(?<!(?(DEFINE)(?<!a+))b)c` | accepted | REFUSED | compiles |
| `(?<=(?(DEFINE)(?<n>(?<=a*)))b)c(?&n)` | accepted | REFUSED | compiles |
| `(?(DEFINE)(?<=a*))b`, `(?=(?(DEFINE)(?<=a*))b)c` | refused | refused | error 125 |
| `(?<=(?(DEFINE)(?<=a))b)c` | accepted | accepted | compiles |

Both profiles alike. PCRE2 skips a `DEFINE` group when it measures a lookbehind, and with it the lookbehinds inside that group, so the inner one gets no length: its compiled code holds no `Reverse` item, and for a bounded body it then matches wrongly (`(?<=(?(DEFINE)(?<n>(?<=c)x))b)c(?&n)` does not match `bcx`; with the group before the lookbehind it matches `cx`; PCRE2 10.47 and 10.48). The tool's manual is the rule: "The contents of a lookbehind assertion are restricted such that there must be a known maximum to the lengths of all the strings it matches". Release `1.1.116` judges every lookbehind it reads, so it refuses these; the refusal is KEPT under both profiles, a decided divergence from the tool, and the next release keeps it. Way around: write the `DEFINE` group outside the lookbehind. RGX was asked by mail on 2026-12-08 whether it needs `relaxed` to accept them again.

**How the next release repairs `REGEX-0142` and `REGEX-0153`: two of the validator's three checks are written in the grammar** (decided 2026-12-08). The grammar of that release knows which of `x` and `xx` is in force at each position (`REGEX-0140`, `REGEX-0141`); the validator cannot. So the length of a lookbehind and the reading of a class leave the validator. It keeps one check, the capture list of a scan-substring group, until the grammar counts groups; the last row of the eighth entry's table stays as it is until then. What a consumer will see: every REFUSED row of the two tables above accepted, under both profiles. The check itself moves no tree: a pattern keeps the tree the grammar gives it, which for a pattern under `x` is the tree of `REGEX-0140`'s repair. Under `relaxed` only, a text `(*name:…)` that `relaxed` reads as a verb of an unknown name is no longer judged as a pattern: `(?<=a(*plb:b*))c` and `(*foo:[z-a])b`, refused today, become accepted with the verb's tree. Read on the interpreter, the grammar alone and nothing built: of 283 reference patterns the candidate refuses 2 that PCRE2 compiles, the two of `REGEX-0154`, where release `1.1.116` refuses 60. RGX gets every verdict and tree that moves before the grammar is frozen.

**CORRECTION to `REGEX-0147`, 2026-12-08 (`PGEN-REGEX-PCRE2-0081`): the verdict differs too, and its repair changes verdicts.** The entry said that no verdict differs. The validator compares the FIRST byte of a quoted run; PCRE2 starts a range at the run's LAST character. Every kept release, both profiles:

| Pattern | Here | PCRE2 10.47 |
|---|---|---|
| `[\Qab\E-c]` | accepted (the tree is `REGEX-0147`'s) | compiles: `a`, `b` to `c` |
| `[\Qaz\E-b]`, `[\Qab\E-a]`, `[^\Qaz\E-b]`, `[x\Qaz\E-c]` | ACCEPTED | error 108: `z` to `b` is out of order |
| `[\Qab\E-\Qcz\E-\Qef\E]`, `[a-\Qyz\E-b]` | ACCEPTED | error 108, in the second range of the chain |
| `[\Qza\E-b]`, `[\Qa \E-!]` | REFUSED | compiles: `z` and the range from `a` to `b`; `a` and the range from a space to `!` |
| `[\Qzb\E-a]`, `[\Qzz\E-a]` | refused (right today) | error 108 |

18 patterns of the first kind and 3 of the second were read (`docs/tasks/artifacts/regex_pcre2_fidelity/validator_walks/class_range_order.txt`). In the release that follows `1.1.116` the order of a range is asked in the grammar, at the character PCRE2 uses. Under the default profile the ACCEPTED rows become refused, a narrowing, and the REFUSED rows become accepted. Under `relaxed` the REFUSED rows become accepted, and the ACCEPTED rows stay accepted. **Corrected the same day (`PGEN-REGEX-PCRE2-0082`): not every ACCEPTED row keeps today's tree**, as this paragraph said. A range that is in order is returned as a range, as PCRE2 and the default profile read it; a range out of order stays members. Of the list's rows outside `xx` that PCRE2 refuses and `1.1.116` accepts, 12 return today's tree and 6 another, each of those a chain: `[\Qab\E-\Qcz\E-\Qef\E]` returns the quoted literals `ab`, `cz` and `ef` with two hyphens as members today, and will return `a`, the range from `b` to `c`, `z`, the hyphen and `ef`. Each such tree enters this contract before and after with the release.

**`REGEX-0147`, three more forms** (the same day; the four kept probes alike under both profiles). REFUSED where PCRE2 compiles: a range from a quoted run followed by a second hyphen, `[\Qab\E-c-a]`, `[\Qab\E-c-\d]`, `(?[[\Qab\E-c-a]])` (PCRE2: `a`, the range from `b` to `c`, then the hyphen and the last item; here the first hyphen is a member and `c-a` is read as a range out of order). ACCEPTED where PCRE2 refuses: a chain that ends at a class escape or a POSIX class, `[\Qab\E-\Qcd\E-\d]` (error 150), and the entry's forms inside a class nested in an extended class, `(?[[\Qaz\E-b]])` (error 108). The release that follows `1.1.116` accepts the first kind under both profiles; it refuses the two others under the default profile and keeps them under `relaxed`.

**An eleventh entry, `REGEX-0156`, opened the same day: in a class nested in an extended class, a hyphen after a finished range can refuse a valid class** (`PGEN-REGEX-PCRE2-0082`; the kept probes of `1.1.113` to `1.1.116` alike; the default profile).

| Pattern | Here, default profile | PCRE2 10.47 |
|---|---|---|
| `(?[[a-c-z]])`, `(?[[a-c-]])`, `(?[[a-c\-A]])` | accepted (right today: the controls) | compiles |
| `(?[[a-c-A]])`, `(?[[0-9-/]])`, `(?[[^a-c-A]])`, `(?[ [a-c-A] & [b-d-B] ])` | REFUSED | compiles: the range, the member `-`, the next member |
| `(?[[a-c-\d]])`, `(?[[a-c-[:alpha:]]])` | REFUSED | compiles |
| `(?[[\Qa\E-c-A]])` | REFUSED, under `relaxed` too | compiles |
| `[a-c-A]` (a plain class) | accepted (right today) | compiles |

Under the default profile the grammar reads a nested class as a run of single items and asks before each item that no range out of order starts there. It asks it at the item that ends a range too: in `a-c-A` it sees `c-A`. `relaxed` accepts these classes, by its second reading of an extended class; that reading holds no quote, hence the last row but one. Way around: a backslash before that hyphen, or the hyphen first or last in the class. The repair comes in the release that follows `1.1.116`: a nested class is read range by range. A WIDENING under the default profile; under `relaxed` the accepted rows then return the default profile's tree, where they return the free run today.

**`REGEX-0141`, one more form** (the same day; the four kept probes alike under both profiles): a class that holds nothing but blanks under `xx` is ACCEPTED, `(?xx)[ ]`, `(?xx)[^ ]`. PCRE2 refuses it (error 106): the blank is ignored, so the `]` stands first in the class and is a member. The release that applies `xx` refuses these under both profiles, by the rule that refuses `(?xx)[z - a]`.

**A tenth entry, `REGEX-0155`, opened the same day: a backslash inside a quote that stands before another backslash, or last** (`PGEN-REGEX-PCRE2-0081`; the kept probes of `1.1.113` to `1.1.116` alike, both profiles; PCRE2 10.47 without and with UTF mode). PCRE2's manual: "PCRE2 treats a backslash between \Q and \E just like any other character."

| Pattern | Here | PCRE2 10.47 |
|---|---|---|
| `\Q\$\E`, `\Qa\b\E` | the quote, with the backslash in its body (right today: the controls) | the same characters |
| `\Q\\E` | accepted, WRONG TREE: an empty quote, an escaped backslash, the letter `E` | the one character `\` |
| `\Qa\\b\E` | accepted, WRONG TREE: the quote `a`, an escaped backslash, `b`, a stray `\E` | `a`, two backslashes, `b` |
| `\Q\\E+` | accepted, WRONG TREE: the quantifier on the letter `E` | the quantifier on the backslash |
| `\Q\\` (the quote runs to the end) | accepted, WRONG TREE: one backslash | two backslashes |
| `\Qa` and one backslash at the end of the pattern | REFUSED | compiles: `a` and a backslash |
| `[\Q\\E]`, `[\Qa\\b\E]`, `[\Q\\E-a]` | REFUSED | compiles |
| `[\Q\b\E-c]` | accepted, WRONG TREE: one range, from the two characters `\b` to `c` | a backslash, and the range from `b` to `c` |
| `[\Q\b\E-a]` | ACCEPTED | error 108: the range from `b` to `a` |
| `\Qa\b\E+`, `\Q\$\E+` (part four, found the same day, `PGEN-REGEX-PCRE2-0082`) | accepted, WRONG TREE: the quantifier on one atom of two characters, the backslash and the character after it | the quantifier on the last character alone: `a`, a backslash, `b` repeated |

The grammar reads a backslash inside a quote together with the character after it as one unit of the quote's body, and no unit starts with a backslash before a backslash, before the closing `\E` or at the end of the pattern. Outside a class the quote is then returned cut short and the rest is read as pattern text. Way around: write that backslash outside the quote, `\Qa\E\\` for `\Qa\\E`. The repair comes in the release that follows `1.1.116`, with `REGEX-0147`: a TREE CHANGE on the rows marked so, under both profiles, with each tree before and after in this contract; the refused rows become accepted; the last row becomes refused under the default profile and stays accepted under `relaxed`. A consumer that holds such a pattern today holds a tree that matches other text than PCRE2 does.

## Maintenance Update 2026-12-07 — RGX's reports `PGEN-RGX-0092`, `PGEN-RGX-0093` and `PGEN-RGX-0094` taken in; six ledger entries opened, `REGEX-0138` to `REGEX-0143` (`PGEN-REGEX-PCRE2-0071`; DOCUMENTS ONLY; release/contract/schema versions UNCHANGED)

RGX reported three defects the day before this update, against its pin, regex release `1.1.106` / contract `1.1.109` (RGX repository, `pgen-issues/`, report commit `a5e3d2a1`). Each reproducer was replayed here on the kept release probes and asked of the pinned `pcre2test` 10.47.

| RGX report | What is refused or misread | Ledger entry | State |
|---|---|---|---|
| `PGEN-RGX-0092` | a quoted run in a class nested in an extended class: `(?[[\Qa\E]])`, `(?[[\Q]\E]])`, `(?[[\Q-]\E]])` | `REGEX-0121` (released with `REGEX-0120`) | closed: refused by `1.1.108`, accepted from `1.1.109` on |
| `PGEN-RGX-0093` | a backslash before an underscore: `\_`, `[\_]`, `(?[\_])`, `(?[[\_]])` | `REGEX-0134` | closed: accepted from `1.1.115` on |
| `PGEN-RGX-0094`, the extended class | a blank after the hyphen of a range in a class nested in an extended class: `(?[[a- z]])` and its tab form | `REGEX-0138` | open: regex release `1.1.116` |
| `PGEN-RGX-0094`, the ordinary class | a blank in a class under the option `xx`: `(?xx)[a- z]` is refused; `(?xx)[a b]` returns a member PCRE2 does not read | `REGEX-0141` | open: the release after `1.1.116`, a tree change |

The split of `PGEN-RGX-0094` in two entries was agreed with RGX on 2026-12-07: its first part is the validator's alone and moves no tree; its second part needs the grammar to know which of `x` and `xx` is in force, and changes a tree.

**Found here while scoping the repair, 2026-12-07** (no downstream report; told to RGX by mail the same day): `REGEX-0139` (the validator reads a bracket or a parenthesis in a comment, a verb's name, a callout's string, and misreads a class that begins with `]`), `REGEX-0140` (the text of a `#` comment under `x` or `xx` is parsed as pattern text), `REGEX-0142` (the lookbehind check counts a possessive mark and a nested lookahead as unbounded), `REGEX-0143` (an unbounded lookbehind is seen in two of PCRE2's nine spellings). The section *Current PCRE2-conformance snapshot* above carries one paragraph per group with its reproducers and its way around; the released-parser bug ledger carries each row.

**The next releases, in this order.**
- Regex release `1.1.116` (released, `PGEN-REGEX-PCRE2-0072`; its section below is the record, and it settles one point this plan left open: under `relaxed` a pattern whose classes that profile's own reading refuses is read once more as the default profile reads it, so `relaxed` refuses nothing the default profile accepts): the validator alone (`REGEX-0138`, `REGEX-0139`, and `REGEX-0142` for the possessive mark and the nested lookaround). No tree moves. It refuses three families that PCRE2 refuses and `1.1.115` accepts: a range out of order to an escaped space in a class after `\(?`, the same range in a class nested in an extended class with a blank before the hyphen (both accepted since `1.1.115`; `relaxed` accepted the second in `1.1.114` too), and a scan-substring list that names a missing group in a pattern the walks miscounted (accepted by `1.1.114` too); the snapshot's paragraph gives the texts. Under `relaxed` the plan of `1.1.116`, measured on its prototype on 2026-12-07 (2,956 patterns), is this. The first is refused, as `1.1.114` refused it. The second stays ACCEPTED: `relaxed` reads an extended class as the free run of `1.1.108`, where a blank in a nested class is a member, and it has accepted a range out of order written with a blank before the hyphen, for every end, since `1.1.109` (`(?[[z - a]])`); the validator will read a nested class as the active profile's grammar reads it, which needs the profile at the validator's hook (it receives the pattern's bytes alone today). The third is refused under both profiles: the check that a scan-substring list names an existing group is made under both in every release (`(*scs:(1)a)`), and what moves is its count of groups, so an opt-out would keep a miscount. RGX, asked on 2026-12-07 about each of the three, had no objection to its refusal under both profiles (its public command already rejects the nested range); told the same day that `relaxed` keeps the second, it adds the profile controls to its publication checks.
- The release after it: `REGEX-0140` and `REGEX-0141`, the options `x` and `xx` applied by the grammar. A tree change, entered here with the tree before and after.
- `REGEX-0143` after RGX's review of the compatibility change; `REGEX-0136` (a class-range endpoint written as a letter escape, a tree change) in a release of its own.

**Publication.** Publication agreed with RGX by mail on 2026-12-07, on the director's instruction of that day ("please agree with RGX directly what is best"): one push after regex release `1.1.116` passes the full CI mirror. It publishes the repairs of `PGEN-RGX-0092`, `PGEN-RGX-0093`, the extended-class part of `PGEN-RGX-0094` (`REGEX-0138`), `REGEX-0139` and the two repaired parts of `REGEX-0142`. `REGEX-0140` and `REGEX-0141` follow in a later release whose publication is agreed when it lands; `REGEX-0143` waits for RGX's review of the compatibility change. RGX receives each local commit id with its release and contract version as it lands, and the pushed id at the end.

**A consumer request, recorded.** RGX (`COMPILE-PERF-0078.3`, mail of 2026-12-07) asks for a supported host call that returns the validated tree as a typed `serde_json::Value` with the limits and the structured diagnostics of the AST-dump call. None exists: `AstDumpPayload.dump_json` is a `String`, and `parse_full_regex()?.content.to_json_value()` runs before the compile-contract validation. Recorded as a consumer request: an additive entry beside `parse_grammar_profile_ast_dump_named_typed`. Owner: `ENGINE-UNIVERSAL-SERVICES.142`, opened with this update; it is engine-neutral (the call serves every grammar) and is scheduled after release `1.1.116`.

## Maintenance Update 2026-09-28 — ENGINE-UNIVERSAL-SERVICES.112 slice 3: the stable host profile spelling `regex_default` is now GRAMMAR-DECLARED (release 1.1.106 → 1.1.107, contract 1.1.109 → 1.1.110; AST-dump schema stays `1`; SURFACE-NEUTRAL)

- **What changed.** `grammars/regex.ebnf` declares `@profile_alias: { "regex_default": pcre2, "regex": pcre2 }` — both spellings the embedding API accepted in 1.x — so the generated parser carries the mapping (`GRAMMAR_PROFILE_ALIASES`, resolved case-insensitively inside `set_grammar_profile`). Since embedding API `2.0.0` a RESOLVED profile carries the grammar's canonical spelling: a typed outcome for this family reads `"profile": "pcre2"`, while the string-named outcomes still echo the requested spelling (`"regex_default"`). Until now `regex_default` was a spelling only the embedding API knew — typed in its `GrammarProfile` enum — and the parser was always run on its declared default `pcre2` with no profile requested. The spelling now resolves to that same default through the artifact itself, which is what lets the embedding API derive its profile universe from the registry instead of typing it (the `ENGINE-NEUTRALITY` doctrine, `ENGINE-UNIVERSAL-SERVICES.112`).
- **What did NOT change.** No rule, no verdict, no AST byte: the alias resolves to the profile every parse already ran under. The regex formal exhaustive closure umbrella, the equivalence and semantic-directive suites and the AST-shape contract were re-run on the regenerated parser (see the `ENGINE-UNIVERSAL-SERVICES.112` slice-3 record). Downstream (RGX): nothing to do; `regex_default` keeps working at every entry point and is now also accepted by the parser directly.

## Maintenance Update 2026-07-21 — PGEN-RGX-0090: the cold-clone bootstrap recipe REPAIRED (BUILD-FLOW ONLY; release/contract/schema versions UNCHANGED)

- Downstream report `PGEN-RGX-0090`: on a cold clone, `make -C rust
  regex_parser_bootstrap` could not complete — the seed step (JSON →
  `generated/ebnf.rs`) was REFUSED by the annotation-backend guard (the recipe
  predates the guard and passed no `--bootstrap-mode`), and the Makefile's
  `;`-chained seed compound swallowed the nonzero exit, so the recipe died
  later with a misleading `No rule to make target '../generated/ebnf.rs'`.
- FIXED (`PGEN-RGX-0090-0001`): the seed step now runs with `--bootstrap-mode`
  (the designed chicken-and-egg spelling — annotation parsing routes through
  the bootstrap surface ONLY for the seed; the produced artifacts were verified
  byte-identical to the canonical regen), the seed compound is fail-fast
  (`set -e` — any failing step aborts the recipe nonzero at the real error),
  and a stale-`generated/ebnf.rs` (older-pin) state is now diagnosed with an
  actionable reseed message instead of a wall of rustc errors. The manual
  decomposition below and the regex book's Build Recipe chapter carry the same
  correction. The binary itself always exited nonzero on the refusal — the
  swallow was recipe-level.

## Maintenance Update 2026-07-21 — PGEN-RGX-0091: the embedding-API version constants RE-SYNCED to this Contract Identity block + the version drift gate RE-SPECIFIED (METADATA-ONLY; release/contract/schema versions UNCHANGED)

- Downstream report `PGEN-RGX-0091` (ledger row `REGEX-0114`): at pin `960dddaa`,
  `parser_embedding_api_contract()` reported release `1.1.104` / contract `1.1.106`
  while this document's Contract Identity block declared `1.1.105` / `1.1.108` —
  the machine constants (and the `regex_parser_integration_contract_v1.json`
  mirror) had missed the 2026-07-20/21 PARSER-NEUTRALITY.1 + `PGEN-RGX-0078-0212`
  bumps, and the `PGEN-RGX-0086`-era drift gate (whose oracle was the max
  bug-ledger "Fixed in" cell) is blind to feature/maintenance bumps that carry no
  ledger row.
- FIXED (`PGEN-RGX-0091-0001`): all three machine surfaces synced to
  `1.1.105`/`1.1.108`; a NEW drift gate asserts constants == this document's
  Contract Identity block (the authoritative declaration, binding for EVERY bump
  class), and the 0086 gate is re-specified to the ledger-invariant relation
  (ledger "Fixed in" may never run AHEAD of the identity block).
- Downstream guidance: `parser_embedding_api_contract()` and this identity block
  now agree at every commit; verify the pin via either surface.

## Maintenance Update 2026-07-21 — PGEN-RGX-0078 REPORT CLOSURE + the regex book's AST reference RE-SYNCED to the typed-shape reality (DOCS + BENCH-ONLY; release/contract/schema versions UNCHANGED)

**What downstream consumers must do: nothing.** Two related updates shipped together for the `PGEN-RGX-0078` closure release:

- **The regex parser mdBook — the canonical AST reference — was audited example-by-example against the live parser and re-synced.** The typed-shape campaign (the `{type, kind, ...}` objects for escapes, groups, lookarounds, conditionals, modifiers, callouts, code blocks, comments, directives, extended classes, and the character class) is now precisely and uniformly documented: the per-rule chapters (`rules-groups`, `rules-modifiers`, `rules-misc`, `rules-atom`, `rules-escape`) and the worked examples no longer show any pre-typed-era raw shapes as current; the atom **identification table** (`rules-atom.md`) is a complete, live-verified signature table for every construct, and every documented example was verified byte-for-byte against the released parser's `--parse-dump-ast-pretty` output. RGX can rely on the book for exact consumer-side dispatch (`bare string ⇒ literal text; object ⇒ type + kind`). No parser change — the book was brought to the parser, not the reverse; wire format untouched (schema `1`).
- **The RGX-provided `PGEN-RGX-0078` iteration flow is now VENDORED and runnable inside PGEN** (per the bundle's own README): `rust/perf/` (C PCRE2 baselines + frozen 8-pattern corpus + driver) + `rust/examples/pgen_pcre2_compile_ratio.rs` (the canonical PGEN-parse-vs-PCRE2-compile ratio microbench) + the `make -C rust regex_pcre2_compile_perf_gate` target. Build-surface note: this adds a **dev-dependency** `pcre2 = "0.2"` (bench-only; production code unaffected; build hosts running the gate need system `libpcre2-8`). The `PGEN-RGX-0078` bug-ledger row records the closure adjudication and the gate's release-day numbers (see `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`).

Versions: release `1.1.105` / contract `1.1.108` / schema `1` all UNCHANGED (docs + bench tooling only).

## Maintenance Update 2026-07-21 — RGX-0078 SPEED CAMPAIGN CLOSED at the honest floor (PERFORMANCE-ONLY; SURFACE-NEUTRAL; release/contract/schema versions UNCHANGED)

**What downstream consumers must do: nothing.** The tracked speed campaign (`RGX-0078`) is closed; this entry re-baselines the contract's performance statement.

- **Final performance statement (2026-07-21):** on the full 2,189-cell external PCRE2 corpus, the parse-time geomean floor of record is **1,004.4 ns** (≈494× from the ≈496 µs campaign start), **confirmed raw sub-1 µs (991.7 ns)** by an independent closing sweep of the preserved floor probe (`preserved_probes/regex_perf_probe_carrier48_8d392176`); the corpus **maximum** observed parse is ≈356 µs; the 8-pattern bench geomean is ≈1.58 µs (≈314×). Measurement configuration = release fat-LTO with a mimalloc-class allocator (the `mimalloc_perf` feature is the standard closure-bench configuration; the library never imposes a global allocator on consumers).
- **The margined closure bar** (`(corpus geomean + 50 ns) ≤ 1 µs`) is recorded as **out of designed reach**: the campaign ends on a complete exhaustion record (every remaining ≥noise mechanism on the floor measured and closed/refused/priced; the final candidate road priced NO-GO on a pre-registered paper gate without a code change), not on an unexplored frontier.
- **Standing guarantees going forward:** the corpus-MAX **≤425,000 ns non-regression guardrail** and the strict same-session corpus-geomean ratchet apply to any future change that could affect parse time (**since release `1.1.108` the guardrail is read cell by cell on a corpus of 2,309 patterns, one of which is over the bound on every release, and a release's geomean move is held to a declared ceiling: see that release's section and leaf `RGX-0078.9`**); the correctness battery (differential-equivalence, certificate-coverage, PCRE2-compile-oracle, shape/duality gates) remains the hard gate — the campaign closed with **zero verdict flips across every accepted fix** (2,189/2,189 corpus verdict identity throughout).
- Versions: release `1.1.105` / contract `1.1.108` / schema `1` all UNCHANGED (the schema-versioning "pure performance optimizations" carve-out applies; no API or wire change).

## Maintenance Update 2026-07-21 — RESULT-CARRIER SLIMMING (`PGEN-RGX-0078-0212`): Rust-level `ParseNode` field types slimmed 72→48 B (Rust-embedding SURFACE-CHANGING; WIRE-FORMAT UNCHANGED byte-for-byte; Contract `1.1.108`; schema stays `1`) + an honest input-length bound

- The shared committed-result carrier was slimmed for the speed campaign
  (the ninth accepted fix of the `RGX-0078.5.j.4` ratchet program;
  corpus-geomean −2.36%, every timing band improved). Rust-embedding
  consumers that pattern-match `ParseNode`/`ParseContent` fields directly
  see three FIELD-TYPE changes:
  - `ParseNode.rule_name`: `&'static str` → **`&'static &'static str`**
    (deref once — `*node.rule_name` — to obtain the former value; equality
    against `&str` needs the explicit deref).
  - `ParseNode.span`: `std::ops::Range<usize>` → **`pgen::ast_pipeline::Span
    { start: u32, end: u32 }`** (`Copy`; `span.range()` returns the former
    `Range<usize>` view; `Debug` still prints `start..end`).
  - `ParseContent::Quantified(Vec<&ParseNode>, &'static str)` → the label is
    now **`&'static &'static str`** (same one-deref rule).
- **The JSON wire format is UNCHANGED, byte-for-byte** — machine-verified by
  the `-0212` wire oracle (44/44 base-vs-candidate typed-AST dumps
  byte-identical; identical reject sets) plus the standing AST-shape,
  duality, differential-equivalence, and PCRE2 compile-oracle gates. The
  AST-dump schema stays `1`: `rule_name` still serializes as the same
  string, `span` as the same `{"start", "end"}` integer object, `Quantified`
  as the same `[nodes, label]` encoding. JSON-consuming integrations (the
  recommended surface) need NO change.
- **New honest input bound:** the generated parse entries now REFUSE inputs
  longer than `u32::MAX` bytes (4 GiB) up front with an explicit
  `InvalidSyntax` error ("input exceeds the 4 GiB span bound of the
  generated parser") instead of implying unbounded support. Inputs at that
  scale were never practically parseable (the packrat memo alone is
  memory-infeasible); the bound is now stated and enforced rather than
  silent. This applies to every PGEN generated parser, not regex alone.

## Maintenance Update 2026-07-20 — PARSER-NEUTRALITY.1: the opt-in `parse_regex_typed()` typed entry points are REMOVED with the parser-hook mechanism (Rust-embedding SURFACE-CHANGING; WIRE-FORMAT UNCHANGED; Release `1.1.105` / Contract `1.1.107`; schema stays `1`)

- By direct director ruling (2026-07-20, recorded in
  `docs/decisions/feedback_no_parser_hooks_full_neutrality.md`), the AST
  pipeline carries **no per-parser extension mechanism**: the
  `--enable-parser-hooks` regeneration mode, the `ParserHooks`/
  `ParserHookRegistry` surface, and the per-rule `parse_<rule>_typed`
  entry points that mode emitted (including `parse_regex_typed()`) are
  removed. The default emit is now the ONLY emit, identical in kind for
  every PGEN parser family.
- **Action for downstream (RGX): none expected.** The typed entry was
  opt-in (never present in the default `make regex_parser` build) and its
  output is byte-identical to
  `parse_full_regex()?.content.to_json_value()` — call that instead if you
  had adopted the opt-in mode. JSON snapshots written against the typed
  entry stay valid (same value, byte-for-byte).
- The wire format, the AST envelope, `parse_full_regex()` /
  `parse_regex()` / `parse_regex_default_ast_dump_named()`, `ParseNode`,
  `ParseContent`, error shapes, verdicts, and the AST-dump schema (`1`)
  are all UNCHANGED. Typed-output stability remains proven by the
  differential-equivalence (interpreter↔generated, all parsers), AST
  shape-contract, duality, and PCRE2 compile-oracle gates; the former
  `regex_typed_differential_gate` (which existed to compare the hook path
  against the reference path) is retired with the hook path itself.
- Performance floors are unaffected: the typed methods were dead code on
  the measured parse path, and the landing proof is empirical — the
  hook-free rebuild reproduces the accepted floors inside the observed
  noise span (bench floor-validation +1.21%, full 2,189-cell corpus sweep
  +1.61% with ZERO verdict flips and MAX under the settled bound). The
  accepted campaign floor (corpus geomean 1,153.5 ns) is unchanged.

## Maintenance Update 2026-07-17 — REGEX-PCRE2-FIDELITY.DOCSYNC.1: the CURRENT PCRE2-conformance snapshot (DOCS-ONLY; release/contract/schema versions UNCHANGED)

- The `regex_pcre2_compile_oracle_gate` (`pcre2test` 10.47, frozen 2309-cell corpus) asserts **exact** case counts, holds the match/divergence split to the measured values as a ratchet (a gain passes, a loss stops the gate), and since 2026-11-22 holds the mismatches **case by case** against `rust/test_data/grammar_quality/regex_pcre2_compile_oracle_divergences_v0.tsv`: a mismatch the table does not list stops the gate, and so does a row whose divergence was closed, which leaves in the commit that closed it. Per-release Highlights below cite different (era-accurate) tuples. The cells are the patterns of `testdata/testinput2` read as `pcre2test` reads them (2,311), less the 2 that are not UTF-8. **Each cell asks PCRE2's verdict on the pattern text under PCRE2's default options**, the syntax the default profile reads: the expected output's verdict where the pattern has no modifier (694 cells) or reads the same without its modifiers (1,459), and the verdict of the adopted record `regex_corpus_bundle/manifests/pcre2_default_option_verdicts.tsv` where it does not (156). The record is the pinned release's own measurement: it was adopted under a `pcre2test` 10.47 built from the release's source, which reproduces the expected output on all 2,311 patterns under their own modifiers; the host's `pcre2test` 10.48 gives the same 156 rows (`PGEN-REGEX-PCRE2-0056`). The gate measures the record again wherever such a tool is installed.
- **The number of a group (ledger `REGEX-0125` and `REGEX-0163`, `Released` in `1.1.119`).** PCRE2 does not number every capturing parenthesis: the alternatives of a branch reset share their numbers, and a plain parenthesis under the option `n` has none. The parser counts as PCRE2 does now, in two places. It chooses between a reference and an octal escape for a two-digit `\N`: `(?n)(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)\10` carries `{"type":"escape","kind":"octal","digits":"10"}`, where every release before `1.1.119` returned `{"type":"backreference","kind":"numeric","index":10}`, under both profiles. And the default profile refuses a reference to a number that no group has: `(?|(a)|(b))\2`, `(?n)(a)\1`, `(?+1)`. **The tree still writes a plain group under `n` as `capturing_group`, as the pattern does, with no number on any group: a consumer that numbers groups applies the two rules itself.** One form stays accepted where PCRE2 refuses it, the recursion test `(?(R1)a)` of a missing group.
- **A wrong tree of the releases to `1.1.120` (ledger `REGEX-0133`, `Released` in `1.1.121`; what follows describes the older releases).** PCRE2 reads `(?(R)…)` and `(?(R` digits `)…)` as a recursion test only when no group of the pattern is named so: "if there is a capture group with a matching name, the condition tests for its being set … instead of testing for recursion" (`pcre2pattern`, *Checking for pattern recursion*). This parser returns the recursion value whatever the groups are named, under both profiles and in every release: `(?<R>b)(?(R)a)` carries `"condition":{"kind":"recursion","group":[]}` where PCRE2 tests that group 1 is set, and `(?<R1>b)(?(R1)a)` carries `{"kind":"recursion","group":1}` where PCRE2 does the same. The group may stand after the condition. The pattern is accepted either way and no other node moves. **Until the fix, a consumer that compiles the tree can tell the case by its own table of names:** a `recursion` value written `R` or `R` with digits, in a pattern that has a group of that very name, is PCRE2's test of that group. The fix needs the engine to choose a node by a fact written later in the text (`ENGINE-UNIVERSAL-SERVICES.139`); it will be a TREE change, entered here with the tree before and after.
- **A second wrong tree of the releases to `1.1.120` (ledger `REGEX-0136`, `Released` in `1.1.121`; what follows describes the older releases).** A class-range endpoint written as one of the letter escapes `\a \b \e \f \n \r \t` carries the bare letter: `[\t-z]` returns `{"type":"class_range","start":"t","end":"z"}`, the very tree of `[t-z]`, where PCRE2 compiles a range from the tab character. Both profiles; measured on release `1.1.114`. The pattern is accepted and its verdict is right. Outside a range the same escape is a typed object (`[\t]` returns `{"type":"escape","kind":"shorthand","char":"t"}`), and a hex endpoint is a typed object too. **Nothing in the tree tells the two apart. Until the fix, a consumer that compiles ranges must not trust a one-letter endpoint `a`, `b`, `e`, `f`, `n`, `r` or `t` of a pattern whose text holds a backslash before that letter in a class; a pattern's author can write the endpoint in hex (`[\x09-\x0d]`).** The fix is a TREE change (the endpoint becomes the typed object the member form returns); it ships in its own release right after `1.1.115`, entered here with the tree before and after.
- **The seven other spellings of a lookbehind (ledger `REGEX-0143`, `Released` in `1.1.118`).** Until `1.1.117` an unbounded quantifier in a lookbehind was refused in the spellings `(?<=` and `(?<!` only. The default profile now refuses it, as PCRE2 does (error 125), in `(*plb:a*)b`, `(*nlb:a+)b`, `(*positive_lookbehind:a*)b`, `(*negative_lookbehind:a{2,})b`, `(*naplb:a*)b`, `(*non_atomic_positive_lookbehind:a+)b`, `(?<*a*)b`, and in the conditional's assertion, `(?(*plb:a*)b)`. The bounded forms stay accepted: `(*plb:a{1,3})b`, `(?<*a{1,3})b`. A `DEFINE` group in the length of one is skipped as PCRE2 skips it: `(*plb:(?(DEFINE)(?<=a*))b)c` is accepted, under both profiles. **`relaxed` keeps every form it accepted.** Still accepted where PCRE2 refuses, in a lookbehind of any spelling: `\X` and a call of a group without a bound, `(?<=\X)b`, `(?<=(?1)a)(b*)`, rows of the oracle's class *lookbehind length*.
- **A number that does not fit became 0 until `1.1.120` (ledger `REGEX-0172`, `Released` in `1.1.121`; what follows describes the older releases).** `\19999999999999999999` is valid, an octal escape and digits, and returns a back reference with `index: 0`; `(a)\99999999999999999999` is accepted with the same node, where PCRE2 refuses it (error 161). A `VERSION` condition takes any number, `(?(VERSION>=1001)a)`, where PCRE2 stops at 1000 (error 179). In every release read, `1.1.113` to `1.1.120`. Way around: treat `index: 0` in a numeric back reference as an error.
- **An acceptance of invalid patterns by the releases to `1.1.120` (ledger `REGEX-0166`, `Released` in `1.1.121`; what follows describes the older releases).** Two names are not read as names: `true` and `false`, in any case. `(?<true>a)(?<true>b)` is accepted where PCRE2 refuses a second group of a name (error 143), and `(?<true>a)\k<TRUE>` is accepted where no group has that name (error 115). Every other name is judged as PCRE2 judges it. Way around: do not give a group one of these two names. The repair is the engine's (`ENGINE-UNIVERSAL-SERVICES.150` and `.151`).
- **The capture list of a scan-substring group (ledgers `REGEX-0153` and `REGEX-0164`, `Released` in `1.1.119`).** Under the default profile the grammar judges the list, with the options in force and with the number PCRE2 gives a group, and no check runs after the parse. `(?x)(*scs:(+1)a) # (x)` is refused, because the parenthesis stands in a `#` comment; `(?|(a)(b)|(*scs:(+1)x))` is accepted, because each alternative of a branch reset starts again from the same number. `relaxed` keeps the older count of every parenthesis written: it accepts the first.
- **A lookbehind inside a `DEFINE` group inside a lookbehind (ledger `REGEX-0154`, `Released` in `1.1.117`).** PCRE2 skips a `DEFINE` group that stands in the length of a lookbehind, whole, and does not judge a lookbehind written inside it: `pcre2test` 10.47 compiles `(?<=(?(DEFINE)(?<=a*))b)c`, `(?<=(?(DEFINE)(?<n>(?<=a*)))b)c(?&n)`, `(?<=(?(DEFINE)(?=(?<=a*)))b)c`, `(?<=(?(DEFINE)(?(DEFINE)(?<=a*)))b)c` and `(?<!(?(DEFINE)(?<!a+))b)c`. Releases `1.1.113` to `1.1.115` accepted them, release `1.1.116` refused them under both profiles and its section did not say so, and release `1.1.117` accepts them again under both profiles. Where the group is read as anywhere else, the inner lookbehind is judged and refused, as PCRE2 refuses it with its error 125: outside a lookbehind, `(?(DEFINE)(?<=a*))b`; in a lookahead inside the lookbehind, `(?<=(?=(?(DEFINE)(?<=a*)))b)c`; and after the group has closed, `(?<=(?(DEFINE)(?<=a+))b+)c`. **A decision of 2026-12-08 is withdrawn here.** The ledger then kept the refusal of `1.1.116` as a decided divergence from the tool, on the ground that PCRE2's manual asks every lookbehind for a known maximum length and that PCRE2's own tracker holds the skip as a defect (its issue 1072). RGX answered that it calls the default profile, that its pin accepts these patterns as PCRE2 10.48 compiles them, and that a refusal would change its public verdicts. The default profile's rule is PCRE2's verdict, and a refusal that no release note announced is not a divergence a consumer agreed to: the patterns are accepted. What a consumer must know: PCRE2 gives such an inner lookbehind no length, and its maintainers call that a defect. The day a pinned PCRE2 refuses these patterns the default profile follows, in a release whose section says so and with `relaxed` as the opt-out.
- **`relaxed` includes the default profile (ledger `REGEX-0157`, `Released` in `1.1.118`).** The grammar states it, `@profile_includes: { relaxed: pcre2 }`, and the engine keeps it: a text that the `relaxed` reading refuses is read once more, whole, as the default profile reads it. `[\N{U+41}-Z]`, `[\N{U+61}-z]` and `[\c_-A]`, which `1.1.117` refused under `relaxed`, are accepted there with the default profile's tree. A text that `relaxed` accepted keeps its tree. A text that each profile refuses for another part, `[\N{U+41}-A][\N{U+7F}-~]`, stays refused; PCRE2 refuses it too. A refused text costs two parses under `relaxed`. The parser registry and the embedding API read twice; code that constructs the generated parser itself calls `pgen::ast_pipeline::read_with_profile_inclusion`.
- **The value of `\cX` as the end of a class range (ledger `REGEX-0158`, `Released` in `1.1.118`).** The engine's decoder returns PCRE2's value, the upper-case form of a letter with bit 6 inverted, for every printable character of ASCII; until `1.1.117` it was wrong for 37 printable characters that are no letters. Accepted now under both profiles, as PCRE2 compiles them: `[a-\c?]`, `[\x20-\c?]`, `[ -\c0]`, `[\x21-\c;]`, `[\c{-\c0]`. Refused now under the default profile (error 108): `[\c?-\x20]`, `[\c0-\x20]`, `[\c;-z]`, `[\c0-\c{]`. `relaxed` keeps each of these. The tree holds the escape as written, as before: a consumer that decodes it applies PCRE2's rule.
- The current real tuple (cells / oracle **matches** / **false-accepts** / **false-rejects**; mismatches = false-accepts + false-rejects) is **`2309/2308/1/0`** at release `1.1.121` / contract `1.1.124`; the release moved it by 23 cells, which closed. Evolution: `2189/1858/285/46` → `2189/1867/274/48` → `2189/1871/270/48` → `2189/1879/262/48` (the `REGEX-0098` named-reference acceptance fix) → `2256/2053/153/50` (`ROUTED-IN-5` part 1) → `2309/2143/162/4` (part 2) → `2309/2147/161/1` (part 3, release `1.1.108`) → `2309/2170/139/0` (part 3, release `1.1.109`) → `2309/2173/136/0` (part 3, release `1.1.110`) → `2309/2196/113/0` (part 3, release `1.1.111`) → `2309/2217/92/0` (part 3, release `1.1.112`; release `1.1.113` did not move it) → `2309/2254/55/0` (part 3, release `1.1.114`; releases `1.1.115` and `1.1.116` did not move it) → `2309/2253/56/0` (part 3, release `1.1.117`) → `2309/2277/32/0` (part 3, release `1.1.118`) → `2309/2285/24/0` (part 3, release `1.1.119`; release `1.1.120` did not move it) → `2309/2308/1/0` (`ROUTED-IN-7`, release `1.1.121`). Parts 1 and 2 moved no verdict of the parser: they corrected the oracle's reader and its question, and one probe build of release `1.1.107` reads all three of those tuples, each on its oracle. Part 1, the reader: the old one took a pattern only on a line that begins with `/` and closes on that line (2,239 of the 2,311), and took any `Failed:` line before the next such line for a compile error, where a negative code or a failure `in replacement` is a later stage's (110 patterns, which compiled). Part 2, the question: a cell held PCRE2's verdict under the pattern's own modifiers, and 1,617 patterns carry some; each is asked under PCRE2's default options now. Release `1.1.108` is the first step of the parser itself: four cells closed (three false-rejects, one false-accept; the release's section below). Release `1.1.109` closed 23 more: 22 false-accepts of the extended class `(?[…])` and the last false-reject. Release `1.1.110` closed the three left of that class, PCRE2's limit of 15 nested levels. Release `1.1.111` closed 23: the syntax of a group number (a signed zero, zero where it names no group, six significant digits or more: 8), a name in a condition that no group has (4), and a `\g` that is no reference (11). Release `1.1.112` closed 21: the escapes PCRE2 refuses (19) and a `-` after `(?^` (2). Release `1.1.114` closed 37: two groups of one name. Release `1.1.117` closed none and OPENED one, line 4615, `(?<=\bABQ(3(?+7)))`: a relative call in a lookbehind to a group that does not exist, which earlier releases refused for a wrong reason (the sign read as a quantifier, ledger `REGEX-0142`) and which now reads as the absolute call of line 4613 always has, accepted until references are counted. Field semantics are fixed by the tracked baseline (`rust/test_data/grammar_quality/regex_pcre2_compile_oracle_lightweight_v0.env`, v21).
- There is **no false-reject** left: PGEN accepts every pattern of the oracle that PCRE2 compiles under default options. One pattern is left that PGEN accepts and PCRE2 refuses, line 389: it holds an embedded code block `(?{…})`, a feature this grammar publishes and PCRE2 does not have. Its row in `rust/test_data/grammar_quality/regex_pcre2_compile_oracle_divergences_v0.tsv` is the only `decided_divergence`; no row is a `defect` any more. These are the patterns of PCRE2's own error test: the differences known outside it are the open entries of the released-parser bug ledger. **Each narrowing keeps an opt-out**: the `relaxed` profile still accepts what the default profile newly refuses, and `rust/test_data/grammar_quality/regex_pcre2_relaxed_optouts_v0.tsv` lists those cells (161 today: 23 of release `1.1.121`, 8 of `1.1.119`, 24 of `1.1.118`, and before them 107, one of which release `1.1.121` took back, a group number of twenty digits that `relaxed` had read as 0: one of release `1.1.108`, 22 of `1.1.109`, 3 of `1.1.110`, 23 of `1.1.111`, 21 of `1.1.112`, 37 of `1.1.114`). The gate holds, on every run, that `relaxed` refuses nothing the default profile accepts and that it accepts every listed cell.
- Per-release **Highlights** sections in this contract are historical records: each cites the tuple at its own era. Only THIS section is maintained as the current snapshot.

## Maintenance Update 2026-07-18 — RGX-0078.5.i.14 `-0118`: THIN-MEMO SPINE MACHINERY — cold-parse floor ≈5.05µs → ≈4.40µs (≈113×); new transitive `smallvec` dep (WIRE-FORMAT UNCHANGED)

**What this is.** A performance-only engine/codegen change with **zero wire-format change** — no contract bump, no release bump, AST-dump schema unchanged; the emitted typed-AST JSON is proven **byte-identical** by the all-11 differential-equivalence gate. Three internal machinery elisions on the fused cascade's recursion-guard cycle scan, the memo/tape pre-sizing, and the thin-memo segment storage lowered the mimalloc cold-parse geomean floor from ≈5.05µs to **≈4.40µs (≈113×** from the 496µs origin), measured −12.0% on the fat-LTO alternated 15×2000 land gate.

**Embedder note (dependency).** The generated parser's thin memo now uses `smallvec` for inline-small segment storage. `smallvec` is a **transitive dependency of the `pgen` crate** (the same class as `rustc-hash`), so embedders consuming the parser through the stable `pgen::embedding_api` surface get it automatically — **no consumer-facing action and no integration-contract change**. Only a bespoke standalone-compile of a generated parser outside `pgen` (e.g. the internal compile-and-run harness) needs `smallvec` listed directly; the canonical embedding path does not.

## Maintenance Update 2026-07-16 — RGX-0078.5.i.7 `-0105`: COMMITTED-VALUE REPRESENTATION — the typed carrier is now `ParseContent::Shaped(PgenValue)` (WIRE-FORMAT UNCHANGED; Rust-embedding note; parse −32%)

**What this is.** A Rust-embedding-level representation change with **zero wire-format change** — no contract bump, no
release bump, AST-dump schema stays `1`. Annotated rules now carry their typed shape as the arena-`Copy`
`ParseContent::Shaped(PgenValue)` instead of an eagerly-built `ParseContent::Json(serde_json::Value)`. The serialized
typed-AST JSON is **byte-identical** (`Shaped` serializes under the same `"Json"` wire tag through a `Serialize` mirror
of `serde_json::Value`'s formatter; proven by a byte-identity oracle suite, the all-grammar differential-equivalence
gate, a 16/16 dump tripwire vs the prior vintage, and the typed-hook differential gate).

**Action for downstream (RGX).**
- Consumers of the serialized typed-AST JSON (the normal path, incl. `parse_node_to_json`/AST dumps): **no action** —
  not one byte changes.
- Native-Rust embedders matching `ParseContent::Json(value)` directly: match `ParseContent::Shaped(value)` (a `Copy`
  `PgenValue` mirroring the six JSON value types; objects key-sorted like `serde_json::Map`), or call
  `content.to_json_value()` at your boundary to obtain the same owned `serde_json::Value` as before.
- Motivation: the eager serde construction (`BTreeMap` nodes, cloned template keys, double deep-clones) was the
  profile-dominant committed-value compute; removing it measured **−32.0%** on the standard closure bench
  (fat-LTO alternated 5×2000 geomean-of-mins, mimalloc; cold-parse floor ≈8.90µs → **≈6.11µs**, ≈81× vs the 496µs
  campaign origin). See the regex book's "The Json Carrier" chapter for the full embedder note.

## Maintenance Update 2026-07-16 — RGX-0078.5.i.7 `-0097`: RECOMMENDED ALLOCATOR — use a mimalloc-class global allocator (PERFORMANCE-ONLY; SURFACE-NEUTRAL; release/contract/schema versions UNCHANGED)

**What this is.** A performance RECOMMENDATION to embedders, not a surface change. The regex parser's cold-parse
cost is allocator-bound: a value/alloc-elimination micro-probe (a never-free bump `#[global_allocator]` swapped into
the perf bench) shows that eliminating `malloc`/`free` cost buys **−40.0%** of the min-metric parse time (the parse
builds and drops many short-lived value nodes). On macOS the default `libsystem_malloc` + its `_xzm_free` dominate
that cost.

**The recommendation.** PGEN is a library and DELIBERATELY does not set a `#[global_allocator]` — that remains the
embedder's decision. Embedders that care about regex cold-parse throughput (RGX in particular) SHOULD set a
mimalloc-class global allocator in their final binary:

```rust
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;
```

**Measured effect.** With mimalloc as the global allocator, regex cold-parse geomean is **−29.2%** vs system malloc
(fat-LTO, alternated 5×2000 geomean-of-mins, deterministic across rounds, every pattern in the 8-pattern bench
faster) — capturing 73% of the never-free-arena ceiling from a one-line swap. This is **correctness-neutral by
construction**: an allocator cannot change program semantics for a program with no allocation-address dependence, so
the accepted language, verdicts, error codes, and the runtime AST are bit-for-bit unchanged. **Nothing re-pins**:
parser release / contract / AST-dump schema unchanged. The campaign now tracks the regex closure metric with a
mimalloc-class allocator (the recommended production configuration) as its baseline. Live steering:
`docs/tasks/RGX-0078.md` (leaf `.5.i.7`, slice `-0097`).

## Maintenance Update 2026-07-13 — RGX-0078 SPEED CAMPAIGN status (PERFORMANCE-ONLY; SURFACE-NEUTRAL; release/contract/schema versions UNCHANGED)

**What this is.** A performance status note, not a surface change. The `RGX-0078` speed campaign has landed six
parser-agnostic engine/codegen levers (rollback scope-restoration guard, fat-LTO build profile, FxHash directive
lookups, first-set predictive dispatch, per-parse node arena, per-process construction cache): regex parse cost is
now a geomean of **≈57µs per pattern** on the 8-pattern bench corpus, down **8.76×** from ≈496µs at activation
(2026-07-11). Every lever landed under the hard byte-identical constraint — accepted language, verdicts, error
codes, and the runtime AST are bit-for-bit unchanged, proven per lever by the differential-equivalence gate
(seeds 0/7/42), regex certificate-coverage (`UNKNOWN=0 fully_certified=true`), and the PCRE2 compile-oracle gate.
Therefore **nothing downstream re-pins**: parser release stays `1.1.104`, contract `1.1.106`, AST-dump schema
unchanged (the schema-versioning "pure performance optimizations" carve-out applies).

**Consumer guidance.** Parse cost is per pattern compile; workloads that re-compile recurring patterns should
cache `pattern → AST` consumer-side (the AST is a plain value, safe to clone/reuse). A PGEN-side persistent parse
cache is on the campaign roadmap (`RGX-0078.7`). Campaign methodology + scoreboard: the top-level book chapter
*Inside parser performance* (`docs/book/src/inside-parser-performance.md`); live steering: `docs/tasks/RGX-0078.md`.

## Maintenance Update 2026-07-11 — REGEX-PCRE2-FIDELITY.4.7.a: the NAMED scan-substring reference check moved from the host validator INTO the grammar (IMPLEMENTATION-ONLY; SURFACE-NEUTRAL; release/contract versions UNCHANGED)

**What this is.** A behavior-neutral validator→grammar migration of the NAMED half of the scan-substring capture-reference check. The `.3.17` note above said the scs inventory check "cannot move into the grammar as a parse-time gate" and must "stay in the post-parse compile contract" — that was true **until** the `FINAL-PHASE-PREDICATE` whole-input deferred-obligation primitive was built (`FPP.1`/`.2`) and first consumed by `.4.11`. `.4.7.a` is its **second consumer**: a NAMED reference `(*scs:(<name>))` / `(*scs:('name')` is now checked by a `has_fact(regex_defined_capture_name, $name) phase: final` gate on `scs_capture_name` (in `grammars/regex.ebnf`) against the whole-pattern capture-name inventory — so a legal FORWARD reference still ACCEPTs and an undefined name REJECTs, exactly as before. The host validator's NAMED branch (and its `CaptureInventory.names`) is DELETED. The NUMERIC half (`(*scs:(N))`) stays in the compile contract pending `.4.7.b` (absolute + `-N`) / `.4.7.c` (`+N`, which needs a new forward/suffix-count primitive).

**Versions UNCHANGED — no re-pin required.** Parser release, contract, and AST-dump schema all stay put. Surface-neutral for the stable host surface:

| What downstream consumes | Before | After |
|---|---|---|
| Accepted language (what parses / what rejects) | (baseline) | **identical** — undefined named scs references still reject, forward/backward defined references still accept (`pcre2test` 10.47 oracle 8/8); the NUMERIC scs check is unchanged |
| AST shape | (baseline) | **byte-identical** (`--parse-dump-ast-pretty` 4/4 over named/mixed scs forms; the `scan_substring_group.captures` raw carrier is unchanged — `scs_capture_name` reshaped `-> { name: $1 }` internally but `scs_capture_name_ref` re-extracts `$2.name`) |
| Rejection error **code** for an undefined named scs reference | `E_PARSE_FAILURE` | unchanged — now emitted by the grammar's `phase: final` gate rather than the validator (the message text differs, but downstream matches on the **code**, not the message) |

## Maintenance Update 2026-07-08 — REGEX-PCRE2-FIDELITY.3.17: scan-substring capture-list GENERATION is now store-aware (IMPLEMENTATION-ONLY; SURFACE-NEUTRAL; release/contract versions UNCHANGED)

**What this is.** A PGEN-initiated stimuli-generation soundness fix (`STIMULI-SIGNOFF.13.4` + `REGEX-PCRE2-FIDELITY.3.17`), **not** a downstream-reported bug. PCRE2 validates a scan-substring capture list (`(*scs:('name'))` / `(*scs:(2))`) against the **full-pattern** capture inventory and accepts FORWARD references (`(*scs:('a'))(?<a>x)` compiles; `pcre2test` 10.47) — so this check cannot move into the grammar as a parse-time gate and **stays in the post-parse compile contract, unchanged**. What changed is generation: the stimuli generator was inventory-blind (54 of 57 generated scs groups were contract-rejected — invented capture names, out-of-range indices) and now draws scs names from already-generated capture names and scs indices from `1..=`(captures generated so far), via new generation-side store directives declared in `grammars/regex.ebnf` (`@gen_emit_fact` / `@gen_predicate` — stimuli-steering only, never serialized into the parser artifact). Structurally the scs list items are dedicated shape-transparent wrapper rules (`returned_capture_group = scs_capture_number | scs_capture_name_ref`, plus the `capture_name` carrier inside the three named-group open markers).

**Versions UNCHANGED — no re-pin required.** Parser release stays `1.1.84`, contract stays `1.1.86`, AST-dump schema stays `1`. Surface-neutral for the stable host surface:

| What downstream consumes | Before | After |
|---|---|---|
| Accepted language (what parses / what rejects) | (baseline) | **identical** — `pcre2test` 10.47 compile oracle byte-identical (1857 matches / 46 false-rejects / 292 false-accepts); the scs inventory check still rejects unknown/unavailable references with the same contract messages |
| AST shape | (baseline) | **byte-identical** (21/21 dump comparison over named groups, scs numeric/named/relative/forward forms, backreferences, conditionals; the `scan_substring_group.captures` raw carrier is unchanged) |
| Rejection error **code** / **message** for invalid scs references | `E_PARSE_FAILURE` + the contract messages | unchanged (the parse-side check stays in the compile contract until the capstone finds a two-pass shape) |

## Maintenance Update 2026-07-08 — REGEX-PCRE2-FIDELITY.3.16: the numeric-callout [0, 255] bound migrated from the host validator INTO the grammar (IMPLEMENTATION-ONLY; SURFACE-NEUTRAL; release/contract versions UNCHANGED)

**What this is.** A PGEN-initiated EBNF-single-source-of-truth migration (`PGEN-REGEX-PCRE2-0014`), **not** a downstream-reported bug. PCRE2 rejects a numeric callout whose **value** exceeds 255 (compile error 138) while accepting arbitrary leading zeros (`(?C0255)` / `(?C000000000255)` compile; `pcre2test` 10.47). That bound previously lived in the out-of-band host validator (`regex_compile_validation::find_invalid_numeric_callout`), invisible to the stimuli generator — which emitted out-of-range callouts the parser then rejected (a generator⟷parser duality break: 5 parser-rejected per 60 generated callout samples at seed 0). The bound is now encoded **structurally inside `grammars/regex.ebnf`**: `callout_arg`'s numeric branch is a dedicated `callout_number` rule (leading zeros plus an optional nonzero-led core ≤ 255), so an out-of-range digit run has no fully-consuming parse and generation is in-range **by construction** (duality probe 5/60 → 0/60). The validator check was deleted (5th compile-contract migration).

**Versions UNCHANGED — no re-pin required.** Parser release stays `1.1.84`, contract stays `1.1.86`, AST-dump schema stays `1`. Surface-neutral for the stable host surface:

| What downstream consumes | Before | After |
|---|---|---|
| Accepted language (what parses / what rejects) | (baseline) | **identical** — `pcre2test` 10.47 compile oracle byte-identical (1857 matches / 46 false-rejects / 292 false-accepts); 31-cell callout matrix oracle-exact in BOTH profiles, incl. the condition-callout site `(?(?C255)(?=y)x\|z)` |
| AST shape for accepted callouts | (baseline) | **byte-identical** (19/19 dump comparison) — `callout_number` carries the same `@transform`-span typed int the former `digits` branch produced (`(?C0255)` → `"arg": 255`) |
| Rejection error **code** for out-of-range callouts | `E_PARSE_FAILURE` | `E_PARSE_FAILURE` (unchanged) |
| Rejection error **message** | `numeric callout argument exceeds PCRE2 compile limit 255` | a standard grammar parse error (`Parser did not consume full input …`) — **match on the code, not the text** |

## Maintenance Update 2026-07-07 — DEFAULT-PROFILE.2: the "unspecified profile = strict `pcre2`" default is now GRAMMAR-DECLARED (`@default_profile: pcre2` in `grammars/regex.ebnf`) (IMPLEMENTATION-ONLY; SURFACE-NEUTRAL; release/contract versions UNCHANGED)

**What this is.** A PGEN-initiated doctrine change (EBNF-single-source-of-truth), **not** a downstream-reported bug. The PCRE2-faithful default — an unspecified/empty requested profile resolves to the strict `pcre2` profile, with `relaxed` the explicit opt-out — was previously hard-coded as `== "regex"` name literals inside the engine (parse registry, generation-side profile filter, embedding API). It is now declared in the grammar itself via the grammar-level `@default_profile: pcre2` directive, and the generated parser **carries its own default**: it embeds a `DEFAULT_GRAMMAR_PROFILE` constant, its constructor starts on it, and `set_grammar_profile(None)` *restores* it (never a permissive unset state).

**What downstream consumers must do: nothing.** Default-mode accept/reject is unchanged (certificate coverage `198/198`, `fully_certified`, deterministic seeds 0/7/42; broader-corpus and differential-equivalence gates byte-identical), AST shapes unchanged, error codes unchanged, all versions UNCHANGED. The embedding API's `regex_default` path is byte-equivalent — its former explicit profile-set calls were removed because the artifact now owns the default.

## Maintenance Update 2026-06-08 — REGEX-SELF-HOSTING (`.1`–`.6a`): the regex parser is now self-hosting; it no longer uses or links Rust's `regex` crate (IMPLEMENTATION-ONLY; SURFACE-NEUTRAL; release/contract versions UNCHANGED)

**What this is.** A PGEN-initiated architecture change (director directive 2026-06-07/08; `PGEN-REGEX-SELF-HOST-0001..0015`), **not** a downstream-reported bug. `grammars/regex.ebnf` was converted to use ONLY native EBNF terminals — no `/.../` regex literals — built on four parser-agnostic primitives added for this: `builtin_any_char`/`builtin_ascii_char` (native single-char / single-ASCII-char matchers), `$text`/`$0` (a rule's matched span as one string Terminal; Perl5 convention), and `@transform`-applied-to-the-matched-span. Consequently the generated `regex_parser.rs` contains **zero `match_regex` calls and zero `regex::Regex` references** — it does not use or even link Rust's `regex` crate.

**What downstream consumers must do: nothing.** This is purely an implementation property. The **accepted language is unchanged** (every conversion step was verified BYTE-IDENTICAL against the `pcre2test` oracle — same accept/reject set), the **runtime AST shape is unchanged** (locked by the regex AST shape-contract), the **error codes are unchanged**, and **all contract/release/schema versions are UNCHANGED** (surface-neutral). The note is recorded for integrators who care that the embedded regex parser carries no Rust-regex-engine dependency (binary size, no `regex`-crate version coupling).

**Scope.** Only the regex parser is held to the no-regex-engine bar. Every OTHER PGEN parser (systemverilog, vhdl, rtl_*, the preprocessor, the annotation grammars, …) is free to use Rust's `regex` engine and continues to — the `match_regex` helper + `use regex::Regex` import are emitted per-grammar (only a `/.../`-free grammar elides them). A guard (`scripts/check_regex_self_hosting.sh`, wired into pre-commit + CI) enforces the regex parser stays `/.../`-free and regex-crate-free.

## Maintenance Update 2026-06-07 — REGEX-PCRE2-FIDELITY.3.1: `\u \U \F \l \L \i` rejection migrated from the host validator INTO the grammar; new `relaxed` profile (SURFACE-NEUTRAL; release/contract versions UNCHANGED)

**What this is.** A PGEN-initiated PCRE2-fidelity refactor (director directive 2026-06-07; `PGEN-REGEX-PCRE2-0007`), **not** a downstream-reported bug. The six PCRE2-unsupported escape letters — `\i \F \l \L \u \U` (and the braced `\u{…}` form) — were previously rejected by an **out-of-band host-side validator** (`regex_compile_validation::find_invalid_escape_i`), which was invisible to the stimuli generator. That rejection is now expressed **inside `grammars/regex.ebnf`** (the EBNF is the single source of truth — `[[project_ebnf_is_single_source_of_truth]]`), via strict/relaxed variants of the three escape catch-alls (`simple_escape`, `class_simple_escape`, `class_range_literal_escape_letter`) plus a profile-gated `unicode_escape`; the validator's `\u`-family sub-check was deleted.

**Versions UNCHANGED — no re-pin required.** Parser release stays `1.1.81`, contract stays `1.1.83`, AST-dump schema stays `1`. This change is **surface-neutral** for the stable `pgen::embedding_api` host surface:

| What downstream consumes | Before | After |
|---|---|---|
| Default-mode accepted language (what parses / what rejects) | (baseline) | **identical** — `pcre2test` 10.47 compile oracle byte-identical (1857 matches / 46 false-rejects / 292 false-accepts; stash-baseline proven) |
| `\i \F \l \L \u \U` and `\u{…}` in default (`regex_default`) | REJECT | REJECT (still PCRE2-faithful, all contexts: atom / class / class-range) |
| AST shape of accepted escapes | `{type:"escape",kind:"shorthand",char}` / `{…,kind:"unicode",digits}` | **identical** |
| Diagnostic **CODE** for the six escapes | `E_PARSE_FAILURE` (+ machine-localizable location) | `E_PARSE_FAILURE` (+ machine-localizable location) — **unchanged** |
| Diagnostic **MESSAGE TEXT** for the six escapes | e.g. `unsupported regex escape \u` | e.g. `Parser did not consume full input at position N` — **CHANGED** |

> **Action for downstream (RGX):** match on the diagnostic **CODE** (`E_PARSE_FAILURE`) and the structured **location**, **never** on the human-readable message text — the message string is not a contract surface and changed in this update.

**New `relaxed` opt-out profile.** A `relaxed` grammar profile now re-admits `\i \F \l \L \u \U` and `\u{…}` (the conceptual analogue of PCRE2's `PCRE2_ALT_BSUX` for `\u`). It is selectable at the CLI / generator level via `--grammar-profile relaxed`. **The stable embedding API (`pgen::embedding_api`) continues to expose only the strict `regex_default` (PCRE2-faithful) profile** — selecting `relaxed` through the embedding API is a planned follow-on and is **not yet** part of this contract. Default = strict PCRE2; `relaxed` = additive superset.

**Conformance proof.** `regex_pcre2_compile_oracle_gate` (`pcre2test` 10.47): default-mode accept/reject is byte-identical before and after (the false-reject set is the same 46 case IDs). `relaxed` accepts the six escapes.

**Scope note.** This migrates **exactly** the validator's six-letter check. PCRE2 also rejects other unrecognized `\<letter>` escapes (e.g. `\I`, `\J`) which PGEN's default still accepts — a pre-existing, separately-tracked divergence (`REGEX-PCRE2-FIDELITY.3.11`, the full recognized-escape whitelist). The other nine `validate_regex_compile_contract` sub-checks remain in the host validator pending their own `REGEX-PCRE2-FIDELITY.3.x` leaves; the validator module is not yet removed.

**Also in 2026-06-07 — REGEX-PCRE2-FIDELITY.3.2 (`PGEN-REGEX-PCRE2-0008`): `(*verb)` NAME acceptance migrated into the grammar (also SURFACE-NEUTRAL; versions unchanged).** `directive_name` now accepts, in the default (`pcre2`) profile, only the recognized PCRE2 verb names (`MARK ACCEPT F FAIL COMMIT PRUNE SKIP THEN`) and the 26 start-option names — by grammar (`directive_name_strict`), case-sensitively. Unrecognized verb names (`(*FOO)`, `(*MARKX)`, wrong-case `(*accept)`) reject in default exactly as before (the host validator rejected them previously; `regex_pcre2_compile_oracle_gate` false-reject set byte-identical). The validator's unrecognized-name reject was removed; its **structural** verb checks stay and apply in both profiles: **MARK requires a non-empty argument** (`(*MARK)` → reject), **start-options must appear at the pattern start** (`a(*UTF)` → reject), `=value` must be numeric, and only `ACCEPT` may be quantified. AST shape unchanged. A `relaxed` profile re-admits arbitrary verb names (CLI-only; not exposed via the embedding API). **Action for downstream (RGX):** unchanged — default verb acceptance is identical; continue matching on the diagnostic **code** (`E_PARSE_FAILURE`), not message text. *(The "structural verb checks stay in the validator" note above is historical — release `1.1.83` migrated the argument-shape checks into the grammar; see the Release 1.1.83 Highlights.)*

## From release 1.1.117 to 1.1.121 in one step (2026-12-17; DOCUMENTS ONLY)

<!-- ANCHOR: from-1-1-117 -->
`1.1.117` is the last release that was published before `1.1.121`, so a consumer takes the changes of four releases at once. The sections of `1.1.118`, `1.1.119`, `1.1.120` and `1.1.121` describe them one by one; this one says what they are together. Both parsers read 12,957 texts under the default profile: PCRE2's test patterns, the texts stored with the entries of the ledger, and single characters in every position.

**Refused now: 497 of these texts.** PCRE2 10.48 refuses each of them, in its 8-bit library without UTF and in its 8-bit and 32-bit libraries with UTF. The count says how often a form stands in these texts, not how often people write it.

| PCRE2's error | Texts | What is refused | Examples |
| --- | --- | --- | --- |
| 115 | 195 | a reference to a group that does not exist. The group may stand later in the text: `\1(a)` stays accepted | `\1`, `(ab\2)`, `(?1)`, `(a)\g{-2}` |
| 125 | 124 | a lookbehind whose text has no bound, in every spelling, also through a reference or a call | `(*plb:a*)b`, `(?<*a*)b`, `(a+)(?<=b(?1))` |
| 200 | 82 | a lookbehind of variable length that can be longer than 255 characters | `(?<=\d{1,256})X` |
| 187 | 33 | a lookbehind longer than 65,535 characters | `(?<!a{65535}a{5})x` |
| 143, 165 | 32 | a group name given twice where the option `J` is not in force; two names for one number | `(?J:(?<a>x))(?<a>y)`, `(?\|(?<a>x)\|(?<b>y))` |
| 136 | 10 | `\C` in a lookbehind of a pattern that is in UTF mode by its own text | `(*UTF8)(?<=(?1))(\C)` |
| 109 | 10 | a quantifier behind an empty quote and a stray `\E` | `\Q\E\E+` |
| 154 | 5 | a `DEFINE` group with two alternatives | `(?(DEFINE)a\|b)` |
| 134, 161 | 4 | a number that is too large | `\x{100000000}`, `(a)(?+65535)` |
| 135 | 1 | `\X` in a lookbehind | `(?<=\X)b` |
| 147 | 1 | a property name that PCRE2 does not have. **`\p{Letter}` and `\p{gc=Lu}` are such names; `\p{L}` and `\p{Lu}` are PCRE2's** | `\p{Foo}`, `\p{Letter}` |

The texts hold no example of the other forms that `1.1.121` refuses (errors 108, 142, 144, 150, 162, 168, 199); its section lists them. The profile `relaxed` keeps 473 of the 497. It refuses the ten of error 109 and four references to a group named `true` or `false` in another case, `(?<true>a)\k<TRUE>`; it refused the other ten before.

**Accepted now:** a lookbehind with a `DEFINE` group in its keyword spellings, `(*plb:(?(DEFINE)(?<=a*))b)c`; an unlimited repeat behind a direct `(*ACCEPT)` or `(*FAIL)` in a lookbehind; `(?i-)a`; a capture list with `+N` in a branch reset, `(?|(a)(b)|(*scs:(+1)x))`; a class range from or to a raw U+0085, U+00A0 or U+2028.

**Trees that change.** The comparison found these places and no other:

| Where | `1.1.117` | `1.1.121` |
| --- | --- | --- |
| `condition`, when a group has the name `R` or `R1` | `{"kind":"recursion","group":[]}` or `{"kind":"recursion","group":1}` | `"R"` or `"R1"` |
| `start` and `end` of a class range, for `\a \b \e \f \n \r \t` | the letter, `"t"` | `{"type":"escape","kind":"shorthand","char":"t"}` |
| `atom`, for a full stop in a quoted run that a quantifier follows, `\Q.\E+` | `"."` | `{"type":"escape","kind":"shorthand","char":"."}` |
| `atom`, for `\N` of two digits or more where PCRE2 numbers fewer than N groups (after a branch reset, or under the option `n`) | `{"type":"backreference","kind":"numeric","index":11}` | `{"type":"escape","kind":"octal","digits":"11"}` |

A number that no field can hold, `\19999999999999999999`, changes too (the section of `1.1.121`).
<!-- ANCHOR_END: from-1-1-117 -->

<!-- ANCHOR: bare-atom -->
**A bare string in a piece's `atom` is one character.** When the field `atom` of a piece is a string and not an object, the string is exactly one character. `"."` is the only one with a meaning of its own: it reads any character. Every other one stands for itself, also the characters that mean something in a pattern: `\Q^\E+` has the atom `"^"` and `\Q$\E+` the atom `"$"`, while the anchors are the objects `{"type":"anchor","kind":"start_of_line"}` and `{"type":"anchor","kind":"end_of_line"}`. A full stop that stands for itself is always an object, the one of `\.`. Under the option `x`, the white space and the comments that PCRE2 skips give no atom. This holds for `atom` only: among the members of a class, `"."` is a full stop. The 12,957 texts of the comparison have 392 different bare atoms and no exception.
<!-- ANCHOR_END: bare-atom -->

## Release 1.1.122 / Contract 1.1.125 Highlights — REGEX-0189 (`PGEN-SV-AST-SHAPE-FIDELITY-0017`, 2026-12-18): the AST-dump entries say what the verdict entries say, and memory in line with the depth

**What downstream consumers must do.** Nothing. No verdict, no tree and no dump of an accepted pattern moves; schema `1`.

- **`REGEX-0189`** (`ENGINE-UNIVERSAL-SERVICES.179`; RGX's `PGEN-RGX-0100`). A refusal on the AST-dump path now carries what the
  verdict path says. 251 nested groups around `a`, on the release candidate:

  | Entry | `1.1.121` | `1.1.122` |
  | --- | --- | --- |
  | `--parse`, `parse_regex_default` | `… at position 0 [furthest_position=251, +251 bytes deeper than surface position]; nested too deeply: the limit of 250 open` `` `regex_group` `` `was met at position 251` | the same |
  | `--parse-dump-ast`, `parse_regex_default_ast_dump` | `Parser did not consume full input at position 0`, location byte 0 | the same text as `--parse`, location byte 251 |

- **Memory** (`ENGINE-UNIVERSAL-SERVICES.163`). Peak footprint of 50, 100 and 200 nested groups: 9.7, 14.3 and 26.6 MB in `1.1.121`,
  4.8, 6.6 and 13.1 MB now. The limit of 250 open groups is PCRE2's and stays.
- **What did not change.** The 46 tracked lists, PCRE2's 2,309 test patterns and the shape contract, 4,682 patterns, 2,909
  accepted under `regex_default` and 3,910 under `relaxed`: no verdict and no tree moves (`.165`'s sweep, the release candidate
  against `1.1.121`). A table that names another (`like:`, `ENGINE-UNIVERSAL-SERVICES.163`) now carries the lookbehind
  lengths of `REGEX-0182`; the data in the parser is the same.
- **Speed.** Instructions retired per parse against `1.1.121`: −0.20 % on the oracle's patterns without a backslash and −0.24 % on
  those with one; the eleven small patterns from −0.42 % to +0.24 % (`perf_ab/instructions.py`, 300 + 30 parses each, the lowest
  of 3 runs). Against `1.1.116`: +62.1 % and +60.8 %, so the bound of the speed gate, +1.0 %, stays unmet (`REGEX-0160`;
  functionality comes first, speed is a later step).
- **Still open:** `REGEX-0160` and `REGEX-0188`, planned for `1.1.123`.
- **RGX, asked before the push (2026-12-18):** it needs no other fix in `1.1.122`. It moves its pin when the push is
  announced and checks `REGEX-0189` on the pushed version (its `PGEN-RGX-0100`). The refusal clauses it waits for
  (`PARSE-DIAGNOSTICS.4`) come with `1.1.123`, no date promised.

## Release 1.1.121 / Contract 1.1.124 Highlights — REGEX-0133, REGEX-0136, REGEX-0151, REGEX-0152, REGEX-0161, REGEX-0163, REGEX-0166, REGEX-0170, REGEX-0171, REGEX-0172, REGEX-0173, REGEX-0174, REGEX-0175, REGEX-0176, REGEX-0177, REGEX-0178, REGEX-0179, REGEX-0180, REGEX-0181, REGEX-0182, REGEX-0183, REGEX-0184, REGEX-0185, REGEX-0186, REGEX-0187: the last defects that PCRE2's own patterns show, and the grammar alone decides (`PGEN-REGEX-PCRE2-0103`, 2026-12-17)

**What downstream consumers must do.** (1) **Four trees change, each from a wrong one** (the table below). Read the three that your code can meet: a condition `(?(R)…)`, `(?(R1)…)` beside a group of that name; a class range with a letter escape at an end; and a full stop in a quoted run that a quantifier follows, `\Qa.b\E+`. No node type is new and the schema stays `1`. (2) The default profile NARROWS to PCRE2's verdict on the forms below; `relaxed` keeps each, but for numbers that no field can hold. (3) If you read the message of the nesting limit, read it again: its text changed, its `code` and `location` stay.

**Trees that change, under both profiles**

| Pattern | Until `1.1.120` | Since `1.1.121` | Why |
| --- | --- | --- | --- |
| `(?<R>b)(?(R)a)` | `"condition":{"kind":"recursion","group":[]}` | `"condition":"R"` | a group has that name, so PCRE2 tests the group (`pcre2pattern`, *Checking for pattern recursion*); it may stand later in the text |
| `(?<R1>b)(?(R1)a)` | `"condition":{"kind":"recursion","group":1}` | `"condition":"R1"` | the same; without such a group the recursion value stays |
| `[\t-z]`, `[\n-\r]` | `"start":"t"` | `"start":{"type":"escape","kind":"shorthand","char":"t"}` | a range from the tab, not from the letter `t`; the node is the one `[\t]` has. So for `\a \b \e \f \n \r \t`, at either end |
| `\Q.\E+`, `\Qa.b\E+` | the atom `"."`, as in `.+` and `a.b+` | `{"type":"escape","kind":"shorthand","char":"."}`, as in `\.+` and `a\.b+` | a full stop in a quote is a full stop, and the bare `"."` is the atom that reads any character (`REGEX-0183`). Without a quantifier the run is one `quoted_literal`, as before |
| `\19999999999999999999` | a back reference with `"index":0` | an octal escape `"digits":"1"`, then the digits | the number did not fit its field and became 0 (`REGEX-0172`) |

**Refused now under the default profile, as PCRE2 refuses it**
- A braced property name that PCRE2 does not have (147; `REGEX-0151`): `\p{Foo}`, `\p{sc:L}`, and **`\p{Letter}`, `\p{Uppercase_Letter}`, `\p{gc=Lu}`**, which Perl and other dialects know and PCRE2 does not. The names are those of PCRE2 10.48 (Unicode 17.0), which are those of 10.47 and four scripts more (Beria Erfe, Sidetic, Tai Yo, Tolong Siki): properties, scripts, general categories, bidirectional classes (`\p{bc:AL}`, and as one word `\p{bidiAL}`). They are read as PCRE2 reads them, without case, white space, hyphens or underscores, with one `^` in front: `\p{^s-c:La_tin}` is accepted. `name` in the tree stays the text as written.
- A group name that holds, above U+007F, anything but a letter or a decimal digit, or begins with a digit (142, 144, 162; `REGEX-0152`): `(?<a×>x)`, `(?<x²>a)`, `(?<٣x>a)`. `(?<né>a)` and `(?<x٣>a)` are accepted. The rule is the one PCRE2 has in UTF mode.
- A lookbehind whose longest text has no bound, or is too long, also where it lies in a group it calls or names: `(a+)(?<=\1)`, `(?<=(?1))(a+)`, `(?<=\X)b`, `(?|(a))(?<=\1)z` (errors 125, 135, 187, 200; `REGEX-0161`). The grammar measures the finished tree as PCRE2 does.
- Two groups named `true`, or two named `false`, and a reference to such a name in another case (143, 115; `REGEX-0166`). One name given twice, or two names for one number, after a branch reset (143, 165). A `DEFINE` group with two alternatives (154).
- The recursion test of a group that does not exist, `(?(R1)a)` (115; the last form of `REGEX-0163`).
- The 251st open group, whatever stands in quotes, comments and classes (119; `REGEX-0170`). A valid pattern of 249 groups with a comment that holds `\)` is accepted again.
- `(a)\99999999999999999999` and a `VERSION` condition above 1000 (161, 179; `REGEX-0172`).
- A class range that ends at POSIX syntax with a name PCRE2 does not have, `[A-[:foo:]]`, or that goes from a POSIX class to a shorthand or a property, `[[:digit:]-\d]` (150; `REGEX-0176`). Releases to `1.1.116` refused them.
- `\K` in a scan-substring group, `(a)(*scs:(1)\Kb)`, and in the assertion that is a condition's test, `(?(?=a\K)b)` (199; `REGEX-0177`).
- `\c` before a raw tab, line feed, vertical tab, form feed or carriage return (168; `REGEX-0179`). The space is a printing character: `\c ` stays accepted.
- Two demands that no library meets together (`REGEX-0181`): `\N{U+41}`, which needs UTF mode, with a surrogate or a value above U+10FFFF, `\N{U+41}\x{110000}`; a group name with a character outside ASCII, which needs it too, with such a value, `(?<nä>\x{110000})`; two of `(*UTF8)`, `(*UTF16)`, `(*UTF32)`; `(*TURKISH_CASING)` with `(*CASELESS_RESTRICT)`. Each alone is read as before.
- `\C` in a lookbehind after `(*UTF8)` or `(*UTF16)` (136; `REGEX-0182`), also through a call: `(*UTF8)(?<=(?1))(\C)`. `(?<=a\C)b` with no such option stays accepted.
- A negated class whose first range is out of order or ends at a class, `[^-z-a]`, `[^-a--]`, `[^-z-\d]` (108, 150; `REGEX-0184`), under both profiles. Releases to `1.1.116` refused them.
- A call that returns groups in a lookbehind, `(?<=(?1(1)))(a)` (125; `REGEX-0185`).

**Accepted now, as PCRE2 compiles it** (`REGEX-0174`, RGX report `PGEN-RGX-0099`): a lookbehind with an unlimited repeat behind a direct `(*ACCEPT)`, `(*FAIL)` or `(*F)`. Nothing behind such a verb counts for the length, to the end of its alternative.

| Pattern | Until `1.1.120` | Since `1.1.121` | PCRE2 |
| --- | --- | --- | --- |
| `(?<=a(*ACCEPT)b*)c`, `(?<=a(*FAIL)b*)c` | refused | **accepted** | compiles |
| `(?<=a*(*ACCEPT)b)c`: the repeat stands in front | refused | refused | 125 |
| `(?<=a(*ACCEPT)b*\|d*)c`: another alternative has no bound | refused | refused | 125 |
| `(?<=a(*ACCEPT){1}b*)c`: a quantified verb stands in a group of its own | refused | refused | 125 |

**Five more forms are accepted now, as PCRE2 compiles them, under both profiles:**

| Pattern | Until `1.1.120` | Since `1.1.121` |
| --- | --- | --- |
| `(?i-)a`, `(?-)a`, `(?-:a)`: no option behind the hyphen (`REGEX-0175`) | refused | **accepted**; `unset` is `[]`, the tree of `(?i-)` is that of `(?i)` |
| a raw control character in a nested class, `(?[[a` U+0001 `]])` (`REGEX-0178`) | refused | **accepted**; a member like any other |
| `(?<=a[[:<:]]*)b`: PCRE2 reads `[[:<:]]` as `\b(?=\w)` (`REGEX-0180`) | refused | **accepted**; the tree is the one `[[:<:]]*` has outside a lookbehind |
| `(?<=(*F)(?<=b+))`, `(?<=a(*ACCEPT)(?<=b+))c`: a lookbehind behind such a verb, in a lookbehind (`REGEX-0186`) | refused | **accepted**; the trees are those the parts have elsewhere |
| `(?(?#c)(?<=a)b)`, `(?(?C1)(?#c)(?=a)b)`: ignored text in front of a condition's assertion (`REGEX-0187`) | refused | **accepted**; the tree is that of the condition without it |

**Under `relaxed`** each form that this release refuses stays accepted but five: a negated class whose first range is out of order, `[^-z-a]`, which came back as a class with `^` as its first member (`REGEX-0184`); more than 250 open groups; a reference by name whose case differs, `(?<true>a)\k<TRUE>`, because this profile too asks that a named group exists; a number that its field cannot hold, as `(a)\g{99999999999999999999}` and `(?73591620449005828816)`, which returned group 0, the whole pattern; a `VERSION` above 1000. And the time to refuse a nested pattern no longer doubles with each level (`REGEX-0171`).

**`relaxed` WIDENS on three forms (`REGEX-0173`).** Until `1.1.120` a checker written in Rust read the text again after the parse, under both profiles. It is deleted; the grammar gives every verdict. The default profile had each of its rules in the grammar, and nothing moves there. Under `relaxed` three forms that the checker alone refused are accepted:

| Form | Example | The same thing elsewhere under `relaxed`, accepted before and now |
| --- | --- | --- |
| a wrong group number in a scan-substring list | `(*scs:(5)a)`, `(*scs:(+0)a)` | `\g{5}`, `(?5)`, `(?(5)a)` |
| a braced code point above `U+FFFFFFFF` in a class | `[\x{100000000}]` | `\x{100000000}` |
| a bare `\o` at the end of a class range | `[a-\o]` | `\o`, `[\o]` |

If your code relies on `relaxed` to refuse a wrong number in `(*scs:…)`, check the number, as for `\g{5}`. A group **name** that nobody defines is refused as before.

**The nesting limit is the grammar's.** The text is no longer scanned before the parse. The diagnostic ends in `nested too deeply: the limit of 250 open …`, and its `location` stands at the group that passes the limit, behind its opening, where PCRE2's own offset stands. The stack that a parse may use of the calling thread is bounded more closely (`rust/docs/EMBEDDING_API_CONTRACT.md`): without `(?[`, at most 251 openings count. Read by painting the stack of the calling thread: 7,771 texts through a debug build of this release, every form of group at up to 64 levels among them, and none uses more than is asked for, at most two thirds of it. A release build of the candidate before the last thirteen repairs used at most 27 % of its own, on 7,427 texts.

**The one pattern left.** Of the 2,309 patterns of PCRE2's own error test the parser and PCRE2 agree on 2,308: `2309/2285/24/0` → `2309/2308/1/0`. The last is an embedded code block, `a(?{"{"})b`, a published feature of this grammar that PCRE2 does not have. That corpus holds no case of `REGEX-0151` and `REGEX-0152`; they were closed on the names in PCRE2's own table and those that 10.48 adds, each asked. Over the thirty test inputs of PCRE2, read as ROUTED-IN-6 reads them, 9,243 of 9,310 cells agree; the other 67 are accepted and decided: 66 compile in a 16-bit or 32-bit library, one is the embedded code block. None that PCRE2 compiles is refused.

**What was measured.** 6,939 stored texts through the kept probe of `1.1.120` and this release's: 53 verdicts move under the default profile, each to the verdict of PCRE2; under `relaxed` 5 move to refused, as PCRE2, and 32 to accepted (`REGEX-0173`, and `(?^i-)a` with `REGEX-0175`: `relaxed` reads a hyphen behind the `^` of an option group, which PCRE2 refuses); 19 trees move there and 26 here, all of them rows of the table. 985 further texts, written for twenty of the entries, were asked of eight PCRE2 readings (10.47 and 10.48, with and without UTF, three code unit widths), the 91 group names of the four with UTF. 21 texts use Unicode 17.0, which 10.48 reads and 10.47 does not, and follow 10.48; the readings agree on each of the others but those of `REGEX-0181` and `REGEX-0182`, where one that compiles is enough. 484 had another verdict here, none has. The nesting limit: 332 patterns around 250 levels, 32 apart before and none now; 49 constructs to 5,000 levels, none ends the process. The certificate holds in nine runs (no profile named, `pcre2`, `relaxed`; seeds 0, 7 and 42): `total=599 proof=138 witness=461 UNKNOWN=0 fully_certified=true` under the default profile and `total=610 proof=156 witness=454 UNKNOWN=0 fully_certified=true` under `relaxed`, with no refused sample (spf=0). Six closed-loop runs of 1,500 samples keep it. 637 shapes of a nested refusal at 20 levels, under both profiles: none is slow.

**Random patterns.** 1,600,000 random patterns were asked of `pcre2test` 10.47, with and without UTF, and of both profiles: 400,000 each of PCRE2's own patterns edited, of short strings over the whole syntax, of strings over the pieces of one construct, and of strings over the pieces of two. PCRE2 compiles 517,801 of them. The default profile gives PCRE2's verdict on 1,596,462, and each of the other 3,538 is decided: 3,377 compile in the 16-bit or the 32-bit library or with 10.50, 101 compile only as bytes, 56 hold an embedded code block, 2 are too large for every library (error 120) and 2 hold `\N{U+ }`. `relaxed` refuses none that the default profile accepts.

**Trees against PCRE2's compiled code.** Each tree was written back as a pattern that leaves nothing open (every literal as a code point, every quantifier as `{m,n}`, no quote, no comment), and the code PCRE2 compiles for the two texts was compared: 165,395 texts under the default profile and 165,395 under `relaxed`, PCRE2's thirty test inputs among them. Under the default profile all 57,808 trees compared give the same code. Under `relaxed` 57,590 do; PCRE2 refuses the text of 18,024, and 473 keep a reading that this profile documents. A text with an embedded code block, which PCRE2 does not compile, has nothing to compare (7 and 8), and a pattern too large for the 8-bit library was not compared (11 and 7).

**Where the references differ.** The parser reads characters, as PCRE2 does with UTF. `[é-ç]` is refused, a range out of order (108); without UTF the 8-bit library reads the two bytes of each letter and compiles it. A code point that no 8-bit pattern holds is accepted, because the 16-bit or the 32-bit library compiles it. An extended class in a lookbehind, `(?<=(?[[a]]))b`, is accepted as by PCRE2 10.48; 10.47 refuses it by a defect that the change log of 10.48 names. PCRE2 10.50, the current release (14 December 2026), reads as 10.48 does: 245,707 patterns (those of its thirty test inputs that are text, and 240,000 random ones) asked of both in three code unit widths, with and without UTF, and no verdict and no error code differs; the names of its properties and scripts are the same. `\N{U+ }`, a code point with no digit, is refused as `\N{U+}` and `\x{ }` are (178); PCRE2 compiles U+0000 there, because a blank before the brace passes its check for a missing digit. A pattern whose compiled code is too large for PCRE2, `((a{65535}){65535}){65535}`, is accepted: error 120 is a limit of how the library was built (its link size), no rule of the syntax.

**Speed.** Instructions per parse, counted on two probes of one build profile: +28.1 % against `1.1.120` on the oracle's patterns without a backslash and +19.1 % on those with one; against `1.1.116` +62.3 % and +61.1 %. By construct, against `1.1.120`: `a` +9.5 %, `[a-z]` +7.2 %, `(a)` +26 %, `(?<n>a)` +40 %, `(a)\1` +15 %, `(?<n>a)\k<n>` +36 %, `(a)(?(1)b|c)` +24 %, `(a)(?(R1)b)` +120 %, `(?J)a` -8.7 %. The time of a parse still grows in proportion to the length: a class of 800 members takes 8.4 times what one of 100 takes (`1.1.116`: 7.7), an extended class of 800 operands 7.5 times. In nested groups it grows with the square of the depth, as in every release before, up to the limit of 250 levels: 200 groups take 1.2 ms (`1.1.116`: 0.8 ms). The bound of the speed gate, +1.0 %, stays unmet (`REGEX-0160`): functionality comes first, speed is a later step.

**Identity.** Parser release `1.1.120` → `1.1.121`, integration contract `1.1.123` → `1.1.124`, AST-dump schema `1` unchanged.

## Release 1.1.120 / Contract 1.1.123 Highlights — REGEX-0167 and REGEX-0169: an `\E` is never a character of a quote, and no pattern ends the host process (`PGEN-REGEX-PCRE2-0100`, 2026-12-16)

**What downstream consumers must do.** Nothing in the code that walks the tree: no tree of an accepted pattern moves, no node type is new, the schema stays `1`. (1) This release NARROWS both profiles on one form, a quantifier after an empty quote and a stray `\E`, which PCRE2 refuses and which every release to `1.1.116` refused. (2) It carries embedding API `2.4.1`: a parse and its AST dump use at most a stated amount of the calling thread's stack (*Maintenance Update 2026-12-16* above), so a stack mapped for PGEN's sake can go. The diagnostic code of every refusal stays `E_PARSE_FAILURE`.

**Refused now, as PCRE2 refuses it** (error 109; both profiles; ledger `REGEX-0167`, RGX's `PGEN-RGX-0096`): `\Q\E\E+`, `^\Q\E\E+`, `a+\Q\E\E{2}`, `a{1,2}\Q\E\E{ 1, 2 }`, `(\Q\E\E+)`, `(?:\Q\E\E*)`, `a|\Q\E\E+`, `(?=\Q\E\E+)`, `\Q\E\E\E+`, `\Q\E\Q\E\E+`. Releases `1.1.117` to `1.1.119` accepted them with a wrong tree, an atom `\` and an atom `E` that carries the quantifier. Unmoved: `a\Q\E\E+` and `\Qa\E\E+` are `a+`, and `\Q\E\E` compiles. The profile `relaxed` still accepts `(?i)\E+`, `(?i)\Q\E\E+` and `(?x) \Q\E\E+`, whose quantifier follows an option setting, as it has since `1.1.116`.

**No pattern ends the host process** (ledger `REGEX-0169`). A crafted pattern of 100 levels, `(\Q)\E` repeated, overflowed a calling thread of 2 MiB in the parse, and 250 plain groups did in the AST dump (debug build). Both run where the stack suffices now.

**Found beside it, open: `relaxed` can take very long to refuse a nested pattern** (ledger `REGEX-0171`, since `1.1.117`). Four constructs are read twice by that profile, and each level of nesting doubles the work: `(?(DEFINE)` 18 times with one `)` missing takes 7 seconds, and each further level twice that. The constructs: `(?(DEFINE)`, the lookbehinds `(?<*` and `(*plb:` and their conditional forms, and `(*scs:`. The default profile has no such form among 637 refused shapes of 18 levels. A consumer that gives untrusted patterns to `relaxed` sets a time limit of its own until `1.1.121`.

**Accepted still, where PCRE2 refuses.** More than 250 open groups where a `)` stands in a quote or a comment (`REGEX-0170`, `1.1.121`); the forms listed under `1.1.119`.

**What was measured.** 6,939 distinct texts (the 6,882 read for release `1.1.119` and the 57 that the tracked lists gained since, the 29 of `REGEX-0167` among them) through the kept probe of `1.1.119` and through this release's, under both profiles: the ten texts above move, and nothing else does, no verdict and no tree. Every cell of the oracle reads as before: the tuple stays `2309/2285/24/0`. The certificate closes in nine runs out of nine, with each of the 37 declarations held; six stress runs of 1,500 samples hold no refused sample. The library suite passes (1,548 tests, the ten lock tests of this family among them), and so do the family's gates.

**Speed.** Unchanged. Counted in instructions retired per parse, beside the release before it: +0.00 % on the oracle's patterns without a backslash and +0.04 % on those with one; no single form moves by more than 0.1 %. Against `1.1.116` the sum stays at +26.7 % and +35.4 %, above the +1.0 % of the speed gate; functionality comes first and speed is a later step (the director's order of 2026-12-15; ledger `REGEX-0160`).

**Identity.** Parser release `1.1.119` → `1.1.120`, integration contract `1.1.122` → `1.1.123`, AST-dump schema `1` unchanged, embedding API `2.4.1`.

## Release 1.1.119 / Contract 1.1.122 Highlights — REGEX-0125, REGEX-0153, REGEX-0164, REGEX-0165, and REGEX-0163 but for one form: a group has the number PCRE2 gives it, and the option `J` ends where PCRE2 ends it (`PGEN-REGEX-PCRE2-0098`, 2026-12-15)

**What downstream consumers must do.** The schema stays `1` and no node type is new. (1) **One tree changes, under both profiles** (`REGEX-0125`): a two-digit `\N` after a branch reset or under the option `n` is an `escape` of kind `octal` where PCRE2 numbers fewer than N groups; it was a `backreference`. A consumer that worked around the old node by its own count can remove that. (2) This release NARROWS the default profile. A consumer that relied on it accepting one of the texts of *Refused now* passes the profile `relaxed`, which keeps each. (3) A consumer that checks itself that a referenced group exists keeps that check for the recursion test alone, `(?(R1)a)`. (4) A consumer that constructs the generated parser itself, and not through the parser registry or the embedding API, no longer needs the compile-contract validator for the default profile: the grammar gives every verdict. (5) The diagnostic code of every refusal stays `E_PARSE_FAILURE`; the message of a refused `(*scs:(+1)a)` changes under the default profile, because the grammar refuses it now.

**Speed.** Functionality comes first and speed is a later step (the director's order of 2026-12-15; ledger `REGEX-0160`). Counted in instructions retired per parse, beside the release before it: +3.5 % on the oracle's patterns without a backslash and +3.5 % on those with one (+26.7 % and +35.3 % against `1.1.116`). Where: a plain group asks whether the option `n` is in force (`(a)` +5.1 %, six groups +7.1 %), a setting of options writes what it says of `n` and of `J` (`(?i)a` +9.8 %, `(?J)a` +44.5 %), and a branch reset marks its alternatives (`(?|(a)|(b))` +23.1 %). Letters, classes, non-capturing and named groups stay within 1.3 %. The bound of the speed gate, +1.0 %, stays unmet.

**What was measured.** 6,882 distinct texts (the tracked lists of `docs/tasks/artifacts/regex_pcre2_fidelity/`, the PCRE2 oracle's patterns, the validator's removed unit tests) through the kept probe of release `1.1.118` and through this release's, under both profiles, and the 306 distinct texts of this release's entries, each asked of PCRE2 in eight readings (the libraries of 8, 16 and 32 bits, each with and without UTF). **No text that PCRE2 compiles is newly refused under either profile, and no text is accepted by the default profile and refused by `relaxed`.** Of the 6,882: the default profile newly refuses 134, each refused by PCRE2, and newly accepts 3, each compiled by PCRE2; `relaxed` newly refuses none and newly accepts the same 3. Eight trees move under each profile, the two-digit escapes of `REGEX-0125`, and each is what PCRE2 compiles. Every one of the 306 reads as PCRE2 reads it.

**Refused now, as PCRE2 refuses it** (the default profile; `relaxed` keeps each).

- *A reference by `+N` to a group that does not exist* (`REGEX-0163`; error 115, and 161 for a number above 65535): `(?+1)`, `(a)(?+1)`, `\g{+1}`, `\g<+1>`, `(?(+1)a)`, `(a)(?1(+1))`, `(*scs:(+1)a)`. With the group after it, `(?+1)(a)`, `(a)(?+1)(b)`, the reference stays accepted.
- *A reference to a number that a branch reset does not give* (`REGEX-0163`): `(?|(a)|(b))\2`, `(?|(a)(b)|(c))\3`, `(?|(a)|(b))(c)\3`. The alternatives share their numbers, and the numbering goes on after the highest.
- *A reference to a plain group under the option `n`* (`REGEX-0163`): `(?n)(a)\1`, `(?n:(a))\1`. A named group keeps its number: `(?n)(a)(?<x>b)\1` stays accepted.
- *A second group of a name after the option `J` has ended* (`REGEX-0165`; error 143): `(?J:(?<a>x))(?<a>y)`, `((?J)(?<a>x))(?<a>y)`, `(?J)(?<a>x)(?-J)(?<a>y)`.
- *A capture list that counts a parenthesis in a `#` comment* (`REGEX-0153`): `(?x)(*scs:(+1)a) # (x)`.

**Accepted now under both profiles, as PCRE2 accepts it** (`REGEX-0164`): a capture list with `+N` inside a branch reset, `(?|(a)(b)|(*scs:(+1)x))`.

**A sample of this contract was no valid pattern, and is corrected.** `returned_capture_named_subroutine` read `(?<callee>(?<cap>x)(?<alt>y))(?&callee(+1,<cap>,'alt'))`. Its list names the next group after the call, and the pattern had none: PCRE2 refuses it with error 115, and the parser accepted it until this release. It ends in `(z)` now; its tree is otherwise the one it was. The other 91 success samples were asked of PCRE2 too: it compiles each, but for the six embedded code blocks `(?{…})`, which are a documented extension.

**Accepted still, where PCRE2 refuses.** `(?(R1)a)` (`REGEX-0163`); two groups of one name at two numbers, and two names for one number, inside a branch reset, `(?|(?<a>x)|(b)(?<a>y))` and `(?|(?<a>x)|(?<b>y))` (errors 143 and 165); in a lookbehind, `\X` and a call of a group without a bound.

**The tuple.** `2309/2277/32/0` → `2309/2285/24/0`: six cells of PCRE2's error 115, one of 161 and one of 143 close, none opens, and the gate holds that `relaxed` keeps the eight.

**Identity.** Parser release `1.1.118` → `1.1.119`, integration contract `1.1.121` → `1.1.122`, AST-dump schema `1` unchanged, embedding API baseline unchanged.

## Release 1.1.118 / Contract 1.1.121 Highlights — REGEX-0129, REGEX-0143, REGEX-0157, REGEX-0158, REGEX-0162, and REGEX-0163 in part: a reference by number names a group that exists, every spelling of a lookbehind is judged, a braced code point has a bound, and `relaxed` includes the default profile (`PGEN-REGEX-PCRE2-0096`, 2026-12-15)

**What downstream consumers must do.** Nothing in the code that walks the tree: **no tree moves**, no node type is new, the schema stays `1`. This release NARROWS the default profile. (1) A consumer that relied on the default profile accepting one of the texts of *Refused now* passes the profile `relaxed`, which keeps each of them. (2) A consumer that checks itself that a referenced group exists keeps that check for the four forms named under *Accepted still*. (3) A consumer that constructs the generated parser itself, and not through the parser registry or the embedding API, reads a text once, as before; it gets the second reading of `relaxed` from `pgen::ast_pipeline::read_with_profile_inclusion`. (4) The diagnostic code of every refusal stays `E_PARSE_FAILURE`. The message of a refused capture list, `(*scs:(1)a)` without the group, changes under the default profile, because the grammar refuses it before the validator is asked; match on the code, never on the message.

**Speed.** Slower than `1.1.117`, by a decision: functionality comes first and speed has a step of its own (ledger `REGEX-0160`). Instructions retired per parse on the optimized probes, over the PCRE2 oracle's patterns without a backslash and with one: +5.4 % and +7.7 % against `1.1.117`, +22.5 % and +30.7 % against `1.1.116`. Two constructs pay: a reference by number, about 10,000 instructions each (`(a)\1` +40.7 %, `(a)(?(1)b|c)` +21.8 % against `1.1.117`), and a character class, about 1,300 instructions for each member (`[a-z]` +5.5 %; a class of 100 letters +26.6 %). Single letters, groups, named groups, alternatives and inline options stay within 1.3 %. The time of a parse grows with the length of a pattern as it did in `1.1.116`.

**What was measured.** 6,638 distinct texts (the tracked lists of `docs/tasks/artifacts/regex_pcre2_fidelity/`, the PCRE2 oracle's patterns, the validator's removed unit tests) and the 787 distinct texts of this release's entries, each through the kept probe of release `1.1.117` and through this release's, under both profiles. PCRE2 was asked in eight readings: the libraries of 8, 16 and 32 bits, each with and without UTF, and the pinned 10.47 beside the host's 10.48. **No text that PCRE2 compiles is newly refused under either profile, and no text is accepted by the default profile and refused by `relaxed`.** Of the 6,638: the default profile newly refuses 68, and PCRE2 refuses each (59 with error 115, 7 with 125, 2 with 134), and accepts none newly; `relaxed` newly accepts 2 and refuses none newly. Of the 787: the default profile newly refuses 156, each refused by PCRE2, and newly accepts 17, each compiled by PCRE2; `relaxed` newly accepts 44 and refuses none newly. Every text that both releases accept returns the tree it returned.

**Refused now, as PCRE2 refuses it** (the default profile; `relaxed` keeps each).

- *A reference by number to a group that does not exist* (`REGEX-0163`; error 115): `\1`, `(a)\2`, `(?1)`, `\g{1}`, `\g<1>`, `(?(1)a)`, `(?1(1))`, and `-N` that reaches before the first group, `(a)\g{-2}`. The group may stand after the reference: `\1(a)`, `(?1)(a)` and `(?(1)a)(b)` stay accepted. Two digits and more keep PCRE2's rule: `\12` without twelve groups is an octal escape.
- *A lookbehind without a bound in its seven other spellings* (`REGEX-0143`; error 125): `(*plb:a*)b`, `(*nlb:a+)b`, `(*positive_lookbehind:a*)b`, `(*negative_lookbehind:a{2,})b`, `(*naplb:a*)b`, `(*non_atomic_positive_lookbehind:a+)b`, `(?<*a*)b`, and the conditional's assertion, `(?(*plb:a*)b)`.
- *A braced value wider than 32 bits* (`REGEX-0129`; error 134): `\x{100000000}`, `\o{40000000000}`, outside a class and as a direct member of an extended class. In a class it was refused already.
- *In a pattern whose own text states UTF, a value that is no Unicode scalar value* (`REGEX-0162`; errors 134 and 173): `(*UTF)\x{110000}`, `(*UTF)\x{d800}`, `(*UTF)[\x{d800}]`, `(*UTF)\o{4200000}`. Without the option in the text they stay accepted: a 16-bit or a 32-bit library compiles them. A caller that sets UTF mode from outside the pattern checks the value itself.
- *A class range with `\cX` at one end whose wrong order the old value hid* (`REGEX-0158`; error 108): `[\c?-\x20]`, `[\c0-\x20]`, `[\c;-z]`, `[\c0-\c{]`.
- *Under the option `x`, a capture list that names a group standing in a `#` comment* (`REGEX-0153`; error 115): `(?x) # (x) ⏎ (b)(*scs:(2)a)` (`⏎` is a newline).

**Accepted now, as PCRE2 accepts it.**

- *Under both profiles, a class range to `\cX`* (`REGEX-0158`): `[a-\c?]`, `[\x20-\c?]`, `[ -\c0]`, `[\x21-\c;]`, `[\c{-\c0]`.
- *Under both profiles, a `DEFINE` group in the length of one of the seven spellings* (`REGEX-0143`): `(*plb:(?(DEFINE)(?<=a*))b)c`, `(?<*(?(DEFINE)(?<=a*))b)c`.
- *Under `relaxed`, what the default profile accepts already* (`REGEX-0157`): `[\N{U+41}-Z]`, `[\N{U+30}-9]`, `[\c_-A]`, with the default profile's tree.

**Accepted still, where PCRE2 refuses.** A reference to a missing group in four forms (`REGEX-0163`, open): `+N`, `(a)(?+1)`, `\g{+1}`; after a branch reset, `(?|(a)|(b))\2`; under the option `n`, `(?n)(a)\1`; and the recursion test `(?(R1)a)`. PCRE2 numbers fewer groups than the pattern writes in the second and the third; the engine's count follows in `ENGINE-UNIVERSAL-SERVICES.135`. And in a lookbehind of any spelling, `\X` and a call of a group without a bound.

**Read now by `relaxed` alone, where PCRE2 refuses** (ten measured texts). A class range to or from `\cX` that the corrected value puts in order beside the older one: `relaxed` takes either. And `(?[[a-\c?]x])`, whose class it could not read before and whose missing operator it has always taken.

**The tuple.** `2309/2253/56/0` → `2309/2277/32/0`: 24 cells of PCRE2's error 115 close, none opens, and the gate holds that `relaxed` keeps the 24.

**Identity.** Parser release `1.1.117` → `1.1.118`, integration contract `1.1.120` → `1.1.121`, AST-dump schema `1` unchanged, embedding API baseline unchanged.

## Release 1.1.117 / Contract 1.1.120 Highlights — REGEX-0137, REGEX-0140, REGEX-0141, REGEX-0142, REGEX-0144, REGEX-0145, REGEX-0147 to REGEX-0150, REGEX-0154 to REGEX-0156, and REGEX-0153 in part: the options `x` and `xx` are applied, text that PCRE2 ignores is no node, a quote and a class range are read as PCRE2 reads them, and the class check and the lookbehind check are rules of the grammar (`PGEN-REGEX-PCRE2-0083`, 2026-12-14)

> **Published, 2026-12-15.** Release `1.1.117` with integration contract `1.1.120` was pushed as commit `5b86e2934`, after the full CI mirror passed on the commit that holds its last parser byte (run 18: 33 audits, 13 jobs, the exit gate end to end). It is published with its speed gate refused and says so: +16.2 % and +21.3 % instructions per parse against `1.1.116` on the oracle's patterns without a backslash and with one (ledger `REGEX-0160`). By the director's instruction of the same day, functionality comes first and speed is a later step with task-trees of its own: that entry stays open and stops no release, each release's record states its measured speed beside the release before it, and no functional repair waits for its cost. Thirteen entries of the family are open in the ledger.

> **Proof state, 2026-12-14: functionality proven on the whole crate after a maintenance update; SPEED REFUSED; not pushed.** The release was first built and committed the same day (`PGEN-REGEX-PCRE2-0083`) in a cut-down build of the crate, the regex parser without the five other family parsers, and owed its proof on the whole crate. That proof was run on the build of the maintenance update above (`PGEN-REGEX-PCRE2-0084`: same language, same trees, two rules more for the sample generator). Passed: the library suite with every family compiled in (the 14 tests that a cut-down crate cannot run among them) and the release's four lock tests, `parse_harness_equivalence_gate`, `duality_hunt_gate` on all of its lanes (the three of the SystemVerilog preprocessor among them), `regex_formal_exhaustive_closure_gate`, the PCRE2 oracle gate against the pinned 10.47 tester, `regex_ast_shape_contract_gate`, `regex_parser_integration_contract_gate`, `regex_parser_family_status_gate`, `regex_parser_book_gate`, `check_generated_reproducibility.sh`, `clippy_on_rust_change` and the tests of the `ast_pipeline` binary each passed, and the certification status page of the platform book is re-derived from the whole-crate binary. **Its speed did not pass.** Measured that day for the first time, on optimized whole-crate probes: against `1.1.116` the release retires +104.5 % instructions per parse on the oracle's patterns that hold no backslash and +89.3 % on those that hold one (lowest of three runs, spread 0.06 %; the gate's ceiling on the timed geomean is +1.0 %). By construct: a letter +28 %, a capture group `(a)` +53 %, a class `[a-z]` +145 %, `(?i)a` +50 %, a condition `(a)(?(1)b|c)` +65 %. Timed on the oracle's 2,309 patterns (the generated parser alone; the lower of two sweeps a side; the two sweeps of `1.1.116` 0.97 % apart): the geomean moves from 1,033.64 ns to 1,872.50 ns (+81.2 %), and 2,302 of the 2,309 patterns are more than 10 % slower. One pattern crosses the bound of 425,000 ns that `PGEN-RGX-0078` settled for the slowest cell (line 725 of `testinput2`: 375,958 ns to 601,584 ns), and the one pattern that was over it already is +187.5 % slower (line 1653: 764,333 ns to 2,197,791 ns). The probe times the parser without the checks that follow a parse; the checks this release moved into the grammar cost `1.1.116` 771 instructions per pattern after the parse, about 1.3 % of the 58,458 the release adds: the moved checks do not account for the cost. A reading on the consumers' own entry, checks included, is owed with the repair. The cost is the release's as first built; the maintenance update adds +0.01 %. **The release is not pushed as it stands**: the cost is attributed and repaired first, in a further build that keeps the language and the trees (`docs/tasks/REGEX-PCRE2-FIDELITY.md`, *the speed of release `1.1.117`*). The paragraph *Measured on the release* below keeps the figures of the first build as they were read; the maintenance update's section has the figures of this one. Until a push, the release before it stays the published one. ➕ **2026-12-15 (`PGEN-REGEX-PCRE2-0085`): the grammar's part of the cost is repaired.** Read on the whole crate: the same language and the same trees (6,638 texts and the oracle's 2,309 patterns under both profiles, byte-identical tables), +16.2 % and +21.3 % instructions per parse against `1.1.116` where the release read +104.5 % and +89.3 %, and +22.9 % on the timed geomean where it read +81.2 %; the whole-crate battery passed on this build. The release's speed gate (+1.0 %) still refuses it, so the release is not cleared for speed (released-parser ledger, `REGEX-0160`): the section *Maintenance Update 2026-12-15* has the figures and what is left, which is the engine's (`ENGINE-UNIVERSAL-SERVICES.136`).

**What downstream consumers must do.** This release CHANGES TREES and NARROWS the default profile; the schema stays `1`, and no node type is new. (1) A consumer that walks the tree reads *Trees that change*, below: a comment group, and under the option `x` a blank or a `#` comment, is no piece any more; under `xx` a blank in a class is no member; a quantifier stands on the item PCRE2 gives it to; a class range beside a quoted run and a range from the `]` that opens a class are `class_range` nodes; a backslash in a quote is a character of the quote. (2) A consumer that relied on the default profile accepting one of the texts of *Refused now, as PCRE2 refuses it* passes the profile `relaxed`, which keeps each of them but the 20 named there. (3) A consumer that compiles the pattern still refuses, itself, the four texts of *Accepted now, where PCRE2 refuses*. RGX received the two tables of this release, every text whose verdict moves and every tree that moves with its before and after, on 2026-12-09, as the grammar was frozen. On RGX's answer the grammar then changed in one place (`REGEX-0154`, a lookbehind inside a `DEFINE` group inside a lookbehind is accepted again), and RGX received the rows that moved with it on 2026-12-14.

**What was measured.** 6,638 distinct texts: the 33 tracked lists of `docs/tasks/artifacts/regex_pcre2_fidelity/`, the PCRE2 oracle's 1,938 distinct patterns, the 309 patterns of the validator's removed unit tests and the proof texts of the class reader; each through the kept probe of release `1.1.116` and through this release's, under both profiles, and `pcre2test` 10.47 asked, under default options and in UTF mode, for every text that moves. 352 texts change their verdict under at least one profile, and **no text that PCRE2 compiles is newly refused under either profile**. Default profile: 258 newly accepted (PCRE2 compiles 254 and refuses 4), 80 newly refused (PCRE2 refuses each: its errors 108, 106, 150 and 115). `relaxed`: 257 newly accepted (PCRE2 compiles 240 and refuses 17: the same 4, and 13 that only `relaxed` reads), 21 newly refused (PCRE2 refuses each). Of 8,295 trees compared, every text that both releases accept under a profile, 234 differ under the default profile and 256 under `relaxed`. On the 33 lists (1,883 patterns, a text in two lists counted twice) the default profile reads 1,775 as PCRE2 does, where `1.1.116` read 1,606; it refuses nothing that PCRE2 compiles.

**Accepted now, as PCRE2 accepts it** (both profiles unless a line says otherwise).

- *Under the option `x` or `xx`, a `#` comment is text that PCRE2 ignores* (`REGEX-0140`): `(?x)a # (b ⏎ c`, `(?x)a # [z-a] ⏎ b`, `(?x:a # [z-a] ⏎)b` (`⏎` is a newline). Earlier releases parsed the comment's text as pattern text and refused an unbalanced parenthesis or bracket in it. The comment ends at the newline of the pattern's newline convention: a line feed, or what a start option `(*CR)`, `(*LF)`, `(*CRLF)`, `(*ANYCRLF)`, `(*ANY)` or `(*NUL)` names; it also ends where the pattern ends.
- *Under `xx`, a space or a tab in a class is ignored* (`REGEX-0141`, RGX's `PGEN-RGX-0094`): `(?xx)[a- z]` and `(?xx)[a-␉z]` (`␉` is a tab) hold the range from `a` to `z`.
- *A lazy or possessive mark that follows its quantifier through text PCRE2 ignores* (`REGEX-0148`): `a+\E?` is the lazy `a+?`, `a+\Q\E+` the possessive `a++`, `a{2}\E?` the lazy `a{2}?`.
- *A raw control character is a literal* (`REGEX-0150`): each of the 28 ASCII control codes that are no white space (U+0000 to U+0008, U+000E to U+001F, U+007F), written raw, outside a class, in a class, as the end of a range, in a quote and after a backslash. PCRE2 refuses one as a direct member of an extended class (`(?[<U+0001>])`, its error 216), in a group name and where the range it ends is out of order; so does this release.
- *In a class, a quote that holds a backslash before another backslash or before its closing `\E`* (`REGEX-0155`): `[\Q\\E]`, `[\Qa\\b\E]`. Earlier releases refused both.
- *In a lookbehind* (`REGEX-0142`, RGX's `PGEN-RGX-0095`): the sign of a relative call, `(?<=(?+1)a)(b)`, `(?<=\g<+1>a)(b)`, `(?<=\g'+1'a)(b)`; a quantifier after a nested lookahead, `(?<=(?=.)*a)b`, `(?<=(?!.)+a)b`; braces that hold no quantifier, `(?<=a{,})b`, `(?<=a{x,})b`; a scan-substring group, `(?<=(*scs:(1)a*))(b)`. PCRE2 gives a lookahead and a scan-substring group no length and ignores a quantifier after them.
- *In a lookbehind under `x`* (`REGEX-0153`, first part): a `#` comment that holds a quantifier character, `(?x)(?<=a #*⏎)b`, `(?<=(?x:a #*⏎))b`, and a mark written after a blank, `(?x)(?<= a ? + )b`.
- *A lookbehind written in a `DEFINE` group that stands in a lookbehind* (`REGEX-0154`): `(?<=(?(DEFINE)(?<=a*))b)c`, `(?<=(?(DEFINE)(?<n>(?<=a*)))b)c(?&n)`. PCRE2 skips such a group whole; release `1.1.116` refused both, the releases before it accepted them. The snapshot above names where the inner lookbehind is still judged.
- *A range from the `]` that opens a class, followed by a second hyphen* (`REGEX-0149`): `[]-a-z]`, `[]-a-]`.
- *In a class nested in an extended class, a hyphen after a finished range* (`REGEX-0156`; the default profile, which refused 14 measured forms that `relaxed` accepted): `(?[[a-c-A]])`, `(?[[0-9-/]])`, `(?[[a-c-\d]])`, `(?[ [a-c-A] & [b-d-B] ])`. The hyphen is a member there, as in a plain class.
- *A class range whose order earlier releases judged at the wrong character* (`REGEX-0147`): `[\Qza\E-b]` holds `z` and the range from `a` to `b`.

**Refused now, as PCRE2 refuses it** (the default profile: 80 of the measured texts; a NARROWING, with the opt-out `relaxed` for 60 of them).

- *A class range out of order whose end is a blank written bare* (`REGEX-0137`; PCRE2's error 108): `[!- ]`, `[~- ]`, `[a- ]`, `[b-␉]`, `[^b- ]`, `[]- ]`. `relaxed` keeps each with its tree of `1.1.116`. Under `xx` the blank is ignored and the hyphen is a member: `(?xx)[b- ]` stays accepted and returns the tree of `(?xx)[b-]`.
- *A class range out of order whose start or end stands in a quoted run* (`REGEX-0147`, `REGEX-0155`; error 108, or 150 where an end is a class escape): `[\Qaz\E-b]`, `[\Qab\E-a]`, `[x\Qaz\E-c]`, `[a-\Qyz\E-b]`, `[\Q\b\E-a]`, `[\Qab\E-\Qcd\E-\d]`. PCRE2 forms the range from the run's last character, or to its first; earlier releases returned the hyphen as a member. `relaxed` keeps each.
- *A quantifier after an option setting or a callout* (`REGEX-0144`; error 109): `(?i)+`, `a(?i)+`, `(?C1)+`, `a(?C1)+`. `relaxed` keeps each. Under `x` the same holds through a blank: `(?x) +` is refused, and `relaxed` keeps it, reading `(?x)+`.
- *A quantifier with nothing to repeat but a comment* (`REGEX-0144`; error 109): `(?#c)+`, `(?#)?+`, `a|(?#c)+`, and under `x` `(?x)a| +`, `(?x)( +)`, `(?x)^ +`. Refused under both profiles: with the comment or the blank gone the quantifier stands where `+`, `a|+` and `^+` are refused already.
- *Under `xx`, a class that the ignored blanks leave empty or out of order* (`REGEX-0141`; errors 106 and 108): `(?xx)[ ]`, `(?xx)[^ ]`, `(?xx)[␉ ]+`, `(?xx)[z - a]`, `(?xx)[a - ⏎]`. **Refused under both profiles, 19 of the measured texts**: both profiles apply the option, so `relaxed` is no opt-out here. In `(?xx)[ ]` the closing bracket stands first and the class never closes.
- *A capture list that names a group standing in a `#` comment under `x`* (error 115): `(?x) # (?<m>x) ⏎ (b)(*scs:(<m>)a)`. **Refused under both profiles, one measured text.** A mail to RGX of 2026-12-08 said that no pattern accepted under `relaxed` becomes refused outside `xx`; it was one row short, this is the row, and the freeze notice of 2026-12-09 corrected it.
Under `relaxed` one more text is newly refused, which the default profile refused already: `(?xx)(?[[^]\E\ \x7a -\Qabc\E]-[^- ]])`, a nested class under `xx` whose range is out of order once the blank is ignored.

**Accepted now, where PCRE2 refuses** (the default profile, four measured texts; `relaxed` alike). Each belongs to a class of acceptance that earlier releases already had in another spelling; none is a new class. `(?<=(?+2)a)(b)` and `(?<=\bABQ(3(?+7)))` (PCRE2's error 115, a call of a group that does not exist) and `(?<=(?+1)a)(b*)` (error 125, a called group of no fixed length): a relative call in a lookbehind now reads as the absolute call reads in every release, which accepts `(?<=(?2)a)(b)` and `(?<=(?1)a)(b*)` too. Earlier releases refused the three for a wrong reason, the sign read as a quantifier, which also refused the valid `(?<=(?+1)a)(b)`. The second of them is line 4615 of the PCRE2 oracle: its cell opens, and the tuple moves from `2309/2254/55/0` to `2309/2253/56/0`. The references are refused when they are counted (`ENGINE-UNIVERSAL-SERVICES.135`), the length when the called group is measured (leaf `.4.9`). The fourth is `(?x)(*scs:(1)a) # [ ⏎ (b)`, the open part of `REGEX-0153` (the snapshot above).

**Read now by `relaxed` alone, where PCRE2 refuses** (13 measured texts, each refused by `1.1.116` under both profiles and by this release under the default profile). The check that ran after the parse judged, as pattern text, text that `relaxed` does not read as a pattern. A text `(*name:…)` whose name is not a verb's is a verb of that name for `relaxed`, with the rest as its argument: `(*foo:[z-a])b`; and where the alphabetic lookaround of that name refuses its body, the same reading takes over: `(*pla:[z-a])b`, `(?<=a(*plb:b*))c`, `(*atomic:[z-a])b`. An extended class that the default profile refuses is the free run of release `1.1.108` for `relaxed`: `(?[[a[b]c][z-a]])`. And `\c` before a raw control character is the escape of `c` and that character. `relaxed` is the superset profile; a consumer that needs PCRE2's verdict uses the default profile.

**Trees that change** (schema `1`; every node shape below existed before). `⏎` is a newline.

| Text | Tree of `1.1.116` | Tree of `1.1.117` | Ledger |
|---|---|---|---|
| `a(?#c)b` | pieces `a`, the comment `{"type":"atom","kind":"comment","text":"c"}`, `b` | pieces `a`, `b` | `REGEX-0144` |
| `(?#c)` | one piece, the comment | no piece: the alternative is empty, `[[],[]]` | `REGEX-0144` |
| `a(?#c)+` | `a`, then the comment carrying the quantifier | `a` carrying the quantifier, the tree of `a+` | `REGEX-0144` |
| `a+(?#c)?` | `a+`, then an optional comment | the lazy `a+?` | `REGEX-0144` |
| `(?x)a b` | the option setting, `a`, a space, `b` | the option setting, `a`, `b` | `REGEX-0140` |
| `(?x)a +` | the option setting, `a`, a space carrying the quantifier | the option setting, `a` carrying the quantifier | `REGEX-0140` |
| `(?x)a # c⏎ b` | the option setting, `a`, and one piece for each character of ` # c⏎ b` | the option setting, `a`, `b` | `REGEX-0140` |
| `(?xx)[a b]` | body `["a"," ","b"]` | body `["a","b"]` | `REGEX-0141` |
| `(?xx)[a -z]` | body `["a",{"type":"class_range","start":" ","end":"z"}]` | body `[{"type":"class_range","start":"a","end":"z"}]` | `REGEX-0141` |
| `\Qab\E\E+` | one piece: the quote `{"type":"atom","kind":"quoted_literal","body":["a","b"]}` carrying the quantifier | pieces `a` and `b`, the quantifier on `b`: the tree of `\Qab\E+` | `REGEX-0145` |
| `[\Qab\E-z]` | body: the quote `{"type":"class_quoted_literal","body":["a","b"]}`, `"-"`, `"z"` | body: the quote of `a` alone, then `{"type":"class_range","start":{"type":"class_quoted_range_atom","char":"b"},"end":"z"}` | `REGEX-0147` |
| `[a-\Qyz\E]` | body: `"a"`, `"-"`, the quote of `y` and `z` | body: the range from `a` to `{"type":"class_quoted_range_atom","char":"y"}`, then the quote of `z` alone | `REGEX-0147` |
| `[]-a]` | `"initial_close":true`, body `["-","a"]` | `"initial_close":[]`, body `[{"type":"class_range","start":"]","end":"a"}]`: the tree of `[\]-a]` | `REGEX-0149` |
| `\Q\\E` | an empty quote, the escape of a backslash, the letter `E` | one quote, `"body":["\\"]`: the one character PCRE2 reads | `REGEX-0155` |
| `\Qa\\b\E` | the quote of `a`, the escape of a backslash, `b`, the escape of `E` | one quote, `"body":["a","\\",["\\","b"]]`: `a`, a backslash, and the element of two characters a backslash and `b` have always been | `REGEX-0155` |
| `\Qa\b\E+` | pieces `a` and the two characters `\b` carrying the quantifier | pieces `a`, a backslash, `b` carrying the quantifier | `REGEX-0155` |
| `[\Q\b\E-c]` | one range, from the two characters `\b` to `c` | the quote of a backslash, then the range from `{"type":"class_quoted_range_atom","char":"b"}` to `c` | `REGEX-0155` |

What stays: `initial_close` is `true` where the `]` that opens a class is a plain member (`[]a]`, `[]-]`); the node `{"type":"atom","kind":"comment"}` is returned by no pattern any more, under either profile; an option setting is a piece as before, and its `spec` is unchanged; the offsets of every node are those of its own source text. The quantifier of `\Qab\E+` was on the run's last character before and is still. The reason for each change is objective: the tree of `1.1.116` stated an item, a member or a repetition that PCRE2 does not read. RGX agreed to the effective tree on 2026-12-08: text that PCRE2 ignores is no node, and the quantifier is on the item before it.

**How the options are applied.** The option in force is a fact of the parse, `regex_xmode`, written where an option setting sets or unsets `x` or `xx` and read where a blank, a `#` or a class member is met. Its scope is PCRE2's: a setting holds to the end of the group it stands in, `(?x:…)` holds for its body, a setting inside a group ends at the group's `)`, `(?-x)` and a reset `(?^)` unset it, and the branches of a conditional share one scope. Under `x` a run of white space outside a class is ignored, and so are the characters U+0085, U+200E, U+200F, U+2028 and U+2029 (UTF mode is the reference, as elsewhere in this contract). `xx` adds the space and the tab inside a class. A blank or a `#` after a backslash is a character, and so is one in a quote.

**The compile-contract validator keeps two checks.** Its class check and its lookbehind check are rules of the grammar since this release, which knows the options in force at each position; the validator read bytes and knew none. It keeps the capture list of a scan-substring group, because it counts groups, and one refusal that its class check gave on the way and that no rule gives yet: a braced hex or octal escape of a class whose value does not fit 32 bits, `[\x{100000000}]`, `[\o{40000000000}]` (PCRE2's error 134; the grammar does not bound that value yet, ledger `REGEX-0129`). A caller of the generated entry alone gets the grammar's verdict, which now holds the order of a class range and the length of a lookbehind.

**Two sentences of this contract corrected.** The Maintenance Update of 2026-12-08 said of `(?x) +`: "without the blank the text is a lone `+`, which both profiles refuse". Without the blank the text is `(?x)+`, an option setting that carries a quantifier: the default profile refuses it and `relaxed` keeps it, as it keeps `(?i)+`. The texts where the blank leaves a quantifier with nothing before it are `(?x)a| +`, `(?x)( +)` and `(?x)^ +`, refused under both. And the planning record of this release said that no pattern accepted under `relaxed` becomes refused outside `xx`: one does, the capture list named above.

**Measured on the release.** At seeds 0, 7 and 42, with no profile named and with each named: `total=512 proof=121 witness=391 UNKNOWN=0 fully_certified=true` under `pcre2` and `total=527 proof=125 witness=402 UNKNOWN=0 fully_certified=true` under `relaxed` (release `1.1.116`: `total=336 proof=26 witness=310` and `total=347 proof=27 witness=320`); `sample_parse_failures=0` (spf=0) in each of the nine runs. Six closed-loop runs of 1,500 samples each (both profiles, the three seeds) keep the certificate; five have no refused sample, and under `relaxed` at seed 42 one generated sample is refused: the generator writes the escape of the letter `c` (`\c`, which `relaxed` reads at the end of a pattern and before `_`) and then a comment, and the parser reads `\c(` as a control escape, as every release does (a defect of the sample generator's reading of that rule, not of the parser: `1.1.116` refuses the same text under both profiles). The grammar declares 21 witnesses under the default profile and 22 under `relaxed` (`@witness`, `ENGINE-UNIVERSAL-SERVICES.148`); in each of the nine runs every one holds (`refused=0 rule_not_committed=0`), and 36 to 42 rules have a declared text as their only witness. A copy of the grammar with two declarations made false on purpose reads `declared=21 held=19 refused=1 rule_not_committed=1`, names both, and loses its certificate (`UNKNOWN=3`). The oracle tuple reads `2309/2253/56/0` where it read `2309/2254/55/0`: `REGEX-ORACLE-DIVERGENCES: OK rows=56 false_accept=56 false_reject=0 defect=56 decided_divergence=0`, `REGEX-ORACLE-RELAXED: OK cells=2309 default_refused=485 relaxed_refused=360 refused_by_relaxed_alone=0 optouts=107`. Over the oracle's 2,309 cells against the kept probe of `1.1.116`: one verdict moves under each profile, line 4615 of `testinput2` (accepted 1,823 → 1,824 under `pcre2`, 1,948 → 1,949 under `relaxed`), and 10 trees move under each. Four lock tests pass on the built parser, among them `regex_release_1_1_117_reads_the_rows_of_its_ledger_entries`: the 446 rows of this release's fourteen ledger entries read as written (the kept probe of `1.1.116` reads 151 of them so). The contract's 118 samples read as declared (`not_as_declared=0`). **Proof state.** The release was built and read on 2026-12-14 in a CUT-DOWN build of the crate: the regex parser beside the annotation pair, the EBNF parser, `json` and `scratch`, the five other family parsers left out. The host coordinator granted at most 7.5 GiB that day, and the whole crate needs 9 to 12 GB to compile (measured 2026-12-07 to 2026-12-09). In that build: nine selections of the library's unit tests, 271 passed and 1 failed: `embedding_api::tests::parser_embedding_rejects_regex_profile_grammar_mismatch` asks the registry for the SystemVerilog family, which the cut-down crate leaves out (`unsupported grammar family 'systemverilog'`). In the cut-down crate, under host grants: passed: the library suite (on three test threads: 1341 passed, 14 failed, 27 ignored; each of the 14 is a test that cannot pass without a family the cut-down crate leaves out (3 ask for one in a test whose text is the last commit's; 10 fail with a message that states it; 1 walks the register of certified grammars and stops at `rtl_const_expr`), no failure is of another kind, and their verdicts are owed to the whole crate); `regex_formal_exhaustive_closure_gate`; the PCRE2 oracle gate; `regex_ast_shape_contract_gate`; `regex_parser_integration_contract_gate`; the equivalence measurement of every grammar compiled in (the gate's own evaluation, interpreter against generated parser, run by the module's measurement test: the 6 certified grammars compiled in each read CLEAN, `regex` with `samples=82 agree=82 diverge=0`); `check_generated_reproducibility.sh --rebaseline` (11 of 11 generated files re-derive byte-identical from the tree, the parsers of the five families left out among them); `clippy_on_rust_change`; the tests of the `ast_pipeline` binary (`test result: ok. 45 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`); NOT PASSED: `parse_harness_equivalence_gate` (it cannot pass in a cut-down crate: two of its four tests walk every certified grammar and stop at `rtl_const_expr`, which is left out, before they give a verdict) and `regex_parser_family_status_gate` (it gives no verdict in a cut-down crate: its two compiling parts passed, the family contract gate and the closure gate, and its third instrument, `silent_success_sentinel_gate`, refused as MISCALIBRATED: two of its three calibration facts need the SystemVerilog parser or its preprocessor, and five of the nine families it sweeps are left out; that sweep's own report reads no codegen placeholder in the 11 generated parsers, reproduces its positive control, 10 sentinels of 10, and reads `regex` with 25 samples, 25 parsed, none reaching a sentinel); passed in a fourth window, after this record was first staged: `duality_hunt_gate` on its six regex lanes (with the two pins that this release adds to the gate's contract, finding 6 of the regex leaf's eleventh slice: the observed signatures are the pinned ones in all six lanes; the gate's three lanes of the SystemVerilog preprocessor ask for a parser the cut-down crate leaves out) and `regex_parser_book_gate`, which the commit's own window runs again on the final pages before the commit is made. **Not measured, and owed before this release is pushed** (`REGEX-PCRE2-FIDELITY`, `ROUTED-IN-5`, part 3, eleventh slice): the library suite, with its 14 tests that ask for a family left out, `parse_harness_equivalence_gate`, the three SystemVerilog-preprocessor lanes of `duality_hunt_gate`, `regex_parser_family_status_gate` (its silent-success sentinel calibrates on SystemVerilog texts), `clippy_on_rust_change` and the tests of the `ast_pipeline` binary on the WHOLE crate (the five family parsers that the cut-down crate leaves out compiled in), the commit check's doctrines that read those families, and the release's speed against `1.1.116` (the instruction counts and the timed A/B, which need the optimized whole-crate build); and the certification status page of the platform book, whose table is derived for all families at once and still shows the regex certificate of `1.1.116` (its check allows a lead of ten commits).

**After the maintenance update of 2026-12-14 (`PGEN-REGEX-PCRE2-0084`).** What the paragraph above calls owed was run on the whole crate, on the build of that update; the update's section at the head of this document has what was measured. The figures that moved with it: the certificate reads `total=514 proof=121 witness=393 UNKNOWN=0 fully_certified=true` under `pcre2` and `total=529 proof=125 witness=404 UNKNOWN=0 fully_certified=true` under `relaxed`; the grammar declares 24 witnesses under the default profile and 25 under `relaxed`, 42 to 46 rules have a declared text as their only witness, and the negative control reads `declared=24 held=22 refused=1 rule_not_committed=1`. The oracle tuple, the oracle's verdicts and trees, the lock tests' rows and the contract's samples are those of the first build.

**After the maintenance update of 2026-12-15 (`PGEN-REGEX-PCRE2-0085`).** The parser was regenerated for its speed: sha256 `1b14f7ae577ff485…`, 77,457,517 bytes, 541 rules. Every text of the lists above is accepted or refused as before, with the same tree. Instructions per parse against `1.1.116`: +16.2 % and +21.3 % on the oracle's patterns without a backslash and with one (+104.5 % and +89.3 % before this update); timed geomean +22.9 % (+81.2 % before). The certificate reads `total=515 proof=121 witness=394 UNKNOWN=0` by default and `total=530 proof=125 witness=405 UNKNOWN=0` under `relaxed` in each of its runs, with 25 declared witnesses in the grammar. The paragraphs above keep the figures of the builds they were read on.

**Not in this release.** `REGEX-0125`, `REGEX-0133` and `REGEX-0136` (three wrong trees), `REGEX-0129` (a value wider than 32 bits outside a class), `REGEX-0143` (after RGX's review), `REGEX-0151` and `REGEX-0152` (two narrowings that wait for a table and for an engine primitive), the second part of `REGEX-0153`, and `REGEX-0157` and `REGEX-0158`, found on the day the grammar was frozen and read here exactly as in `1.1.116`.


## Release 1.1.116 / Contract 1.1.119 Highlights — REGEX-0138, REGEX-0139, and REGEX-0142 in part: the compile-contract validator reads a pattern through one reader, as the profile's grammar read it (`PGEN-REGEX-PCRE2-0072`, 2026-12-07)

**What downstream consumers must do.** Nothing, for a consumer whose patterns PCRE2 compiles. The release changes the compile-contract validator alone, the check that the registry and the embedding API run behind the generated parser: no grammar byte, no byte of the generated parser and no tree moves, and the schema stays `1`. It accepts patterns that PCRE2 compiles and earlier releases refused, and it refuses two families that PCRE2 refuses and an earlier release accepted (the paragraph *Refused now, as PCRE2 refuses it*). A Rust caller of `parser_registry::post_parse_semantic_contract` passes the profile as a third argument; `validate_regex_compile_contract(input)` keeps its signature and reads as the default profile.

**Accepted now, as PCRE2 accepts it** (refused by `1.1.115` under both profiles).

- *A blank after the hyphen of a range in a class nested in an extended class* (`REGEX-0138`, RGX's `PGEN-RGX-0094`): `(?[[a- z]])`, the same with a tab, `(?[ [a- z] + [b - d] ])`, `(?[ \w - [a- z] ])`. PCRE2 ignores an unescaped space and tab there. The tree does not move: a nested class is returned as its run of tokens, blanks included.
- *A bracket or a parenthesis in text that is no pattern, and a class that begins with its closing bracket* (`REGEX-0139`): in a comment, `(?#[z-a])b`, `(?#[)b`; in a verb's name, `(*MARK:[z-a])b`, `(*:[)b`; in a callout's string, in each of its eight delimiters, `(?C"[z-a]")b`, `(?C{[})c`; and `[](?<=a*)]b`, `(?<=[]*]a)b`.
- *In a lookbehind, a possessive mark after a bounded quantifier, and a lookahead nested in the lookbehind* (`REGEX-0142`, in part): `(?<=a?+)b`, `(?<=a{1,3}+)b`, `(?<!a?+)b`; `(?<=a(?=b*))c`, `(?<=a(?!b+))c`, `(?<=a(*pla:b*))c`, `(?<=(?(?=b*)c|d))e`. PCRE2 leaves a nested lookahead out of the lookbehind's length. An unbounded quantifier of the lookbehind itself stays refused: `(?<=a*)b`, `(?<=a+)b`.

**Refused now, as PCRE2 refuses it.**

- *A scan-substring list that names a group the pattern does not have, where the validator counted a parenthesis that opens no group* (PCRE2's error 115; accepted by `1.1.114` and by `1.1.115`): `(?C"(")(*scs:(1)a)` (a parenthesis in a callout's string), `[]()](*scs:(1)a)` (in a class that begins with `]`), `(?[ ( [a] ) ])(*scs:(1)a)` (the grouping parenthesis of an extended class). Refused under both profiles, with no opt-out: every release makes this check under both profiles (`(*scs:(1)a)` is refused under `relaxed` too), and what moves is its count of groups, so an opt-out would keep a miscount. RGX, asked on 2026-12-07, had no objection.
- *A class range out of order whose end is a backslash and a space, in the two places where `1.1.115` alone accepted it* (ledger `REGEX-0137`; PCRE2's error 108; `1.1.114` refused both). After an escaped parenthesis and a question mark, `\(?[a-\ ]`, `\(?[!-\ ]`, `a\(?[a-\ ]`: refused under both profiles. In a class nested in an extended class with a blank before the hyphen, `(?[[a - \ ]])`, `(?[[a -\ ]])`, `(?[[! - \ ]])`, `(?[ [a - \ ] ])`: refused under the default profile; `relaxed` accepts them, as it did in `1.1.114`. Release `1.1.115` is published together with this one (the Maintenance Update of 2026-12-07, *Publication*), so no published release accepted them under the default profile.

**The profile `relaxed`.** The validator reads a pattern as the grammar of the profile the parse ran under read it. One reading differs between the profiles: a blank in a class nested in an extended class, which PCRE2 and the default profile ignore, is a member under `relaxed` (that profile reads an extended class as the free run of release `1.1.108`). So `relaxed` keeps accepting the ranges it has accepted since `1.1.109` where PCRE2 answers its error 108: `(?[[z - a]])` holds `z`, a range from a space to a space, and `a`. `relaxed` refuses nothing the default profile accepts: when its own reading of a pattern's classes refuses, the pattern is read once more as the default profile reads it, so `(?[[a- z]])` is accepted under both. One reading serves the whole pattern: `(?[ [a- z] & [z - b] ])`, whose first class is in order as PCRE2 reads it and whose second as `relaxed` reads it, is refused under both, as PCRE2 refuses it.

**How it is built.** Through `1.1.115` each of the validator's five walks stepped through the pattern's bytes with its own list of what to step over, and no list was whole. One reader of a pattern's items serves every check now: a comment, a verb with its name, a callout with its string, an escape with its argument, a class, and each piece of an extended class's own syntax are one item each. The registry's post-parse hook receives the profile the parse resolved, as its pre-parse hook does: an engine service with no family's name in it. The regex family's component names the profile and hands the validator its reading; the validator names no profile.

**No tree moves.** Over the oracle's 2,309 patterns, on the generated parsers: 1,823 patterns accepted by both under the default profile and 1,948 patterns accepted by both under `relaxed`, every tree byte-identical, and no verdict moved under either profile (the oracle holds none of the patterns the release moves). Beside the oracle: 2,974 distinct patterns (the oracle, the 24 tracked lists), each read under both profiles by the probe of `1.1.115` and by the built parser, and each moved one by the probe of `1.1.114` and by `pcre2test` 10.47: a verdict moves for 74, and each built verdict is the one predicted before the build. Under the default profile the release refuses 10 that `1.1.115` accepted (5 scan-substring lists, 5 ranges out of order that `1.1.115` alone accepted) and accepts 64 that it refused; under `relaxed` it refuses 6 (5 and 1) and accepts 64. Against `1.1.114` it refuses the 5 scan-substring lists under each profile and nothing else. PCRE2 compiles none of the texts refused and every text newly accepted. And the lock test's texts through the debug probe (`check_145.py`: read through parseability_probe_r116: texts=114 accepted_now=64 refused_now=8 refused_now_default_only=4 relaxed_keeps=15 still_refused=9 controls=10 still_accepted_invalid=4 not_as_declared=0); every tracked list, 24 lists and 1223 texts, through `pcre2test` 10.47, the interpreter and the generated parser: no text is refused that PCRE2 compiles; the 20 lists of release `1.1.115` (983 texts) read row for row as that release read them; the four new lists: `validator_walks/extended_class_blanks.txt` 28 of 28 as PCRE2 reads them (22 in release `1.1.115`), `validator_walks/lookbehind.txt` 75 of 84 as PCRE2 reads them (57 in release `1.1.115`), `validator_walks/nested_class_by_profile.txt` 30 of 30 as PCRE2 reads them (25 in release `1.1.115`), `validator_walks/text_that_is_no_pattern.txt` 98 of 98 as PCRE2 reads them (51 in release `1.1.115`).

**The opt-out.** `relaxed` keeps the nested ranges of the paragraph above. `rust/test_data/grammar_quality/regex_pcre2_relaxed_optouts_v0.tsv` keeps its 107 rows: it lists oracle patterns, and none is concerned. The scan-substring refusal and the range after `\(?` have no opt-out, each for the reason given with it.

**Still refused, where PCRE2 compiles (ledger `REGEX-0142`, open for this part; RGX reported it on 2026-12-07 as `PGEN-RGX-0095`).** `(?<=(?+1)a)(b)`, and the same call spelled `(?<=\g<+1>a)(b)`: in a lookbehind the sign of a relative call is read as a quantifier. Way around: the group's absolute number, `(?<=(?1)a)(b)`.

**Measured.** The oracle tuple stays `2309/2254/55/0`. At seeds 0, 7 and 42, with no profile named and with each named: `total=336 proof=26 witness=310 UNKNOWN=0 fully_certified=true` under `pcre2` and `total=347 proof=27 witness=320 UNKNOWN=0 fully_certified=true` under `relaxed`, the lines of release `1.1.115`; `sample_parse_failures=0` (spf=0) in each of the nine runs. The release timing probe built from this tree is byte-identical to the kept probe of `1.1.115` (sha256 `07c20d0beac39fa5…`, 11,981,872 bytes): the validator's change does not reach that binary. The generated parser is the one of `1.1.115`, and the release timing probe, which times that parser alone, retires the same instructions per parse against the kept probe of `1.1.115` (`perf_ab/instructions.py`, the lowest of three runs): -0.009 % on the oracle's patterns without a backslash and +0.001 % on those with one, the largest spread between runs of one probe 0.049 %. No timed A/B was run: that probe never calls the validator, so it would have timed an unchanged path. The validator alone, the released file against this one in one binary (`rustc -O`, `/usr/bin/time -l`, the lowest of three runs, instructions retired per validation, the default reading): the oracle's patterns that the parser accepts 1,362.0 → 771.3 (-43.4 %); those of them that hold `(?<=` or `(?<!` 1,858.7 → 2,810.6 (+51.2 %); the eight patterns of `regex_validation_microbench` 1,427.3 → 593.5 (-58.4 %); `a` 140 → 96, `[a-z]` 378 → 416, `(?#a)b` 275 → 183, `(?[ [a-z] ])` 823 → 625, `(?<=a)b` 447 → 537, `(?<=(?=a)b)c` 793 → 1,023, `(a)(*scs:(1)b)` 902 → 1,477, `(?<n>a)\k<n>` 781 → 226. Under the `relaxed` reading the oracle's patterns retire 770.6.

**The ledger.** `REGEX-0138` and `REGEX-0139` (released); `REGEX-0142` (released for the possessive mark and the nested lookahead, open for the sign of a relative call); `REGEX-0137` stays open for the whitespace end written bare, and its two places of `1.1.115` are closed. Open beside them: `REGEX-0125` (a two-digit `\N` after a branch reset or under `n`), `REGEX-0129` for its part on `\x{…}` and `\o{…}`, the wrong trees `REGEX-0133`, `REGEX-0136` and `REGEX-0141`, `REGEX-0140`, and `REGEX-0143`; the family's status stays `In Progress`.

## Release 1.1.115 / Contract 1.1.118 Highlights — REGEX-0131, REGEX-0132, REGEX-0134, REGEX-0135: four refusals of valid patterns are repaired (`PGEN-REGEX-PCRE2-0070`, 2026-12-07)

**What downstream consumers must do.** Nothing, unless a consumer relied on one of these refusals. The release accepts patterns that PCRE2 compiles and that earlier releases refused. It refuses no pattern an earlier release accepted and moves no tree of one, under either profile; the schema stays `1`. One thing to know is the paragraph *Accepted now, where PCRE2 refuses*, below.

**Accepted now, as PCRE2 accepts it.**

- *A condition that tests recursion by name into a group called `R`, `R` followed by digits, or `DEFINE`* (`REGEX-0131`; refused by `1.1.111` to `1.1.114` under the default profile): `(?<R>b)(?(R&R)a)`, `(?(R&R)a)(?<R>b)`, `(?<R1>b)(?(R&R1)a)`, `(?<R12>b)(?(R&R12)a)`, `(?<DEFINE>b)(?(R&DEFINE)a)`. The condition is `{"kind":"recursion_named","name":"R"}`, the node any other name gets and the node `relaxed` returned before. The name must still be a group's under the default profile: `(?(R&nope)a)` is refused, and `(?(R&)a)` under both.
- *A condition that tests, by its bare name, a group named `R` followed by six or more significant digits* (`REGEX-0132`; the same releases, the default profile): `(?<R100000>b)(?(R100000)a)`, `(?(R100000)a)(?<R100000>b)`, `(?<R0100000>b)(?(R0100000)a)`, `(?<R4294967296>b)(?(R4294967296)a)`. The condition's value is the name, the string `"R100000"`, as for any bare name; with no group of that name the pattern is refused (`(b)(?(R100000)a)`). `R` with five significant digits or fewer is the recursion test, as before (and `REGEX-0133`, still open, is about that form).
- *A backslash before an underscore* (`REGEX-0134`; refused by every release measured, under both profiles): `\_`, `a\_b`, `[\_]`, `[\_-a]`, `[!-\_]`, `(?[ [\_] ])`, `(?<=\_)a`. `\_` returns `{"type":"escape","kind":"shorthand","char":"_"}`, the node of every punctuation escape. Under the default profile `\c_` is the control escape PCRE2 reads (`{"type":"escape","kind":"control","char":"_"}`); `relaxed` reads `\c_` as it did, the escape of `c` and then an underscore.
- *A class range that starts or ends with a backslash before a whitespace character* (`REGEX-0135`; refused by every release measured, under both profiles): `[\ -a]`, `[\ -\ ]`, `[\ -!]`, `[\t-\ ]`, `[\x20-\ ]`, `[a\ -z]`, `(?x)[\ -\ ]`, `[\ -~]`. `[\ -a]` returns the range `{"type":"class_range","start":" ","end":"a"}`, the very node of `[ -a]`.

**Still accepted, where PCRE2 refuses (ledger `REGEX-0137`, open).** `[!- ]`, a range out of order whose end is a space written bare, is accepted as in every release measured. The escaped spelling, `[a-\ ]`, `[!-\ ]`, `[\ -\t]` and `[\x21-\ ]`, which PCRE2 refuses with its error 108, stays refused in a class the compile-contract validator reads. It is newly ACCEPTED in two places where the validator does not read the class, `\(?[a-\ ]` (both profiles) and `(?[[a - \ ]])` (the default profile), which `1.1.114` refused with every range of that spelling: the paragraph of `REGEX-0137` in the conformance snapshot has the texts, and regex release `1.1.116` repairs both. The grammar reads those four since this release, because its order check does not read a whitespace endpoint, and the compile-contract validator behind the generated parser refuses them (`descending character class range`); a caller of the generated entry alone gets the grammar's verdict. The commit that logged `REGEX-0135` announced the four as accepted, the price of the repair: that was read on the interpreter, which runs no validator, and this release's own cycle corrected it. The repair of the bare spelling needs the engine (`ENGINE-UNIVERSAL-SERVICES.140`).

**No tree moves.** Over the oracle's 2,309 patterns, on the generated parsers: 1,823 patterns accepted by both under the default profile and 1,948 patterns accepted by both under `relaxed`, every tree byte-identical, and no verdict moved under either profile (the oracle holds none of the repaired patterns). Beside the oracle: the lock tests' texts through the debug probe (`probe_check_144.py`: accepted_now=12 accepted=27 refused=7 still_accepted=3 punctuation_checks=106 trees_read=18 not_as_declared=0); every tracked list, 20 lists and 983 texts, through `pcre2test` 10.47, the interpreter and the generated parser: no text is refused that PCRE2 compiles; `escapes/punctuation_escapes.txt` 50 of 51 as PCRE2 reads them (16 in release `1.1.114`), of which the grammar alone reads 46 and the compile validator refuses the other 4, ranges out of order, `extended_class/escapes.txt` 67 of 75 as PCRE2 reads them (66 in release `1.1.114`), `group_references/r_as_a_name.txt` 45 of 48 as PCRE2 reads them (33 in release `1.1.114`), `group_references/zero_and_lists.txt` 29 of 33 as PCRE2 reads them (28 in release `1.1.114`); the other 16 lists read as release `1.1.114` read them; the interpreter and the generated parser are apart on 5 rows (`escapes/code_point_value.txt` 1, `escapes/punctuation_escapes.txt` 4).

**The opt-out.** None: the release narrows nothing, and `rust/test_data/grammar_quality/regex_pcre2_relaxed_optouts_v0.tsv` keeps its 107 rows. `relaxed` gains the patterns of `REGEX-0134` and `REGEX-0135`, which it refused too.

**Measured.** The oracle tuple stays `2309/2254/55/0`. At seeds 0, 7 and 42, with no profile named and with each named: `total=336 proof=26 witness=310 UNKNOWN=0 fully_certified=true` under `pcre2` and `total=347 proof=27 witness=320 UNKNOWN=0 fully_certified=true` under `relaxed`; `sample_parse_failures=0` (spf=0) in each of the nine runs. Performance: -0.12 % against release `1.1.114`, on the geomean over the PCRE2 oracle's 2,309 patterns, with the two base sweeps 0.84 % apart: no measurable change. In instructions retired per parse: +0.018 % on the oracle's patterns without a backslash and -0.005 % on those with one. One condition on a bare name reads 17,972.5 instructions (17,950.1 in `1.1.114`), one `(?(R&n)…)` 20,458.8 (20,230.7).

**The ledger.** `REGEX-0131`, `REGEX-0132`, `REGEX-0134` and `REGEX-0135` (released). Open: `REGEX-0125` (a two-digit `\N` after a branch reset or under `n`), `REGEX-0129` for its part on `\x{…}` and `\o{…}`, the wrong trees `REGEX-0133` and `REGEX-0136` (the second in a release of its own), and `REGEX-0137`; the family's status stays `In Progress`.

## Release 1.1.114 / Contract 1.1.117 Highlights — REGEX-0130: two groups of one name are refused as PCRE2 refuses them (`PGEN-REGEX-PCRE2-0066`, 2026-12-02)

**What downstream consumers must do.** Look for patterns that give two groups one name. PCRE2 refuses them (its error 143) and so does the default profile from this release on, unless the option `J` was written before the second group or a branch reset `(?|…)` is open around it. A consumer that needs time selects `relaxed`, which reads each such pattern as `1.1.113` did, with the same tree.

**Refused now, as PCRE2 refuses it.** `(?<a>x)(?<a>y)`, in each spelling of a named group (`(?<a>…)`, `(?'a'…)`, `(?P<a>…)`) and wherever the second group stands: after the first, inside it (`(?<a>(?<a>x))`), in another alternative, in a `DEFINE` group. Names are compared as written: `(?<a>x)(?<A>y)` holds two names and is accepted. An option group that does not SET `J` changes nothing: `(?i)`, `(?^)`, `(?-J)`, `(?i-J)`.

**Still accepted, as PCRE2 accepts it.** A second group of the name after `J` was written, wherever `J` stands among the options to set (`(?J)(?<a>x)(?<a>y)`, `(?xJ)…`, `(?^J)…`, `(?aDJ)…`, `(?<a>x)(?J:(?<a>y))`), and inside a branch reset (`(?|(?<a>x)|(?<a>y))`).

**Still accepted, where PCRE2 refuses.** PCRE2 also ends `J` with the group it was set in and with `(?-J)`, compares the groups' numbers inside a branch reset, and refuses two names for one number (its error 165); this release asks none of the three, so `(?J:(?<a>x))(?<a>y)`, `(?J)(?<a>x)(?-J)(?<a>y)`, `(?|(?<a>x)|(b)(?<a>y))` and `(?|(?<a>x)|(?<b>y))` are still accepted (five cells of the oracle, kept in the table as defects; a group's number as PCRE2 counts it is `ENGINE-UNIVERSAL-SERVICES.135`).

**No tree moves.** Over the oracle's 2,309 patterns, on the generated parsers: 1,823 patterns accepted by both under the default profile and 1,948 patterns accepted by both under `relaxed`, every tree byte-identical; verdicts moved on 37 lines under the default profile and on none under `relaxed`. The name of a group is in the tree where it was, and an option group's `spec` is what it was: `J` is still the string `"J"` among the items to set.

**The opt-out.** `rust/test_data/grammar_quality/regex_pcre2_relaxed_optouts_v0.tsv` gains 37 rows, the cells this release narrowed, each with PCRE2's code 143. The oracle gate holds, on every run, that `relaxed` refuses nothing the default profile accepts and accepts every listed cell.

**Measured.** The oracle tuple reads `2309/2254/55/0` where it read `2309/2217/92/0`. At seeds 0, 7 and 42, with no profile named and with each named: `total=335 proof=26 witness=309 UNKNOWN=0 fully_certified=true` under `pcre2` and `total=346 proof=27 witness=319 UNKNOWN=0 fully_certified=true` under `relaxed`; `sample_parse_failures=0` (spf=0) in each of the nine runs. Performance: +0.37 % against release `1.1.113` on the same runtime, on the geomean over the PCRE2 oracle's 2,309 patterns, with the two base sweeps 0.40 % apart: no measurable change. In instructions retired per parse: +0.035 % on the oracle's patterns without a backslash and +0.214 % on those with one.

**The ledger.** `REGEX-0130` (released). `REGEX-0125` stays open (a two-digit `\N` after a branch reset or under `n`), and `REGEX-0129` for its part on `\x{…}` and `\o{…}`; the family's status stays `In Progress`.

## Release 1.1.113 / Contract 1.1.116 Highlights — REGEX-0128, and REGEX-0129 in part: `\N{U+hex}` is one node, and its value is a code point (`PGEN-REGEX-PCRE2-0065`, 2026-12-01)

**What downstream consumers must do.** Look for `\N{U+` in the patterns you give the default profile. **The TREE of such a pattern changes** (before and after, below): a consumer that walks escape nodes needs a case for `kind: "codepoint"`. A few texts change verdict (below). A consumer that needs time selects `relaxed`, which reads every such pattern as `1.1.112` did, verdict and tree, with one exception named below (a range the old range check refused for a wrong reason). The AST-dump schema stays `1`: the node is a new `kind` of the existing `escape` object, with the `digits` field that `hex` and `octal` already have.

**Why the tree had to change.** PCRE2 reads `\N{U+41}` as ONE character, the code point U+0041, in UTF mode (outside UTF mode it refuses the form, its error 193; the grammar does not know the mode and reads it). Every release up to `1.1.112` had no rule for the form. It read the shorthand `\N` (any character but a newline), then `{` as a literal, then **`U+` as the letter `U` with the quantifier `+`**, then `4`, `1` and `}` as literals. A consumer that built a matcher from that tree got a pattern that matches `x{UUU41}` and does not match `A`. No reading of the old tree gives the code point back, so the tree itself had to change; nothing else could repair it.

**Before and after, default profile** (the `pattern` value of the dump, abridged to the atoms):

| Pattern | Release `1.1.112` | Release `1.1.113` |
|---|---|---|
| `\N{U+41}` | six pieces: `{"char":"N","kind":"shorthand","type":"escape"}`, `"{"`, `"U"` with a quantifier `{min:1, max:null}`, `"4"`, `"1"`, `"}"` | one piece whose atom is `{"type":"escape","kind":"codepoint","digits":"41"}` |
| `a\N{U+41}+` | as above after `a`, and the final `+` quantifies the literal `}` | two pieces: `"a"`, then the code point node with the quantifier `{min:1, max:null}` |
| `[\N{U+41}]` | a class of seven members: the shorthand `N`, then `"{"`, `"U"`, `"+"`, `"4"`, `"1"`, `"}"` | a class of one member, the node |
| `[\N{U+41}-\N{U+5A}]` | a class of fifteen members, the `-` among them as a literal | a class of one member: `{"type":"class_range","start":<node 41>,"end":<node 5A>}` |

**The node.** `{type: "escape", kind: "codepoint", digits: <text>}`. `digits` is the hex text as written between `U+` and the closing brace: leading zeros are kept, the blanks PCRE2 allows inside the braces' edges are not part of it (`\N{ U+0041 }` gives `"0041"`). Its value is `u32::from_str_radix(digits, 16)`, and the grammar guarantees it is at most `10FFFF` and no surrogate (`D800` to `DFFF`). The node stands wherever an escape node could: a piece's atom, a class member, the `start` or `end` of a `class_range`, an operand of an extended class.

**Verdicts that change under the default profile**, each one PCRE2's own (asked of `pcre2test` 10.47 in UTF mode; the tracked lists are `docs/tasks/artifacts/regex_pcre2_fidelity/escapes/code_point_escape.txt` and `code_point_value.txt`):

- read now, refused by `1.1.112`: a blank or a tab after `{` or before `}` (`\N{ U+41 }`, `[\N{ U+41 }]`); the form in an extended class (`(?[\N{U+41}])`, `(?[ \N{U+41} | [b] ])`); a range from a code point to a later literal (`[\N{U+41}-z]`);
- refused now, read by `1.1.112` with the wrong tree: a value above `10FFFF` (`\N{U+110000}`, PCRE2's error 134) or a surrogate (`\N{U+D800}`, 173), which no PCRE2 library compiles in any mode; a range that descends (`[\N{U+5A}-\N{U+41}]`, error 108).

Unchanged: `\N`, `\N{3}`, `\N{2,3}` (the shorthand, with or without a quantifier); `\N{name}` and `\N{U+}` (refused as before); every form of `\x` and `\o`.

**One verdict moves under `relaxed` too, towards acceptance.** After an accepted parse, a check outside the grammar orders the endpoints of a class range. It sees the pattern's bytes and no profile, and it read `\N{U+7A}` as the letter `N`: `[a-\N{U+7A}]` was refused as descending, under both profiles. It now leaves a range with such an endpoint to the grammar. Under the default profile the grammar orders it by its code points; under `relaxed` the text is read (`[a-\N{U+7A}]`, `[z-\N{U+7A}]`), with relaxed's own reading of `\N` and the braces' text. Nothing that `relaxed` read is refused.

**Still accepted, where no PCRE2 library compiles.** `\x{…}` and `\o{…}` with a value wider than 32 bits are still accepted (`REGEX-0129`, open for that part): holding them inside those two rules made the generated parser build every hex and octal escape the slow way, so that part waits for a form that costs the others nothing. `\x{110000}` and `\x{D800}` are accepted on purpose: the 32-bit library compiles them outside UTF mode.

**No other tree moves.** Over the oracle's 2,309 patterns, on the generated parsers: 1,860 patterns accepted by both under the default profile and 1,948 patterns accepted by both under `relaxed`, every tree byte-identical, and no verdict moved. The oracle asks under default options and holds no pattern with `\N{U+`: the proof of this release is the two tracked lists and two tests (`regex_code_point_escape_is_read_whole_and_its_value_is_bounded`, `regex_parser_code_point_escape_is_one_node`).

**Measured.** The oracle tuple stays `2309/2217/92/0`. At seeds 0, 7 and 42, with no profile named and with each named: `total=330 proof=24 witness=306 UNKNOWN=0 fully_certified=true` under `pcre2` and `total=340 proof=25 witness=315 UNKNOWN=0 fully_certified=true` under `relaxed`; `sample_parse_failures=0` (spf=0) in each of the nine runs. Performance: -0.13 % against release `1.1.112` on the geomean over the PCRE2 oracle's 2,309 patterns, with the two base sweeps 0.30 % apart: no measurable change. In instructions retired per parse: -0.013 % on the oracle's patterns without a backslash and -0.009 % on those with one.

**The ledger.** `REGEX-0128` released. `REGEX-0129` released for `\N{U+…}` and open for `\x{…}` and `\o{…}`. `REGEX-0125` open. The family's status stays `In Progress`.

## Release 1.1.112 / Contract 1.1.115 Highlights — REGEX-0126, REGEX-0127: the escapes PCRE2 refuses and a `-` after `(?^` (`PGEN-REGEX-PCRE2-0063`, 2026-12-01)

**What downstream consumers must do.** Look for a backslash before a letter that is no escape in PCRE2, for the forms below, and for a `-` after `(?^`. PCRE2 refuses each and so does the default profile from this release on. A consumer that needs time selects `relaxed`, which reads each such pattern as `1.1.111` did, with the same tree.

**Refused now, as PCRE2 refuses it.** The escapes, in a pattern, in a class `[…]` and in an extended class `(?[…])`:

- `\j`, `\m`, `\q`, `\y`, `\I`, `\J`, `\M`, `\O`, `\T`, `\Y` (error 103): PCRE2 knows no such escape;
- `\o` not followed by `{` (error 155): the escape is `\o{101}`;
- `\x` with no hex digit after it (error 178): `\x41`, `\x4` and `\x{41}` are read as before;
- `\c` at the end of the pattern (error 102) or before a character outside ASCII (error 168);
- `\N{` that opens no quantifier: `\N{name}`, `\N{,}`, and in a class every `\N{…}` but `\N{U+hex}` (error 137); `\N`, `\N{4}`, `\N{2,3}` and `\N{,3}` are read as before.

And one form of the option reset:

- a `-` after `(?^`: `(?^-i)`, `(?^x-i)`, `(?^-i:a)` (error 194). After the reset PCRE2 reads options to set and no option to unset; `(?^)`, `(?^i)` and `(?^x:a)` are read as before.

**Still accepted, where PCRE2 refuses.** `\N{U+41}` outside UTF mode is still accepted, in a pattern and in a class (PCRE2's error 193): it is valid in UTF mode, and the grammar does not know the mode. A `DEFINE` group with two branches (`(?(DEFINE)a|b)`, error 154) is still accepted too: refusing it was built and measured, and it made every conditional slower (123 ns each over forty), so that cell stays in the divergence table.

**No tree moves.** Over the oracle's 2,309 patterns, on the generated parsers: 1,860 patterns accepted by both under the default profile and 1,948 accepted by both under `relaxed`, every tree byte-identical; verdicts moved on 21 lines under the default profile and on none under `relaxed`.

**The opt-out.** `rust/test_data/grammar_quality/regex_pcre2_relaxed_optouts_v0.tsv` gains 21 rows, the cells this release narrowed, each with PCRE2's code. The oracle gate holds, on every run, that `relaxed` refuses nothing the default profile accepts and accepts every listed cell.

**Measured.** The oracle tuple reads `2309/2217/92/0` where it read `2309/2196/113/0`; the class of the escapes is empty. At seeds 0, 7 and 42, with no profile named and with each named: `total=323 proof=24 witness=299 UNKNOWN=0 fully_certified=true` under `pcre2` and `total=334 proof=19 witness=315 UNKNOWN=0 fully_certified=true` under `relaxed`. Performance: -2.22 % against release `1.1.111` on the geomean over the PCRE2 oracle's 2,309 patterns, with the two base sweeps 1.15 % apart (the median of three runs that passed custody, of seven; all seven read between -4.60 % and -0.45 %). These are forms: no rule of this release carries a check, and each choice between the default profile's form and `relaxed`'s stands below the literal that tells the case, so that a pattern without that escape or that reset is read on the path it was. Three constructs have one form under each profile and go through a choice of two forms: `\N`, `\c` and the option reset `(?^…)`. In ns, `1.1.111` and then this release: `(?^i)a` 500 and 666, `\N` 291 and 375, `\N{3}` 459 and 666, `\cA` 292 and 375. The 16 other tiny patterns measured read within one tick of the timer (41.67 ns) of `1.1.111`.

**The ledger.** `REGEX-0126` (the escapes) and `REGEX-0127` (the option reset), both released. `REGEX-0128` is logged and OPEN: `\N{U+hex}` is accepted as the shorthand `\N` followed by the text `{U+hex}`, where PCRE2 in UTF mode reads one code point, and an extended class refuses it (`(*UTF)(?[\N{U+41}])`, which PCRE2 compiles); a consumer that compiles in UTF mode reads a tree without the code point. `REGEX-0125` stays open, and with it the family's status of `In Progress`.

## Release 1.1.111 / Contract 1.1.114 Highlights — REGEX-0123, REGEX-0124: a group number is written as PCRE2 writes one, a name in a condition names a group that exists, `\g` is no escape of its own (`PGEN-REGEX-PCRE2-0060`, 2026-11-30)

**What downstream consumers must do.** Look for patterns that write zero where it names no group, a signed zero, a group number of six significant digits or more, a condition on a group name that no group has, or `\g` as if it were a letter's escape. PCRE2 refuses them (its errors 115, 126, 161, 157, 219 and 142), and from this release the default profile (`regex_default`) refuses them too. The `relaxed` profile reads each as `1.1.110` did, with the same tree. No tree of an accepted pattern moves, and the schema stays `1`.

| Pattern | PCRE2 | `1.1.110` → `1.1.111`, default profile | `relaxed` |
|---|---|---|---|
| `(a)\g{1}`, `\g{01}(a)`, `(a)\g{-1}`, `\g{+1}(a)`, `(?0)`, `\g<0>`, `(?(R0)a)`, `(?<n>b)(?(n)a)`, `(?(n)a)(?<n>b)` | compiles | ACCEPT, the same tree | ACCEPT, the same tree |
| `\g{0}`, `\g0`, `(?(0)a)`, `(?1(1,0))()`: zero names no group there | error 115 | ACCEPT → **REJECT** | ACCEPT, as before |
| `x(?-0)y`, `(a)\g{+0}(b)`, `(a)(?(-0)b)`: a signed zero | error 126 | ACCEPT → **REJECT** | ACCEPT, as before |
| `\g6666666666`, `(?73591620449005828816)`, `((?(R8000000000)))`: six significant digits or more | error 161 | ACCEPT → **REJECT** | ACCEPT, as before |
| `(?(n)a)`, `(?(<n>)a)`, `(?('n')a)`, `(?(R&n)a)`, `(?(Rx)a)`: no group of that name | error 115 | ACCEPT → **REJECT** | ACCEPT, as before |
| `\g`, `a\gb`, `\g{3`, `\g{4df}`, `\g<5fg>`, `\g{A`: a `\g` that is no reference | errors 157, 219, 142 | ACCEPT → **REJECT** | ACCEPT, as before |
| `\1`, `(a)\2`, `(?1)`, `(?(1)a)`, `(a)\g{-2}`: a numbered group that does not exist | error 115 | ACCEPT, **still accepted** (below) | ACCEPT |

**The syntax of a group number (REGEX-0123, a NARROWING of the default profile).** The forms are `\gN`, `\g{N}`, the calls `(?N)`, `\g<N>`, `\g'N'`, the conditions `(?(N)…)` and `(?(RN)…)`, and an entry of a list of groups (`(?1(N,…))`, `(*scs:(N,…)…)`). PCRE2's manual (10.47, `pcre2pattern`) says "A signed number is a relative reference" and leaves the rest unsaid; each point was asked of `pcre2test` (331 texts in `docs/tasks/artifacts/regex_pcre2_fidelity/group_references/`):

- `-0` and `+0` are refused (error 126);
- zero is the whole pattern in a call (`(?0)`, `\g<0>`, `\g'0'`) and in `(?(R0)`; it names no group in `\g{0}`, `\g0`, `(?(0)` or a list (error 115);
- no more than five significant digits (65535 is PCRE2's highest group; error 161); leading zeros are read (`\g{01}`).

**A name in a condition (REGEX-0123).** `(?(<n>)…)`, `(?('n')…)`, `(?(n)…)` and `(?(R&n)…)` are held to the rule that `\k<n>` and `(?&n)` have followed since release `1.1.98`: a group of that name exists, before or after the condition. `DEFINE`, `R`, `R` with digits and `VERSION` with an operator are the condition's own words as before; `(?(Rx)…)`, `(?(R1x)…)` and `(?(VERSION)…)` name groups (`pcre2test`: error 115 without the group, compiled with it). **A success sample of this contract changes with it.** `named_recursion_conditional` in `rust/test_data/grammar_quality/regex_parser_integration_contract_v1.json` was `(?(R&word)a|b)` since release `1.1.6` (`REGEX-0010`): a condition naming a group the pattern does not hold, which PCRE2 refuses. It is `(?<word>a)(?(R&word)b|c)` from this release on, and the lists of accepted examples in this contract and in the user guide carry the new text. A consumer whose tests hold the old text gets a refusal under the default profile and the tree of `1.1.110` under `relaxed`.

**`\g` (REGEX-0124, a NARROWING of the default profile).** A `\g` followed by none of its forms was read as the escape of the letter `g`. PCRE2 has no such escape: `\g` alone is its error 157, a number or a name that does not end is 219 or 142. The letter leaves the default profile's escape letters and joins the six of `relaxed`. Inside a character class `[\g]` is a literal `g` in PCRE2 and stays one here.

**Tree changes — what an integrator must change: nothing.** On the oracle's 2,309 patterns, the generated parser of `1.1.110` against this one: 1,881 patterns accepted by both under the default profile and 1,948 accepted by both under `relaxed`, every tree byte-identical. A number is still `{"sign": [] | "+" | "-", "value": N}`, a name in a condition still a plain string, `(?(R)…)` still `{"kind":"recursion","group":[]}`.

**What is still accepted where PCRE2 refuses.** **A NUMBERED reference to a group that does not exist is still accepted** (`\1` with no group, `(a)\2`, `(?1)`, `(?(1)a)`, `(a)\g{-2}`; PCRE2's error 115; 29 rows of the divergence table). The check was built for this release and measured before it was set aside: asked once per reference at the end of the parse, it closed those rows with no tree moved, and it cost a parse 400 to 750 ns per reference, 8.4 % on the geomean of the oracle's patterns. An engine capability that asks it for the price of one number is owned by `ENGINE-UNIVERSAL-SERVICES.135`, with three cases a count cannot state today: `+N` as the Nth group after the reference, the shared numbers of a branch reset's alternatives, and the option `n`.

**How the grammar states it, and why that matters to an integrator's build.** As forms: no rule added here carries a gate, and the rules of a number carry no profile tag (a rule with any directive is entered through the engine's semantic transaction while it is active). The two rules that ask for a name are behind literal guards and are met only by a condition that names a group. The grammar has 17 rules more under the default profile (313 where it had 296) and 19 more under `relaxed` (324 where it had 305); the generated parser is 49.3 MB of Rust where release `1.1.110` had 46.7 MB.

**The top level alone reads an unterminated `\Q` (no verdict moves).** `\Q` with no `\E` quotes to the end of the pattern, so it is a piece of the top level or it is nothing: inside a group the group can never close, and PCRE2 prints error 114. The grammar read the form as a piece anywhere; the parser refused such a pattern further on, and the sample generator drew it. The top level keeps its rule, and a nested pattern reads the same pieces without that form (`inner_piece`). For a consumer nothing changes: the same patterns are accepted with the same trees, and no call is added on any path. For those who draw samples from the grammar: of 2,000 samples at fifty seeds the parser refused 16 on release `1.1.110` and 4 on this one (`REGEX-PCRE2-FIDELITY.4.8.1`; what is left is a top-level `\Q` that a later `\E` ends).

**The opt-out.** `rust/test_data/grammar_quality/regex_pcre2_relaxed_optouts_v0.tsv` gains 23 rows, the cells this release narrowed, each with PCRE2's code. The oracle gate holds, on every run, that PCRE2 refuses each, the default profile refuses each, and `relaxed` accepts each; and that `relaxed` refuses nothing the default profile accepts.

**Conformance.** `regex_pcre2_compile_oracle_gate`: `2309/2173/136/0` → `2309/2196/113/0`; 23 rows left the divergence table (113 remain, all false-accepts; the class of `\g` and name syntax is empty). Certificate coverage: At seeds 0, 7 and 42, with no profile named and with each named: `total=313 proof=23 witness=290 UNKNOWN=0 fully_certified=true` under `pcre2` and `total=324 proof=16 witness=308 UNKNOWN=0 fully_certified=true` under `relaxed`. `--lint-grammar`: 313 rules, 0 errors. **Performance** (`docs/tasks/artifacts/regex_pcre2_fidelity/perf_ab/`): against the preserved probe of `1.1.110`, pooled geomean over the oracle's 2,309 patterns 1110.96 → 1072.96 ns (-3.42 %), the two base sweeps 0.05 % apart; of the patterns whose verdict does not move, the 782 that hold a backslash -3.43 %, the 873 that hold `(?` -1.02 %, the 863 that hold neither -4.32 %; the 24 now refused 1,137 → 773 ns; the slowest pattern (line 1653) 855,625 → 831,250 ns; verdicts moved on the 24 lines alone. `REGEX-PERF-AB-ADJUDICATION: GREEN cells=2309 flips=24 over_bound=1 inherited=1 cand_max_other_ns=381542 pooled_delta_pct=-3.420`. The scaling table: an extended class of 800 operands 105.8 µs (107.6 µs in release `1.1.110`), an ordinary class of 800 members 118.4 µs (117.6 µs), 400 nested groups 3080.7 µs (3093.9 µs), a blank run of 800 10.0 µs (10.7 µs); that table was read four times, and the case of 800 operands twelve more times alone, a process each: alone it takes 105.3 µs (median; 104.3 to 106.8) against 98.6 (97.6 to 99.5) in release `1.1.110`, 6.8 % more, and 14.1 against 13.5 µs at 100 operands, with the same linear growth; in two of the four readings of the whole table one process read the family a quarter slower (130.0 and 130.1 µs, and release `1.1.110`'s own 108.0 to 111.2 in three of four), a variation from process to process that I did not explain.

## Release 1.1.110 / Contract 1.1.113 Highlights — REGEX-0122: an extended class `(?[…])` nests no deeper than PCRE2 allows (`PGEN-REGEX-PCRE2-0059`, 2026-11-30)

**What downstream consumers must do.** Nothing, unless a pattern nests more than 15 levels inside one extended class. PCRE2 refuses such a class (its error 207), and from this release the default profile (`regex_default`) refuses it too. The `relaxed` profile reads it as `1.1.109` did, with the same tree. The schema stays `1`.

| Pattern | PCRE2 | `1.1.109` → `1.1.110`, default profile | `relaxed` |
|---|---|---|---|
| 14 parentheses open around an escape or a POSIX token; 13 around a nested class | compiles | ACCEPT, the same tree | ACCEPT, the same tree |
| 15 parentheses open around an escape or a POSIX token; 14 around a nested class | error 207, nesting too deep | ACCEPT → **REJECT** | ACCEPT, as before |
| any number of groups side by side, `(?[ (\n)+(\n)+(\n) ])` | compiles | ACCEPT, the same tree | ACCEPT, the same tree |
| a class inside groups or lookarounds, however many | compiles | ACCEPT, the same tree | ACCEPT, the same tree |

**The bound (REGEX-0122, a NARROWING of the default profile).** PCRE2's limit is a constant of its source (`ECLASS_NEST_LIMIT`, 15, in `src/pcre2_compile.c` of 10.47); its manual does not state it. A parenthesis takes a level and so does a nested class, so 14 parentheses may be open around an escape or a POSIX token and 13 around a nested class. The count is the class's own: the groups and lookarounds a class stands in do not enter it, groups side by side inside it do not add up, and a class that has ended counts for nothing. Release `1.1.109` accepted any depth and said so; this release closes it.

**Tree changes — what an integrator must change: nothing.** No tree moves. `body` is the flat array it was: on the oracle's 2,309 patterns, the generated parser of `1.1.109` against this one, 1,904 patterns accepted by both under the default profile and 1,948 accepted by both under `relaxed`, every tree byte-identical. The bound is three marker rules in the grammar, each returning its own text (`(`, `)`, `[`), which is the string `body` held before.

**How the grammar states it, and why that matters to an integrator's build.** With scopes, which the engine serves to every grammar: the opening parenthesis opens a scope and the closing one closes it, and a parenthesis or a nested class may open only while fewer than 14 such scopes are open. No rule is added per depth and nothing is copied or recorded per parse, so a pattern with no extended class does not pay for the bound. Two other forms held the bound and were timed before this one: a family of rules per depth (about 1 % on every pattern of every kind; release `1.1.109`'s notes) and a count of facts behind a composed predicate (23 % on every pattern, because the predicate's definition was copied for each parse). For the released form the engine gained one built-in, the count of the open scopes of one kind, and one repair of its code generator (`ENGINE-UNIVERSAL-SERVICES.133`); neither moves another family's generated parser.

**The opt-out.** `rust/test_data/grammar_quality/regex_pcre2_relaxed_optouts_v0.tsv` gains 3 rows, the three cells this release narrowed, with PCRE2's code 207. The oracle gate holds, on every run, that PCRE2 refuses each, the default profile refuses each, and `relaxed` accepts each; and that `relaxed` refuses nothing the default profile accepts.

**Conformance.** `regex_pcre2_compile_oracle_gate`: `2309/2170/139/0` → `2309/2173/136/0`; 3 rows left the divergence table (136 remain, all false-accepts; none of the class `extended_class` is left). Certificate coverage at seeds 0, 7, 42, with no profile named and with each named: `total=296 proof=19 witness=277 UNKNOWN=0 fully_certified=true` under `pcre2` and `total=305 proof=15 witness=290 UNKNOWN=0 fully_certified=true` under `relaxed`, `sample_parse_failures=0` in each. `--lint-grammar`: 296 rules, 0 errors. No rule of `1.1.109` changes the form of its generated build (`--report-fusibility-census`: the same 259 rules in the same classes). **Performance** (`docs/tasks/artifacts/regex_pcre2_fidelity/perf_ab/`): against the preserved probe of `1.1.109`, pooled geomean over the oracle's 2,309 patterns 1096.56 → 1098.24 ns (+0.15 %), the two base sweeps 0.26 % apart: no measurable change; the 463 patterns that hold an ordinary class -0.42 %, the 1,803 without a class +0.13 %; the oracle's deepest extended class that PCRE2 compiles (line 7506, 14 levels in 178 bytes) 17,125 → 24,125 ns, with a scope opened and closed per parenthesis; the three now refused 17,555 → 13,847 ns; the slowest pattern (line 1653, 200 nested groups) 839,167 → 846,167 ns; verdicts moved on the 3 lines alone. It is the run that passed custody after 1 refused (a run whose two base sweeps part by more than 2.5 % is refused). `REGEX-PERF-AB-ADJUDICATION: GREEN cells=2309 flips=3 over_bound=1 inherited=1 cand_max_other_ns=385791 pooled_delta_pct=+0.154`. **The nesting, which was the one growth that was not linear** (`perf_ab/scale.py`): parentheses nested n deep around one operand: accepted at n=10 in 5.5 µs (1.8 µs in release `1.1.109`: a scope is opened and closed per parenthesis) and refused from n=20 on, at n=800 refused in 5.6 µs where `1.1.109` accepted it in 2616.1 µs; with an operand at each level, n=800 refused in 8.6 µs where `1.1.109` took 10039.0 µs. **A class with no parenthesis**: an extended class of 800 operands and no parenthesis reads in 107.0 µs (103.7 µs in release `1.1.109`; 160.2 µs before a literal guard was put in front of the gated marker, which was otherwise entered after every operator), and a nested class of 800 members in 106.2 µs (108.2 µs before).

## Release 1.1.109 / Contract 1.1.112 Highlights — REGEX-0120, REGEX-0121: the Perl extended class `(?[…])` is PCRE2's expression; a nested class is read as PCRE2 reads it; the body's shape does not move (`PGEN-REGEX-PCRE2-0058`, 2026-11-23)

**What downstream consumers must do.** Look for an extended class `(?[ … ])` that PCRE2 refuses: from this release the default profile (`regex_default`) refuses it too. The table lists the forms. A consumer that needs time asks for the `relaxed` profile, which reads each of them as `1.1.108` did, with the same tree. Nothing else is needed: the tree of every pattern accepted before and after is the same, byte for byte, and the schema stays `1`.

| Pattern | PCRE2 | `1.1.108` → `1.1.109`, default profile | `relaxed` |
|---|---|---|---|
| `(?[])`, `(?[ \n + () ])` | error 214, an empty expression | ACCEPT → **REJECT** | ACCEPT, as before |
| `(?[a])`, `(?[1])`, `(?[a-c])`, `(?[:graph:])` | error 216, a literal outside a nested class | ACCEPT → **REJECT** | ACCEPT, as before |
| `(?[ \n \t ])`, `(?[ [\n] \t ])`, `(?[ \n !\t ])` | error 213, two operands with no operator | ACCEPT → **REJECT** | ACCEPT, as before |
| `(?[^\n])`, `(?[ + \n ])` | error 209, an operator with no operand before it | ACCEPT → **REJECT** | ACCEPT, as before |
| `(?[(])`, `(?[(\n])`, `(?[\n)])` | errors 114 and 122, parentheses that do not balance | ACCEPT → **REJECT** | ACCEPT, as before |
| `(?[ [] ])`, `(?[ [z - a] ])`, `(?[ [[:foo:]] ])` | errors 122, 108 and 130: a nested class is an ordinary class with blanks skipped | ACCEPT → **REJECT** | ACCEPT, as before |
| `(?[ []] ])`, `(?[ [^]a] ])`, `(?[ [a[] ])`, `(?[ [\Qa\E] ])`, `(?[ \E \n ])`, `(?[ \Q\E \n ])` | compiles | REJECT → **ACCEPT** | REJECT → **ACCEPT** |
| `(?[\n])`, `(?[ [a] + \n ])`, `(?[ (\n) & !\d ])`, `(?[ [:alpha:] - [QW] ])` | compiles | ACCEPT, the same tree | ACCEPT, the same tree |

**The expression (REGEX-0120, a NARROWING of the default profile).** PCRE2 reads an expression inside `(?[ … ])` (`pcre2pattern`, PERL EXTENDED CHARACTER CLASSES). Its operands are escapes (`\n`, `\d`, `\p{L}`, `\x{41}`), POSIX tokens (`[:alpha:]`, `[:^alpha:]`), nested ordinary classes (`[a-z]`) and parenthesised expressions. The binary operators `&`, `|`, `+`, `-`, `^` stand between two operands, and the prefix operator `!` before one. Space and tab are skipped everywhere. A literal or a range outside a nested class is refused. Through `1.1.108` the body was read as a free run of characters, escapes and bracket pairs, so each of these was accepted. **One refusal of PCRE2's is not modelled.** PCRE2 nests no more than 15 levels inside an extended class (its error 207; an internal constant its manual does not document). The grammar reads the expression by plain recursion and does not count its depth: 15 parentheses open around an operand are accepted under both profiles, as before. The oracle's three such cells (lines 7512, 7514 and 7516 of `testinput2`) stay in the divergence table with this reason. A family of rules per depth holds the bound, and it was built and measured: it cost every pattern, of every kind, about 1 % of its parse time, and it was set aside.

**A nested class (REGEX-0121, a widening under both profiles).** A nested class is an ordinary class: a `]` right after its opening (and an optional `^`) is a member, a `[` inside it is a literal, a quoted run `\Q…\E` holds members. PCRE2 skips space and tab inside it too, which decides where it ends: `[ ]` is not a class of a blank but the opening of a class whose first member is `]`. An empty quote `\Q\E` and a stray `\E` are skipped between items. Through `1.1.108` a nested class that began with `]` was refused (the oracle's line 7411, its last false-reject).

**Tree changes — what an integrator must change: nothing for a pattern accepted before.** (The director's rule of 2026-11-23, `docs/decisions/project_regex_tree_change_needs_a_valid_reason_and_a_documented_handoff.md`.)

- **No tree moves.** `body` stays the flat array of `1.1.108`: strings, `escape` objects, and one `["[", [members…], "]"]` per nested class, in source order. Measured on the oracle's 2,309 patterns with the generated parser: 1,906 are accepted before and after under the default profile and 1,947 under `relaxed`, and every tree is byte-identical.
- **The patterns newly accepted have a tree for the first time.** They use the same vocabulary, with one new element, the quoted run:

  | Pattern | `body` |
  |---|---|
  | `(?[ []] ])` | `[" ", ["[", ["]"], "]"], " "]` |
  | `(?[ [^]a] ])` | `[" ", ["[", ["^", "]", "a"], "]"], " "]` |
  | `(?[ [a[] ])` | `[" ", ["[", ["a", "["], "]"], " "]` |
  | `(?[ [^ ] ] ])` | `[" ", ["[", ["^", " ", "]", " "], "]"], " "]` |
  | `(?[ [\Qab\E] ])` | `[" ", ["[", [["\\Q", "a", "b", "\\E"]], "]"], " "]`: the quoted run is one nested array |
  | `(?[ \E \n ])` | `[" ", "\\E", " ", {"type":"escape","kind":"shorthand","char":"n"}, " "]` |
  | `(?[ \Q\E \n ])` | `[" ", "\\Q\\E", " ", {"type":"escape","kind":"shorthand","char":"n"}, " "]` |

- **What a walker may rely on, before and after:** the strings of `body`, read in order with every array walked in order and every `escape` object rendered as its escape, are the source text between `(?[` and `])`. RGX's reader does exactly that (`reconstruct_typed_class_text`, read at RGX `f6e5acd`), so it needs no change for the new elements. A walker that classes each string of a nested class as a member must know two things: the blanks PCRE2 skips stay in the array as strings, and a `"^"` in the first place negates.
- **Why the shape was kept, and how.** A first candidate kept the free run behind a lookahead that held PCRE2's grammar; it moved no tree, and it failed the grammar's certificate, because the stimuli generator writes from the rules on the parsing path and drew `(?[])`. The released grammar has PCRE2's expression on the parsing path and still returns the flat array: its two rules return flat arrays, and an expression in parentheses is spliced between them (`docs/knowledge/a-flat-array-from-structured-rules-what-the-spread-operators-splice.md`). That takes two splices in one array, one for the inner expression and one for what follows it, which the code generator could not emit before this release (`ENGINE-UNIVERSAL-SERVICES.130`). A second candidate, written with one splice per array, passed the rest of the class down a chain of rules and copied it at every step: an extended class of 800 operands took 5.4 ms, and it was set aside for that. No form that would have nested the body was needed.
- **The check that holds it:** `regex_ast_shape_contract_gate` (the manifest gains the new rules' entries; no entry of `1.1.108` leaves) and three lock tests in `rust/src/parser_registry.rs`.

**The opt-out.** `rust/test_data/grammar_quality/regex_pcre2_relaxed_optouts_v0.tsv` gains 22 rows, one per cell this release narrowed, each with PCRE2's code. The oracle gate holds, on every run, that PCRE2 refuses each, the default profile refuses each, and `relaxed` accepts each; and that `relaxed` refuses nothing the default profile accepts.

**Conformance.** `regex_pcre2_compile_oracle_gate`: `2309/2147/161/1` → `2309/2170/139/0`; 23 rows left the divergence table (139 remain, all false-accepts, three of them the nesting limit above; no false-reject is left). Over the oracle's 2,309 patterns the verdict moved on those 23 lines alone under the default profile, and on line 7411 alone under `relaxed`. Certificate coverage at seeds 0, 7, 42: `total=293 proof=19 witness=274 UNKNOWN=0 fully_certified=true` under `pcre2` and `total=302 proof=15 witness=287 UNKNOWN=0 fully_certified=true` under `relaxed`, `sample_parse_failures=0` in each. `--lint-grammar`: 293 rules, 0 errors. The duality gate has no new signature. No rule of `1.1.108` changes the form of its generated build (`--report-fusibility-census`: 97 barrier, 107 value-licensed and 33 node-locked rules before; the same 237 in the same classes after, with 22 new rules). **For an integrator's build:** the generated parser is 46.6 MB of Rust where it was 38.8 MB; the debug build of the crate peaked at 10.0 GB here. **Three changes of the engine ride this release** and move no other family's generated parser (eleven of eleven generated files re-derive byte-identically; the regex file alone moves, by its grammar): an array of a return annotation may hold more than one flatten-spread `**` (`ENGINE-UNIVERSAL-SERVICES.130`); the sample generator writes no blank between two tokens of a grammar in which no terminal skips layout (`.131`: it drew `(?x a:)`, which this parser and PCRE2 refuse); and the certificate, asked with no profile, is asked under the grammar's declared default profile (`.132`). **Performance** (`docs/tasks/artifacts/regex_pcre2_fidelity/perf_ab/`): against the preserved probe of `1.1.108`, pooled geomean over the oracle's 2,309 patterns 1107.08 → 1099.89 ns (-0.65 %), the two base sweeps 1.90 % apart: no measurable change; the 463 patterns that hold an ordinary class -0.42 %, the 1,803 without a class -0.69 %. An extended class itself costs more to read than the free run did: of the oracle's 43, the 8 accepted before and after +133.46 % as a group (the deepest, line 7506, 14 levels in 178 bytes: 4,250 → 17,167 ns), the 22 now refused -32.80 % (a refusal ends early); the slowest pattern (line 1653, 200 nested groups) 834,666 → 841,209 ns; verdicts moved on the 23 lines alone. `REGEX-PERF-AB-ADJUDICATION: GREEN cells=2309 flips=23 over_bound=1 inherited=1 cand_max_other_ns=385292 pooled_delta_pct=-0.649`. **How the time grows with the class** (`perf_ab/scale.py`, the same two probes): an extended class of n operands reads in 13.2 µs at n=100 and 100.1 µs at n=800 (7.6 times for 8 times the length; release `1.1.108`, which read a free run, 6.2 and 46.2 µs); a nested class of n members 13.6 and 103.2 µs (3.0 and 19.3 µs before), where an ordinary class of 800 members takes 117.2 µs. **The nesting depth is the exception:** parentheses nested n deep around one operand read in 45.9 µs at n=100 and 2,442 µs at n=800 (53 times for 8 times the depth: each level copies the array of the level inside it; 3.9 and 27.2 µs before); at 15 levels, PCRE2's limit, about 3 µs; for scale, ordinary groups nested 200 deep take 805 µs in this parser and 815 µs in the one before. PCRE2 refuses more than 15 levels and this release does not yet: the three open cells named above own that growth too.

## Release 1.1.108 / Contract 1.1.111 Highlights — REGEX-0117, REGEX-0118, REGEX-0119: PCRE2's own boundary of a POSIX bracket token; `[:x:]` where a class would open is refused by default (error 112; `relaxed` keeps it); invisible items between a condition's callout and its assertion (behavior-CHANGING; grammar-owned; found by the PCRE2 oracle, `ROUTED-IN-5` part 3)

Three changes, each the reading PCRE2 has (`pcre2test` under default options). Two widen what is accepted, under both profiles. One narrows the default profile and leaves the `relaxed` profile as it was.

| Pattern | `1.1.107` → `1.1.108`, default profile (= PCRE2) | `relaxed` |
| --- | --- | --- |
| `[:a[:abc]b:]`, `[[:\\](?'abc')[a:]` (the oracle's lines 3444, 4736) | REJECT → **ACCEPT** | REJECT → **ACCEPT** |
| `[x[:foo]bar:]y]`, `[[:al[:alpha:]]`, `[a[:]b:]`, `[[.a\\].]]`, `[[=a\\]=]]` | REJECT → **ACCEPT** | REJECT → **ACCEPT** |
| `((?(?C'')\Q\E(?!((?(?C'')(?!X=X));=)r*X=X));=)` (line 5387), `(?(?C1)\Q\E(?=a)b)`, `(?(?C'')\E(?=a)b)` | REJECT → **ACCEPT** | REJECT → **ACCEPT** |
| `[:x:]` (line 913), `[:alpha:]`, `[:a-z:]`, `a[:x:]b` | ACCEPT → **REJECT** (PCRE2 error 112) | ACCEPT == ACCEPT (the tree of `1.1.107`) |
| Control: `[[:foo:]]`, `[[:a\]b:]]`, `[[.a.]]`, `[.a.]` | REJECT == REJECT (errors 130, 113) | REJECT == REJECT |
| Control: `(?(?C1)\Qa\E(?=a)b)`, `(?(?C1)(?C2)(?=a)b)` | REJECT == REJECT (error 128) | REJECT == REJECT |
| Control: `[[:alpha:]]`, `[:x]`, `[^:x:]`, `(?(?C1)(?=a)b)` | ACCEPT == ACCEPT (AST byte-identical) | ACCEPT == ACCEPT |

**The token's boundary (REGEX-0117, a widening).** A `[` followed by `:`, `.` or `=` is a POSIX-syntax item only where PCRE2's `check_posix_syntax` says so (`src/pcre2_compile.c` of 10.47, line 2506): scanning from the character after that terminator, a backslash before `]` or before a backslash skips both, an unescaped `]` or a nested opener with the same terminator means "no token", and the terminator followed by `]` ends the token. Through `1.1.107` the grammar's `:` scan ran to the first `:]` across anything (its own comment recorded the bound), and the `.` / `=` scans crossed a `]` that follows `\\`. The grammar now has one scan for the three (`class_posix_token_tail` beside `class_bracket_token_tail`), and the validator's span scanner (`scan_posix_class`) is the same function.

**Error 112 (REGEX-0118, a NARROWING of the default profile).** Where a class would open, a `[` followed at once by a `:…:]` token is no class: "POSIX named classes are supported only within a class" (`src/pcre2_compile.c`, line 3934). Through `1.1.107` it was a class of the members `:`, `x`, `:`. **A consumer whose pattern has this shape gets a refusal from `1.1.108` on under the default profile (`regex_default`).** The pattern was never a POSIX class: write `[[:alpha:]]` for the class, or `[x:]` for the literal members. A consumer that needs time asks for the `relaxed` profile, which reads the pattern as `1.1.107` did, with the same tree (`char_class`'s fourth alternative, which passes under `relaxed` alone). The oracle gate holds that opt-out: `rust/test_data/grammar_quality/regex_pcre2_relaxed_optouts_v0.tsv`.

**The condition's invisible items (REGEX-0119, a widening).** PCRE2 skips an empty quote `\Q\E` and a stray `\E` wherever it reads the next item, between a condition's callout and the assertion that must follow it too. `condition_callout_assertion` reads `zero_width*` there. The items are not kept in the tree; `callout` and `assertion` are as before.

**Tree shapes.** No shape moves. Of the oracle's 2,309 patterns, the 1,925 that both releases accept under the default profile have byte-identical trees (1,944 under `relaxed`). The shape manifest gains two entries (`char_class`'s fourth alternative, of the same shape as the third, and the gated rule's `true`, a value no rule reads) and two position numbers move (`body: $4`, `assertion: $4`). **Schema stays `1`.**

**Conformance.** `regex_pcre2_compile_oracle_gate`: `2309/2143/162/4` → `2309/2147/161/1`, its mismatches held case by case (four rows left the table); `REGEX-ORACLE-RELAXED: OK … refused_by_relaxed_alone=0 optouts=1`. Certificate coverage at seeds 0, 7, 42: `total=270 proof=10 witness=260 UNKNOWN=0 fully_certified=true` under `pcre2` (269 rules before: the scan is new) and `total=278 proof=11 witness=267 UNKNOWN=0 fully_certified=true` under `relaxed` (276 before), no sample parse failure. **Performance** (`docs/tasks/artifacts/regex_pcre2_fidelity/perf_ab/`, the RGX-0078 protocol): against a probe built from the commit before this release, the pooled geomean over the oracle's 2,309 patterns moves +0.28 % (1100 → 1104 ns). **The performance statement of 2026-07-21 needs two corrections, neither caused by this release.** (1) The oracle corpus held 2,189 patterns then and holds 2,309 since its reader was corrected (`PGEN-REGEX-PCRE2-0053`); one of the added patterns, 200 nested groups over eight lines, takes 0.84 ms (0.81 ms on the probe of `1.1.106`), over the 425,000 ns stated as the corpus maximum's guardrail. On every pattern the campaign measured the guardrail holds (slowest 387,750 ns). From this release the guardrail is read cell by cell. (2) On the same 2,309 patterns the parser of `1.1.107` reads between 4.2 % and 4.3 % slower than `1.1.106`'s; no sweep ran between those releases. Both are owned by leaf `RGX-0078.9`. Until this release the `relaxed` profile was exercised by a few unit tests alone; the oracle gate runs every cell under it now.

## Release 1.1.106 / Contract 1.1.109 Highlights — REGEX-0115: the backspace escape `\b` inside the Perl extended class `(?[...])` ACCEPTS again (a rejects-valid REGRESSION fix — behavior-CHANGING; grammar-owned; downstream report `PGEN-RGX-0089`)

The **backspace escape `\b` inside a Perl extended character class `(?[...])`** — bare (`(?[\b])`) or in a nested ordinary bracket (`(?[[\b]])`) — now **ACCEPTS** again and produces the class-context escape node `{"char":"b","kind":"shorthand","type":"escape"}` in the extended-class `body`, exactly the pre-`1.1.82` shape and byte-parity with what ordinary-class `[\b]` produces. PCRE2 10.47 accepts both forms and matches U+0008.

**The regression** (downstream `PGEN-RGX-0089`; present `1.1.82` → `1.1.105`): release `1.1.82` (`REGEX-PCRE2-FIDELITY.3.13`) re-spelled `simple_escape`'s letter component as a positive enumeration that deliberately drops the escape-anchor letters (`A B G K Z b z`) — sound at pattern-body level, where those spellings are anchors owned by the `anchor` rule (and where it fixed quantified-anchor rejection, err 109). But `extended_class_element` routes escapes through the generic body `escape` rule, where `anchor` is unreachable — so `\b` inside `(?[...])` lost its only derivation. `\b` was the SOLE regressed escape in the extended-class family (RGX probed the family exhaustively; confirmed upstream).

| Pattern | Verdict (before → `1.1.106`) = PCRE2 10.47 |
| --- | --- |
| `(?[\b])` | REJECT → **ACCEPT** (matches `\x08`) |
| `(?[[\b]])` | REJECT → **ACCEPT** (matches `\x08`) |
| `(?[\a \| \b \| \e \| \f])+` (the shipped RGX fixture body) | REJECT → **ACCEPT** |
| `(?[\b])*` | REJECT → **ACCEPT** |
| Control: `(?[\B])` `(?[\A])` | REJECT == REJECT (unchanged; PCRE2 err 107 "escape sequence is invalid in character class") |
| Control: `[\b]` (ordinary class) / `x\b` (body anchor) | ACCEPT == ACCEPT (AST byte-identical) |
| Control: `\b*` (quantified body anchor) | REJECT == REJECT (unchanged; err 109 — the `1.1.82` fix this release does NOT regress) |

**The fix (grammar tier).** A dedicated positive branch `extended_class_backspace_escape = "\\b" -> {type: "escape", kind: "shorthand", char: "b"}` on `extended_class_element` restores the PCRE2 class-context dual meaning of `\b` for extended classes ONLY (body-level `\b` stays an anchor). Positive spelling per the `.3.13` generation-faithfulness law, so the branch is generated and witnessed: cert coverage grows `268→269` rules, `UNKNOWN=0 fully_certified=true spf=0` at seeds 0/7/42. **Conformance:** local `pcre2test` 10.47 oracle matrix (9 cells, table above); `regex_pcre2_compile_oracle_gate` tuple byte-identical `2189/1879/262/48` (the fixed corpus has no extended-class-`\b` cell — this regression is exactly the class the grammar-derived stimuli apparatus cannot surface, see the rejects-valid blind-spot note in the PGEN repo); every still-accepted AST byte-identical; **AST-dump schema stays `1`**. Regression-lock test `regex_parser_pgen_rgx_0089_extended_class_backspace_escape_accepts` (rust/src/embedding_api.rs) pins the full matrix. **Action for downstream (RGX):** re-pin and re-enable the two extended-class fixture surfaces; no walker change needed (the node shape is the pre-`1.1.82` one your fixtures were written against).

## Release 1.1.104 / Contract 1.1.106 Highlights — REGEX-0113: relative-zero scan-substring capture reference now REJECTS (a genuine accepts-invalid correction — behavior-CHANGING; validator-owned)

A **RELATIVE scan-substring capture reference of value zero** — `(*scs:(+0)…)` or `(*scs:(-0)…)`, including leading-zero forms like `(*scs:(+00))` — now **REJECTS** (`E_PARSE_FAILURE`; PCRE2 10.47 err 126 "a relative value of zero is not allowed"). The released validator ACCEPTED-invalid these: it resolved `+0` to `prior_count` and `-0` to `prior_count + 1` and only rejected an out-of-range or literally-zero *resolved* index — it had no guard on the relative reference **value** itself being 0.

| scan-substring ref | Example | Verdict (before → `1.1.104`) = PCRE2 10.47 |
| --- | --- | --- |
| relative `+0` | `()(*scs:(+0)a)` | ACCEPT → **REJECT** (err 126) |
| relative `-0` | `()(*scs:(-0)a)()` | ACCEPT → **REJECT** (err 126) |
| relative leading-zero `+00`/`-00` | `()(*scs:(+00)a)` `()(*scs:(-00)a)()` | ACCEPT → **REJECT** (err 126) |
| mixed list with a `+0` item | `()(*scs:(1,+0)a)` | ACCEPT → **REJECT** (err 126) |
| Control: absolute `0`/`00` | `(a)(*scs:(0)x)` `(a)(*scs:(00)x)` | REJECT == REJECT (unchanged; err 115) |
| Control: nonzero absolute/backward/forward | `(a)(*scs:(1)x)` `(a)(*scs:(-1)x)` `(*scs:(+1)a)(b)` `(a)(*scs:(01)x)` | ACCEPT == ACCEPT (unchanged) |

**Scope note.** This is a **validator-tier** correctness fix (a single guard in `regex_compile_validation.rs::validate_scan_substring_capture_refs`): scan-substring **numeric** references stay validator-owned. The grammar migration of the numeric refs is **deferred to `REGEX-PCRE2-FIDELITY.4.7.c`**: a sign-split creates scs-specific `+N`/`-N` rules the stimulus generator cannot witness soundly — sound scs generation is absolute-only (the value-draw draws `1..=prior_count`), so descent generates unsound `+N` (an spf spike) while whole-render-replace leaves the signed rules `UNKNOWN` (a `fully_certified` regress). Forward `+N` is the exact blocked class of `.4.7.c` (it needs a forward/suffix-count primitive the reach-driver cannot synthesize). **Conformance:** `pcre2test` 10.47 oracle (err 126); regex cert-coverage `UNKNOWN=0 fully_certified=true spf=0` at seeds 0/7/42 (grammar byte-unchanged); AST-dump schema stays `1`. **Action for downstream (RGX):** a relative-zero scan-substring reference is PCRE2-invalid — match on the diagnostic **code** (`E_PARSE_FAILURE`), not message text.

## Release 1.1.103 / Contract 1.1.105 Highlights — REGEX-0098: named-reference UNKNOWN-name reject is now GRAMMAR-owned (a genuine accepts-invalid correction — behavior-CHANGING; the FIRST consumer of the `phase: final` primitive)

A named reference to a group name defined **NOWHERE** in the pattern now **REJECTS** (`E_PARSE_FAILURE`; PCRE2 10.47 err 115 "reference to non-existent subpattern"), while a **legal FORWARD reference** (the definition appears LATER than the reference) still **ACCEPTs**. This closes the `REGEX-0098` accepts-invalid gap the two "Known deferred (`.3.22`)" notes below promised would land in `1.1.x`.

| Reference form | Example (unknown name `zzz`) | Grammar+released verdict (before → `1.1.103`) = PCRE2 10.47 |
| --- | --- | --- |
| `\k<name>` / `\k'name'` / `\k{name}` | `\k<zzz>` `\k'zzz'` `\k{zzz}` | ACCEPT → **REJECT** (err 115) |
| `(?P=name)` (Python backref) | `(?P=zzz)` | ACCEPT → **REJECT** (err 115) |
| `\g{name}` (braced) | `\g{zzz}` | ACCEPT → **REJECT** (err 115) |
| `(?&name)` / `(?P>name)` / `\g<name>` / `\g'name'` (subroutine) | `(?&zzz)` `(?P>zzz)` `\g<zzz>` `\g'zzz'` | ACCEPT → **REJECT** (err 115) |
| Control: define-then-ref / **forward** ref / subroutine ref / forward `\g{}` | `(?'aa'x)\k<aa>` `\k<aa>(?'aa'x)` `(?<a>x)(?&a)` `(?&a)(?<a>x)` `\g{a}(?<a>x)` | ACCEPT == ACCEPT (unchanged) |
| Control: every NUMERIC form | `(a)\1` `(a)(b)\g<2>` `(a)(?1)` | ACCEPT == ACCEPT (unchanged) |

**How.** Encoded purely in `grammars/regex.ebnf` (no engine/Rust logic change — only the two `embedding_api.rs` release-version constants) as the FIRST consumer of the `phase: final` whole-input deferred-obligation `@predicate` (`FINAL-PHASE-PREDICATE`): each named reference enqueues a `has_fact(regex_defined_capture_name, $ref)` obligation at rule-commit, discharged once at whole-input parse completion against the complete group-name inventory (order-independent ⇒ forward references pass). A two-kind fact split (`regex_defined_capture_name` parse-inventory on the shaped group rules vs `regex_capture_name` gen-draw on the bare capture name) keeps generation duality-clean, and the named forms are peeled into homogeneous rules so the gate binds every named branch and never the numeric siblings. `view: shaped` on the gate is load-bearing for the multi-branch rules.

**Conformance:** `.3.22` oracle matrix (`pcre2test` 10.47) **17/17**; named-ref CORPUS parity (102 `testinput2` named-ref cells, released `1.1.103` probe) — 66/67 expected-accept correctly ACCEPT (the lone expected-accept reject is the pre-existing `\x{z}` invalid-hex divergence, unrelated to named refs), all 14 residual false-accepts out-of-scope (numeric/unterminated/malformed-name/duplicate-name/`\K`-in-`DEFINE`/subroutine-call-with-arg), **ZERO new false-rejects**; `regex_pcre2_compile_oracle_gate` bounds remain satisfied (non-named-ref cells provably untouched — `false_reject` stays `48`, `false_accept` decreases, `match` increases; the full 2189-case sweep is bounded by pre-existing catastrophic-backtracking corpus cells, a SPEED-phase item, so the named-ref subset was verified directly). regex cert-coverage **UNKNOWN 2→0 `fully_certified=true`** at seeds 0/7/42 (witness 256→258); `ast_shape_contract` regex aligned=4 drift=0 (inventory 236→238, accepted-AST byte-identical — `view` is a predicate, not a return-shape); `parse_harness_equivalence_gate` regex byte-identical (the certified interpreter honors `view: shaped`); `duality_hunt_gate` no new/vanished signature. AST-dump schema stays `1`. Verdicts verified string-by-string against `pcre2test` 10.47.

**Action for downstream (RGX): the deferred `.3.22` item is now closed — you MAY rely on PGEN rejecting an unknown-name named reference.** All nine unknown-name spellings now reject; the legal forward reference `\k<aa>(?'aa'x)` still accepts; the NUMERIC `\g1`/`\1` N<10 Non-Goal (REGEX-0083/0086) is untouched. Continue matching on the diagnostic **code** (`E_PARSE_FAILURE`), never message text.

## Release 1.1.102 / Contract 1.1.104 Highlights — REGEX-0112: PCRE2 start-option POSITION is now GRAMMAR-owned (behavior-NEUTRAL validator→grammar migration + validator-check DELETION)

A mis-positioned PCRE2 start option (a `(*UTF)`/`(*CRLF)`/`(*LIMIT_HEAP=…)`-class option not in the leading contiguous start-option run — e.g. `a(*CR)b`, `((*CRLF)a)`, `a(*LIMIT_HEAP=500)`) rejects `E_PARSE_FAILURE` (PCRE2 10.47 err 160). **Behavior-NEUTRAL** at the released `--parse` surface (the out-of-band validator's `is_start_option_position` already rejected the same set); the reject moved validator→grammar via a purely-structural distinguished entry chain (`entry_alternation`/`entry_alternative`/`entry_concatenation` admitting a leading `start_option_piece+` only), so the position rule costs nothing on the parse hot path AND the stimuli generator cannot emit a mis-positioned start option (duality closed by construction). The standalone validator check `find_invalid_verb_construct` + `is_start_option_position` were deleted same-slice. Details: ledger `REGEX-0112`, `REGEX-PCRE2-FIDELITY.4.8`. (This section back-fills the highlights the `1.1.102` release shipped without.) **Action for downstream (RGX): none** — verdicts and every accepted AST are byte-identical to `1.1.101`.

## Release 1.1.101 / Contract 1.1.103 Highlights — REGEX-0111: `\K`-in-lookaround is now GRAMMAR-owned (behavior-NEUTRAL validator→grammar migration + validator-check DELETION)

**Bug ledger:** `REGEX-0111` — internal, `REGEX-PCRE2-FIDELITY.4.10`. **A behavior-NEUTRAL validator→grammar migration** (the sibling class of `REGEX-0101`/`0108`/`0109`), with a standalone validator-check deletion. PCRE2 forbids `\K` inside any lookaround body — `pcre2test` 10.47 rejects `(?=a\Kb)`, `(?!…)`, `(?<=…)`, `(?<!…)`, `(?*…)`, `(?<*…)`, and every alpha form (`(*pla:…)`…) with error 199 *"\K is not allowed in lookarounds"*, **including** when the `\K` is nested inside a group inside the lookaround (`(?=a(b\Kc))`, `((?=x\Ky))`). The released parser already REJECTED all of these — but via the **out-of-band host validator** `find_invalid_keep_out_escape_in_lookaround`, while the GRAMMAR alone ACCEPTED them (`\K`/`keep_out` was an ungated `anchor` branch): a single-source-of-truth hole. This slice migrates the reject **into `grammars/regex.ebnf`** and DELETES the standalone validator check, so the EBNF is the single source of truth. The released parser's accept/reject verdict is **unchanged**; only the owning layer moved.

**What changed.** This is inherently CONTEXTUAL (`\K`'s legality depends on an ENCLOSING lookaround that can be several groups up), so it is gated by the parser-agnostic scope-ancestry `@predicate not_in_scope_kind(lookaround)` (`SCOPE-CONTEXT-PREDICATE.1`) — TRUE iff no currently-open scope, the innermost frame *or any ancestor*, is a lookaround. Each of the 7 lookaround rules gains an OPEN-MARKER rule (`lookahead_pos_open = "(?="`, …, `alpha_lookaround_open = "(*" alpha_lookaround_name ":"`) carrying `@open_scope: {kind: lookaround}` (the marker matches just the opener, since `@open_scope` fires as an effect *after* the rule body — the proven `capture_open` idiom) + `@close_scope: {kind: lookaround}` on the outer rule; `\K` is extracted from `anchor` into a `keep_out` rule carrying the predicate. This is the **first GRAMMAR consumer** of the scope-tree `@open_scope`/`@close_scope` directives and of `not_in_scope_kind` (landed source-only in `PGEN-SCP-0001`).

| Rule | Example | Grammar verdict (before) | Grammar verdict (`1.1.101`) = PCRE2 10.47 | Released `--parse` (before → `1.1.101`) |
|---|---|---|---|---|
| **`\K` inside a lookaround body — every form + nesting (err 199)** | `(?=a\Kb)` · `(?!a\Kb)` · `(?<=a\Kb)` · `(?<!a\Kb)` · `(?*a\Kb)` · `(?<*a\Kb)` · `(*pla:a\Kb)` · `(?=a(b\Kc))` · `((?=x\Ky))` | ACCEPT (`\K` an ungated anchor) | **REJECT** | REJECT → REJECT (**neutral** — the validator already rejected) |
| `\K` outside any lookaround (unchanged) | `a\Kb` · `\Kword` · `(?>a\Kb)` · `(a\Kb)` · `(?:a\Kb)` · `(?<name>a\Kb)` | ACCEPT | ACCEPT | ACCEPT → ACCEPT |
| `\K` AFTER a closed lookaround (unchanged) | `(?=ab)\K` · `(?<=ab)\Kc` · `(*pla:ab)\K` · `a(?=b)\Kc` | ACCEPT | ACCEPT | ACCEPT → ACCEPT |

**Conformance:** `regex_pcre2_compile_oracle_gate` (`pcre2test` 10.47) — byte-identical `2189/1867/274/48` (the `\K`-in-lookaround cells are not in the corpus ⇒ corpus-invisible; probe recompiled fresh with the validator deletion). regex cert-coverage `259/259 UNKNOWN=0 fully_certified=true` at seeds 0/7/42 (251→259: +8 WITNESSED rules — 7 lookaround open-markers + `keep_out`), `--lint-grammar` 0 errors (259 rules), `duality_hunt_gate` 9 lanes no new/vanished signature (the store-aware generator never emits `\K`-in-lookaround), `parse_harness_equivalence_gate` regex byte-identical (11 certified grammars — the interpreter reproduces the new scope-gated parse), `ast_shape_contract` 4 aligned / drift=0 (inventory 225→232; accepted-AST shape byte-identical), `parse_harness_combinator_gate` 2/2 + `parse_harness_semantic_gate` 2/2, 37 remaining `regex_compile_validation` unit tests green, `metadata_is_stable` at `1.1.101`/`1.1.103`. AST-dump schema stays `1` (the marker's output is discarded by each parent's `-> {…, body: $2}`, so every accepted lookaround AST is byte-identical). Grammar verdicts verified string-by-string against `pcre2test` 10.47 via `rust/tests/regex_keep_out_in_lookaround_grammar_migration.rs` (19 reject + 16 accept cells).

**Action for downstream (RGX): none required.** The released parser's verdicts and every accepted AST are byte-identical to `1.1.100` — `\K` inside a lookaround still REJECTs (`E_PARSE_FAILURE`), `\K` everywhere else still ACCEPTs. The only change is internal: the reject moved from the out-of-band validator into the grammar, and the standalone validator check was deleted. Continue matching on the diagnostic **code**, never message text.

## Release 1.1.100 / Contract 1.1.102 Highlights — REGEX-0110: collating-element / equivalence-class bracket-tokens are now GRAMMAR-owned (a genuine accepts-invalid correction — NOT behavior-neutral)

**Bug ledger:** `REGEX-0110` — internal, `REGEX-PCRE2-FIDELITY.4.12`. **A genuine released-parser accepts-invalid correction (NOT a validator→grammar migration).** A POSIX collating-element `[.….]` or equivalence-class `[=…=]` bracket-token inside a character class is REJECTED by PCRE2 — err 113 "POSIX collating elements are not supported" as a standalone / member / range-LEFT token, and err 150 "invalid range in character class" as a range-RIGHT endpoint (the `-` triggers the range error first). The released parser ACCEPTED all of these at BOTH layers: `class_literal` (via `class_safe_special`) reads a class `[` as a literal `0x5B`, so a `[.`/`[=` token decomposed into a `[` member plus the surrounding `.`/`a`/`=` literal members, and neither the grammar NOR the out-of-band `validate_regex_compile_contract` ever recognised the token (unlike the class-range holes `REGEX-0107`/`0108`/`0109`, where the validator did reject — here it was a single-source-of-truth DOUBLE hole). This slice adds a grammar recognizer, so every collating/equivalence token now REJECTs (`E_PARSE_FAILURE`), PCRE2-convergently.

**What changed.** A new lookahead-only recognizer `class_bracket_token = "[" class_bracket_token_tail` (with `class_bracket_token_tail` matching `[.` … `.]` and `[=` … `=]`) blocks the shape at three sites: (1) a MEMBER guard `!class_bracket_token` on `class_member_literal`/`_nocaret` (mirrors the `.4.6` `[:name:]` POSIX idiom); (2) a class-OPEN guard `!class_bracket_token_tail` on `char_class`'s no-caret alternative — the OPENING `[` itself forms the `[.`/`[=` opener (`[.a.]` err 113); (3) a range-RIGHT `class_atom … "-" … class_bracket_token` alternative on `invalid_class_range` (an ASCENDING `[!-[.a.]]`, not caught by `.4.5.c`'s descending guard). The tokenization is PCRE2-exact (every case oracle-verified): the opener `[` must be IMMEDIATELY followed by `.`/`=` — a `^` negation or an invisible `\E`/`\Q\E` between breaks it; the content scan is escape-aware and stops at an UNESCAPED `]` (the class close). Both recognizer rules are referenced only inside `!(…)` lookaheads ⇒ lookahead-only / PROOF-certified (cert `total` 249→251, `proof` 7→9).

| Rule | Example | Grammar verdict (before) | Grammar verdict (`1.1.100`) = PCRE2 10.47 | Released `--parse` (before → `1.1.100`) |
|---|---|---|---|---|
| **collating/equivalence token — standalone / member / range-LEFT (err 113)** | `[[.a.]]` · `[.a.]` · `[a[.a.]b]` · `[[.a.]-z]` · `[[=a=]]` · `[..]` | ACCEPT (`[` read as literal 0x5B) | **REJECT** | **ACCEPT → REJECT** (correctness fix) |
| **collating/equivalence token — ASCENDING range-RIGHT (err 150)** | `[!-[.a.]]` · `[!-[=a=]]` | ACCEPT (ascending `!-[` range) | **REJECT** | **ACCEPT → REJECT** (correctness fix) |
| escape-aware content (crosses `\]`, `\` escapes only `]`) | `[.\].]` · `[.a\.]` · `[=a\=]` | ACCEPT | **REJECT** | **ACCEPT → REJECT** |
| descending range-RIGHT (already owned `.4.5.c`) | `[a-[.a.]]` · `[z-[.a.]]` · `[a-[=a=]]` | REJECT | REJECT | REJECT → REJECT |
| lone `.`/`=`, no `.]`/`=]` terminator, opener broken, class closes first (carve-outs, unchanged) | `[.]` · `[=]` · `[a.b]` · `[[]` · `[[.]` · `[.].]` · `[^.a.]` · `[\E.a.]` · `[\.a.]` · `[\[.a.]` | ACCEPT | ACCEPT | ACCEPT → ACCEPT |

**Scope:** this closes the collating/equivalence half of the `.4.5.d` deferred class-range residual. The blocked-descending endpoints (`\Q..\E`/`\u{}` whose `$text` decodes `None`, and bare-whitespace whose `$text` is empty) stay validator-owned; the `find_invalid_char_class_construct` range-check is deleted only once those also land.

**Conformance:** `regex_pcre2_compile_oracle_gate` (`pcre2test` 10.47) — byte-identical `2189/1867/274/48` (the collating/equivalence cells are not in the corpus ⇒ corpus-invisible). regex cert-coverage `251/251 UNKNOWN=0 fully_certified=true` at seeds 0/7/42 (249→251: +2 lookahead-only PROOF rules), `--lint-grammar` 0 errors (251 rules, 0 unreachable/undefined), `duality_hunt_gate` 9 lanes no new/vanished signature, `parse_harness_equivalence_gate` regex byte-identical (11 certified grammars), `ast_shape_contract` 18/18 (3 inventory entries re-baselined `$2`→`$3` for the inserted lookaheads; accepted-AST shape byte-identical), AST-dump schema stays `1`. Contract manifest success/failure sample counts UNCHANGED (92/26 — contract-sample-invisible, unlike `.4.5.d`). Grammar verdicts verified string-by-string against `pcre2test` 10.47 via `rust/tests/regex_class_bracket_token_grammar_migration.rs`.

**Action for downstream (RGX):** a PCRE2-convergent tightening. Character classes containing a POSIX collating-element (`[.ch.]`) or equivalence-class (`[=ch=]`) bracket-token — anywhere in the class, in any position — now correctly REJECT with `E_PARSE_FAILURE` (they were an accepts-invalid divergence before). Every OTHER accepted pattern and its AST are byte-identical to `1.1.99`. Continue matching on the diagnostic **code**, never message text.

## Release 1.1.99 / Contract 1.1.101 Highlights — REGEX-0109: POSIX-class class-range endpoint reject is now GRAMMAR-owned (behavior-NEUTRAL validator→grammar migration)

**Bug ledger:** `REGEX-0109` — internal, `REGEX-PCRE2-FIDELITY.4.5.d`. **Mostly a behavior-NEUTRAL migration (the POSIX-endpoint sibling of `REGEX-0107`/`0108`), PLUS a PCRE2-convergent correctness fix for one subset.** A character-class RANGE whose LEFT or RIGHT endpoint is a valid POSIX class (`[:name:]`) — `[[:alpha:]-z]` (POSIX left), `[!-[:alpha:]]` (POSIX right) — is PCRE2 err 150 "invalid range in character class". For most of these the released parser already REJECTED them (via the out-of-band `validate_regex_compile_contract`), while the GRAMMAR alone ACCEPTED them (`class_atom` reads the bracket's `[` as a `class_safe_special` literal `0x5B`, so an ascending `!-[` range forms and the trailing `:alpha:]` become separate members) — a single-source-of-truth hole this slice migrates into the grammar. **BUT the validator had an accepts-invalid HOLE**: `dash_is_trailing_literal` skips SPACE/TAB/zero-width after the dash and treats it as a literal trailing dash even for a NonLiteral (POSIX) left endpoint, so `[[:digit:]-   ]` (dash + only whitespace before `]`) was ACCEPTED by the released parser where PCRE2 rejects err 150. For that subset the grammar migration FLIPS the released `--parse` verdict ACCEPT→REJECT (PCRE2-convergent).

**What changed.** The `!invalid_class_range` guard (added `.4.5.b`) gains two alternatives referencing the EXISTING positively-reachable `posix_class` rule — `posix_class zw* "-" zw* class_atom` (POSIX left) and `class_atom zw* "-" zw* posix_class` (POSIX right). Because `posix_class` is already positively entered (the first `class_item_core` alternative), NO new rule is created and certificate-coverage `total` is unchanged (249) — unlike `.4.5.b`/`.4.5.c`. The `class_atom`-after-`-` requirement preserves the trailing-dash carve-out (`[[:alpha:]-]` ACCEPTs, and the zero-width `[[:alpha:]-\Q\E]` ACCEPTs — PCRE2-verified, no over-reject). The DESCENDING POSIX-right cases (`[x-[:alpha:]]`, left code point > `[`=0x5B) were already rejected by `.4.5.c`'s `descending_class_range`.

| Rule | Example | Grammar verdict (before) | Grammar verdict (`1.1.99`) = PCRE2 10.47 | Released `--parse` (before → `1.1.99`) |
|---|---|---|---|---|
| **POSIX class as range endpoint, validator already rejected (err 150)** | `[[:alpha:]-z]` · `[!-[:alpha:]]` · `[[:digit:]-9]` · `[[:^alpha:]-z]` · `[[:alpha:]-[:digit:]]` | ACCEPT (`[` read as literal 0x5B) | **REJECT** | REJECT → REJECT (**neutral**) |
| **POSIX-left range, dash + whitespace before `]` — validator HOLE (err 150)** | `[[:digit:]-   ]` · `[[:alpha:]- ]` · `[[:digit:]-\t]` | ACCEPT | **REJECT** | **ACCEPT → REJECT** (correctness fix) |
| descending POSIX-right (already owned `.4.5.c`) | `[x-[:alpha:]]` · `[a-[:digit:]]` | REJECT | REJECT | REJECT → REJECT |
| POSIX member / trailing-dash / zero-width carve-out (unchanged) | `[[:alpha:]]` · `[[:alpha:]-]` · `[[:alpha:]-\Q\E]` · `[a-z[:digit:]]` | ACCEPT | ACCEPT | ACCEPT → ACCEPT |
| non-POSIX literal `[` range / member (unchanged) | `[!-[]` · `[a-z]` · `[ -!]` | ACCEPT | ACCEPT | ACCEPT → ACCEPT |

**Scope:** VALID-POSIX-name endpoints only. The collating (`[.a.]`) / equivalence (`[=a=]`) bracket-token endpoints have no grammar recognizer yet (they join `.4.12`), and the quoted/`\u{}`/bare-whitespace-endpoint descending cases stay validator-owned; the `find_invalid_char_class_construct` range-check is deleted only once the whole family is grammar-owned.

**Conformance:** `regex_pcre2_compile_oracle_gate` (`pcre2test` 10.47) — byte-identical `2189/1867/274/48` (the `[[:digit:]-   ]` flip cells are not in the corpus; the CONTRACT MANIFEST caught the flip, moving that sample success→failure, sample counts 93/25→92/26). regex cert-coverage `249/249 UNKNOWN=0 fully_certified=true` at seeds 0/7/42 (**UNCHANGED** — the fix references the existing `posix_class` rule, so no new rule), `--lint-grammar` 0 errors (249 rules), `duality_hunt_gate` 9 lanes no new/vanished signature, `parse_harness_equivalence_gate` regex byte-identical, `ast_shape_contract` inventory 225 **UNCHANGED** (no new `->` shape — `invalid_class_range` is lookahead-only), AST-dump schema stays `1` (every accepted AST byte-identical). Grammar verdicts verified string-by-string against `pcre2test` 10.47 via `rust/tests/regex_class_range_posix_grammar_migration.rs`.

**Action for downstream (RGX):** none required. For the vast majority of patterns the released parser's verdicts and every accepted AST are byte-identical to `1.1.98`. The ONE observable change is a PCRE2-convergent tightening: patterns of the form `[[:name:]-<whitespace>]` (a POSIX class as a range left endpoint followed only by whitespace before `]`) now correctly REJECT with `E_PARSE_FAILURE` (they were an accepts-invalid divergence before). Continue matching on the diagnostic **code**, never message text.

## Release 1.1.98 / Contract 1.1.100 Highlights — REGEX-0108: DESCENDING literal class-range reject is now GRAMMAR-owned (behavior-NEUTRAL validator→grammar migration)

**Bug ledger:** `REGEX-0108` — internal, `REGEX-PCRE2-FIDELITY.4.5.c`. **This is a behavior-NEUTRAL migration (the descending-literal sibling of `REGEX-0107`), NOT a verdict change.** A character-class RANGE of two LITERAL endpoints whose left code point exceeds the right (`[z-a]`, `[9-0]`, `[\x39-\x30]`, `[\x{100}-a]`) is PCRE2 err 108 "range out of order in character class" — the released parser already REJECTED these, but the reject was owned only by the out-of-band `validate_regex_compile_contract`. The GRAMMAR alone ACCEPTED them: `class_range` forms for any two literals and its `@validate: ord($1)<=ord($5)` is a non-parse-gating codegen annotation (proven `.4.5.a`), so a descending range was a well-formed accepted `class_range` — a single-source-of-truth hole. This slice migrates the reject INTO the grammar via a **code-point VALUE comparison**.

**What changed (verdicts are byte-identical — NEUTRAL downstream).** The `!invalid_class_range` guard (added `.4.5.b`) gains a THIRD recognized shape `descending_class_range`, gated by the new `value_compare_codepoint` `@predicate` (`RULE-SPAN-VALUE-CONSTRAINT.3`): it decodes the two RAW endpoint spellings (bare non-whitespace literal + `\xHH`/`\x{}`/`\NNN`/`\o{}`/`\cX`/named escapes) to Unicode code points and matches when left > right. The braced `[\x{100}-a]` is the code-point discriminator — a textual compare (`\`=92 < `a`=97) would wrongly ACCEPT; only decoding (256 > 97) rejects. Because the validator still also rejects descending ranges (its range-check deletion is deferred to `.4.5.d`), the released `--parse` verdict is UNCHANGED; the migration's effect is observable only at the grammar layer (the certified interpreter). Endpoints that cannot be reliably decoded to a code point stay validator-owned: `\Q..\E`/`\u{}` (decode `None`) and a BARE WHITESPACE endpoint (whose raw `$text` reaches the predicate empty) — so ascending whitespace ranges (`[ -!]`, `[ --]`, `[\t-a]`) keep ACCEPTing.

| Rule | Example | Grammar verdict (before) | Grammar verdict (`1.1.98`) = PCRE2 10.47 | Released `--parse` (both) |
|---|---|---|---|---|
| **descending literal range (err 108)** | `[z-a]` · `[9-0]` · `[\x39-\x30]` · `[\132-\101]` · `[\x{100}-a]` | ACCEPT (well-formed range) | **REJECT** | REJECT (unchanged) |
| ascending / equal range (unchanged) | `[a-z]` · `[a-a]` · `[0-9]` · `[\x30-\x39]` · `[a-\x{100}]` | ACCEPT | ACCEPT | ACCEPT |
| ascending WHITESPACE-endpoint range (deferred to validator) | `[ -!]` · `[ --]` · `[\t-a]` | ACCEPT | ACCEPT | ACCEPT |
| dash carve-out / member (unchanged) | `[a-]` · `[-a]` · `[\d-]` · `[\d\-x]` · `[--/]` · `[abc]` | ACCEPT | ACCEPT | ACCEPT |

**Scope:** literal-endpoint descending ranges with a DECODABLE non-whitespace endpoint only. POSIX-left (`[[:alpha:]-z]`), the `-[`/`-||` right cases (`REGEX-0105` / `.4.5.a`), and quoted/`\u{}`/bare-whitespace-endpoint descending stay validator-owned, migrated by `.4.5.d`; the `find_invalid_char_class_construct` range-check is deleted only once the whole family is grammar-owned.

**Conformance:** `regex_pcre2_compile_oracle_gate` (`pcre2test` 10.47) — byte-identical `2189/1867/274/48` (the released verdicts are unchanged; proven instead at the grammar layer). regex cert-coverage `249/249 UNKNOWN=0 fully_certified=true` at seeds 0/7/42 (**245→249**: +4 lookahead-only PROOF rules — `descending_class_range`, `class_range_endpoint`, `class_range_decodable_atom`, `class_range_decodable_escape`, never positively entered), `--lint-grammar` 0 errors (249 rules), `duality_hunt_gate` 9 lanes no new/vanished signature, `parse_harness_equivalence_gate` regex byte-identical (interpreter reproduces the guard), `ast_shape_contract` inventory 224→225 aligned (the new `class_range_endpoint -> $text`), AST-dump schema stays `1` (every accepted AST byte-identical).

**Action for downstream (RGX):** none — the released parser's accept/reject verdicts and every accepted AST are byte-identical to `1.1.97`. This is an internal single-source-of-truth hardening (the EBNF now encodes the range-ordering rule the validator enforced). Continue matching on the diagnostic **code** (`E_PARSE_FAILURE`), never message text.

## Release 1.1.97 / Contract 1.1.99 Highlights — REGEX-0107: nonliteral class-range endpoints are now GRAMMAR-owned (behavior-NEUTRAL validator→grammar migration)

**Bug ledger:** `REGEX-0107` — internal, `REGEX-PCRE2-FIDELITY.4.5.b`. **This is a behavior-NEUTRAL migration (a sibling of `REGEX-0101`/`0102`/`0104`), NOT a verdict change.** A character-class RANGE whose LEFT or RIGHT endpoint is a NONLITERAL SHORTHAND (`\d \D \h \H \s \S \v \V \w \W`) or PROPERTY (`\p…` / `\P…`) escape is PCRE2 err 150 "invalid range" — the released parser already REJECTED these, but the reject was owned only by the out-of-band `validate_regex_compile_contract`. The GRAMMAR alone ACCEPTED them: `class_atom` (the range-endpoint reader) excludes the shorthand/property escapes, so `class_range` never forms and the mid-class `-` falls through to a literal member (a class of three members `\d`, `-`, `x`) — a single-source-of-truth hole (the EBNF did not encode the rule). This slice migrates the reject INTO the grammar.

**What changed (verdicts are byte-identical — NEUTRAL downstream).** A new zero-width negative-lookahead `!invalid_class_range` guards the three class-item positions (`class_item` / `class_item_visible` / `class_item_visible_nocaret`, via `*_core` passthrough rules `-> $2`). It rejects two shapes — nonliteral LEFT (`[\d-x]`, `[\p{Lu}-x]`) and literal-LEFT/nonliteral-RIGHT (`[a-\d]`, `[a-\p{Lu}]`) — so the GRAMMAR now rejects them on its own. Because the validator still also rejects them (its range-check deletion is deferred until the whole class-range family is grammar-owned — `.4.5.c` + the `-[` / `\v\V` cases), the released `--parse` verdict is UNCHANGED. The migration's effect is observable only at the grammar layer (proven by the certified interpreter, which runs the grammar WITHOUT the validator). The literal-dash carve-outs stay ACCEPT (the `-` must be a BARE endpoint-flanked dash): `[a-]`, `[-a]`, `[\d-]`, `[\d\-x]`, `[\da-z]`, `[-\d]`, `[--/]`, `[a-z]`.

| Rule | Example | Grammar verdict (before) | Grammar verdict (`1.1.97`) = PCRE2 10.47 | Released `--parse` (both) |
|---|---|---|---|---|
| **nonliteral shorthand/property range endpoint (err 150)** | `[\d-x]` · `[\w-x]` · `[\p{Lu}-x]` · `[a-\d]` · `[a-\p{Lu}]` · `[\d-\w]` | ACCEPT (split members) | **REJECT** | REJECT (unchanged) |
| literal-dash carve-out (unchanged) | `[a-]` · `[-a]` · `[\d-]` · `[\d\-x]` · `[\da-z]` · `[-\d]` · `[--/]` | ACCEPT | ACCEPT | ACCEPT |
| plain range / valid literal-escape range (unchanged) | `[a-z]` · `[\n-\r]` · `[\x30-\x39]` | ACCEPT | ACCEPT | ACCEPT |
| shorthand/property as a class MEMBER (unchanged) | `[\d]` · `[\p{Lu}]` · `[\s\w]` · `[a\d]` | ACCEPT | ACCEPT | ACCEPT |

**Scope:** shorthand + property endpoints only. The POSIX-left (`[[:alpha:]-z]`) and the `-[`-right cases (`REGEX-0105` / `.4.5.a`) stay validator-owned, migrated with `.4.5.c`; the `find_invalid_char_class_construct` range-check is deleted only once the whole family is grammar-owned.

**Conformance:** `regex_pcre2_compile_oracle_gate` (`pcre2test` 10.47) — byte-identical `2189/1867/274/48` (the released verdicts are unchanged, so the corpus is invisible to the migration; proven instead at the grammar layer). regex cert-coverage `245/245 UNKNOWN=0 fully_certified=true` at seeds 0/7/42 (**239→245**: +3 `*_core` witnessed rules, +3 lookahead-only PROOF rules — `invalid_class_range`, `class_range_nonliteral_atom`, `class_range_nonliteral_shorthand`, never positively entered), `--lint-grammar` 0 errors (245 rules), `duality_hunt_gate` 9 lanes no new/vanished signature (the generator never emits these ranges), `parse_harness_equivalence_gate` regex byte-identical (interpreter reproduces the guard), `ast_shape_contract` inventory 221→224 aligned (the 3 new `-> $2` passthroughs), AST-dump schema stays `1` (every accepted AST byte-identical).

**Action for downstream (RGX):** none — the released parser's accept/reject verdicts and every accepted AST are byte-identical to `1.1.96`. This is an internal single-source-of-truth hardening (the EBNF now encodes what the validator enforced). Continue matching on the diagnostic **code** (`E_PARSE_FAILURE`), never message text.

## Release 1.1.96 / Contract 1.1.98 Highlights — REGEX-0106: `\v` / `\V` class-range validity fix (a genuine accepts-invalid correction — NOT behavior-neutral)

**Bug ledger:** `REGEX-0106` — internal, surfaced during the `REGEX-PCRE2-FIDELITY.4.5.b` tools-first investigation while mapping the COMPLETE nonliteral class-range endpoint set. **This is a behavior-CHANGING correctness fix (a sibling of `REGEX-0105`).** The vertical-whitespace shorthands `\v` / `\V` were treated as LITERAL class-range endpoints, so `[\v-x]`, `[\V-x]`, `[a-\v]` were **accepts-invalid** — the released parser (grammar **and** the out-of-band validator) BOTH accepted patterns that PCRE2 rejects err 150. Root cause (WHERE), two halves: the validator's `is_nonliteral_class_escape` enumerated the nonliteral shorthands `\d \D \h \H \s \S \w \W` (+ `\p` `\P`) but OMITTED `\v` / `\V`, so they decoded to a literal code point (`118` / `86`); and the grammar's `class_range_literal_escape_letter_strict` listed `v` / `V`, so they formed a `class_range` endpoint (and the store-aware generator could emit `\v`-ranges). The already-correct `\h` / `\H` (their horizontal analogs) are handled the right way — members only, never range endpoints.

**What changed (verdict FLIPS — real inputs go from ACCEPT to REJECT).** `\v` / `\V` are made byte-identical in behavior to `\h` / `\H`: dropped from the grammar's range-letter set (so they are members only, and no longer generated as range endpoints — duality-safe) and added to the validator's nonliteral set (so a `\v` / `\V` range endpoint is err 150). Members (`[\v]`, `[\V]`, `[a\vb]`) stay valid; hex/octal endpoints of the SAME code point (`[\x0b-\x0c]`, `[\013-\014]`) stay LITERAL and valid — only the shorthand form is nonliteral. **GRAMMAR + VALIDATOR-tier fix** (the class-range validity family stays validator-owned pending the deferred `.4.5.b`/`.4.5.c` grammar migration; this is a surgical correctness fix sequenced first, making an inconsistent case consistent with its sibling).

| Rule | Example | Verdict `1.1.95` (before) | Verdict `1.1.96` = PCRE2 10.47 |
|---|---|---|---|
| **`\v` / `\V` nonliteral range endpoint (err 150)** | `[\v-x]` · `[\V-x]` · `[a-\v]` · `[\v-\v]` · `[\d-\v]` · `[\v-\d]` | ACCEPT (invalid) | **REJECT** |
| `\v` / `\V` as a class MEMBER (unchanged) | `[\v]` · `[\V]` · `[a\vb]` | ACCEPT | ACCEPT |
| code-point 11 via HEX/OCTAL literal endpoint (unchanged) | `[\x0b-\x0c]` · `[\013-\014]` | ACCEPT | ACCEPT |
| sibling shorthands + plain range (unchanged) | `[\h-x]` (reject) · `[\d-x]` (reject) · `[a-z]` (accept) | as before | as before |

**Conformance:** `regex_pcre2_compile_oracle_gate` (`pcre2test` 10.47) — byte-identical `2189/1867/274/48`: the frozen corpus contains no `\v` / `\V` class-range cells, so the fix is **corpus-invisible** (proven instead by the direct `pcre2test` oracle sweep + the new validator unit pin `rejects_vertical_whitespace_shorthand_class_range_endpoints` — the same "true-but-corpus-invisible" class as `REGEX-0097`'s `.3.21`). regex cert-coverage `239/239 UNKNOWN=0` at seeds 0/7/42, `--lint-grammar` 0 errors (239 rules), `duality_hunt_gate` 9 lanes no new/vanished signature, `ast_shape_contract` inventory 221 — all UNCHANGED.

**Action for downstream (RGX):** `[\v-x]` / `[\V-x]` / `[a-\v]` were malformed PCRE2 that PGEN previously mis-accepted; PGEN now rejects them PCRE2-faithfully with `E_PARSE_FAILURE`. `\v` / `\V` as class members are unaffected. Match on the diagnostic **code**, never message text.

## Release 1.1.95 / Contract 1.1.97 Highlights — REGEX-0105: `-[` / `-||` class-range validity fix (a genuine accepts-invalid correction — NOT behavior-neutral)

**Bug ledger:** `REGEX-0105` — internal, surfaced during the `REGEX-PCRE2-FIDELITY.4.5` tools-first BUILD. **This is a behavior-CHANGING correctness fix, unlike the recent neutral migrations (`REGEX-0101`/`0102`/`0104`).** A character-class RANGE whose right endpoint begins with `[` (or `||`) inside a NORMAL class was **accepts-invalid** — the released parser (grammar **and** the out-of-band validator) BOTH accepted patterns that PCRE2 rejects. Root cause (WHERE): `regex_compile_validation::scan_char_class`'s two range branches gated range detection on `!dash_starts_alt_extended_class_operator`, which suppressed the range whenever the char after `-` was `[` or `||`. That guard belongs to PCRE2's ALTERNATE extended-class syntax `(?[...])`, but `scan_char_class` runs ONLY on normal classes (never dispatched for `(?[...])`), where `-[` / `-||` is ALWAYS a range — so the guard was unconditionally mis-applied and skipped the validity check.

**What changed (verdict FLIPS — real inputs go from ACCEPT to REJECT).** In PCRE2 (oracle `pcre2test` 10.47) a range whose right endpoint is a POSIX bracket token (`[:..:]` / `[...]` / `[=..=]`) is err 150 "invalid range" REGARDLESS of order; a literal-`[`/`|` descending range is err 108 "range out of order". The fix removes the mis-scoped guard from both range branches and teaches the range right-endpoint reader (`read_substantive_class_atom`) to classify a `[`-introduced bracket token NON-LITERAL. A bare `[` still reads as the literal code point `0x5B` and orders normally, so ascending literal `-[` ranges stay valid. **VALIDATOR-tier fix** (the whole class-range validity family stays validator-owned pending the deferred `.4.5.b`/`.4.5.c` grammar migration, which need PEG-ordering + a codepoint-comparison primitive) — this corrects an existing mis-scoped check; the grammar, codegen, and generated parser are byte-identical.

| Rule | Example | Verdict `1.1.94` (before) | Verdict `1.1.95` = PCRE2 10.47 |
|---|---|---|---|
| **nonliteral bracket-token right endpoint (err 150)** | `[x-[:alpha:]]` · `[a-[:digit:]]` · `[a-[.-.]]` · `[!-[:alpha:]]` · `[!-[=a=]]` · `[\d-[z]]` · `[\d-\|\|z]` | ACCEPT (invalid) | **REJECT** |
| **literal `[`/`\|` descending range (err 108)** | `[a-[b]]` · `[z-[a]]` · `[a-[]` · `[~-\|\|]` · `[}-\|\|]` | ACCEPT (invalid) | **REJECT** |
| ascending literal `-[` / `-\|\|` range (unchanged) | `[!-[]` · `[+-[]` · `[Z-[]` · `[[-a]` · `[--[]` · `[a-\|\|b]` · `[\|-\|\|]` | ACCEPT | ACCEPT |
| leading-dash carve-outs / plain range (unchanged) | `[a-]` · `[-a]` · `[--/]` · `[a-z]` | ACCEPT | ACCEPT |

**Conformance:** `regex_pcre2_compile_oracle_gate` (`pcre2test` 10.47) — a NET IMPROVEMENT: the fix flips ~11 DEFAULT-mode corpus cells from false-accept to correct reject (e.g. `[a-[:digit:]]+`, `[a-[.xxx.]]+`, `[a-[=xxx=]]+`, `[[:digit:]-[:print:]]`, `[z-[:space:]]` — all PCRE2 err 150 in default mode). New true-measured `2189/1867/274/48` (was `2189/1858/285/46`): false-accepts 285→274, matches 1858→1867. The false-reject ratchet moves 46→48 for the two cells `[\d-[z]]` / `[\d-||z]`, which the corpus tests under the `alt_extended_class` modifier (`PCRE2_ALT_EXTENDED_CLASS`, a NON-default mode PGEN does not model) — PGEN correctly rejects them in its default-PCRE2 model (same documented divergence class as the existing `[A--B]` class-set-operation false-rejects). `[!-[]` (the case that MASKED the bug — both endpoints ascending literals) stays ACCEPT.

**Action for downstream (RGX):** these patterns were malformed PCRE2 that PGEN previously mis-accepted; PGEN now rejects them PCRE2-faithfully with `E_PARSE_FAILURE`. If any downstream fixture relied on the (incorrect) acceptance of a `-[` / `-||` class range, update it. Match on the diagnostic **code**, never message text.

## Release 1.1.94 / Contract 1.1.96 Highlights — REGEX-0104: counted-quantifier `{n,m}` min>max ORDER is now grammar-owned (behavior-neutral validator→grammar migration)

**Bug ledger:** `REGEX-0104` — internal, surfaced during the `REGEX-PCRE2-FIDELITY.4` validator-deletion scoping; **behavior-NEUTRAL for the released parser** (no verdict flips). Root cause: the GRAMMAR alone accepted a counted quantifier whose minimum exceeds its maximum (`x{5,4}`); the min>max ORDER reject (PCRE2 err 104) lived only in the out-of-band validator `validate_counted_quantifier_body` — a single-source-of-truth hole. `.3.18` deferred this rule here because it is a cross-number VALUE comparison (leading-zero-hostile) that no context-free structural rule can express.

**What changed.** In PCRE2 (oracle `pcre2test` 10.47), a counted quantifier with min>max is err 104 "numbers out of order in {} quantifier". `regex.ebnf` now owns this via the general RULE-SPAN `value_compare` `@predicate` primitive (the first consumer of RULE-SPAN-VALUE-CONSTRAINT.2): the `{n,m}` range form is a dedicated `counted_quantifier_range` rule gated by `@predicate: { name: value_compare, args: [$min, le, $max], phase: post, view: shaped }` — a cross-capture comparison of the produced `{min,max}` fields (decimal-integer numeric, so a leading-zero operand is compared by value: `{05,4}` = 5>4 rejects, `{05,5}` = 5≤5 accepts). A min>max range loses its (backtrackable) branch and the `literal_open_brace` guard blocks the literal fallback ⇒ whole-pattern REJECT, err-104-faithful. Oracle-verified against `pcre2test` 10.47 (byte-identical gate `2189/1858/285/46`); the regex parser stays differential-CERTIFIED (the interpreter reproduces the `value_compare` gate byte-identically).

| Rule | Example | Verdict (both = PGEN `1.1.94` = PCRE2 10.47) |
|---|---|---|
| **min > max (now grammar-REJECT; was validator-reject)** | `x{5,4}` · `a{5,2}` · `a{10,2}` · `a{\t5\t,\t2\t}` · `a{05,4}` | REJECT |
| min ≤ max ranges (unchanged verdict) | `a{4,5}` · `a{5,5}` · `a{05,5}` · `a{0,65535}` | ACCEPT |
| open / no-min / single / literal-brace (unchanged verdict) | `a{5,}` · `a{,5}` · `a{5}` · `a{\n5,2\n}` | ACCEPT |

**AST-dump schema stays `1`** — the `{min,max}` typed shape is preserved through the extracted `counted_quantifier_range` rule (`counted_quantifier_body` branch 0 now lifts it via `$1`).

**Rejection-layer.** The rule is now grammar-owned (`E_PARSE_FAILURE`); the validator functions `find_invalid_counted_quantifier` + `validate_counted_quantifier_body` (+ 3 unit tests) were DELETED. Match on the diagnostic **code**, never message text.

**Action for downstream (RGX):** none — every input's accept/reject verdict is unchanged from `1.1.93`. This release only moves the ownership of the min>max ORDER rule from the out-of-band validator into the EBNF (the only observable difference is the rejection message text, which downstream should never match on).

## Release 1.1.93 / Contract 1.1.95 Highlights — REGEX-0103: `\k`/group NAME validity is now grammar-owned (validator→grammar migration; two fidelity refinements)

**Bug ledger:** `REGEX-0103` — internal, surfaced during the `REGEX-PCRE2-FIDELITY.4` validator-deletion scoping. Root cause: `\k`-shape + capture/`\k` NAME charset + NAME length ≤ 128 were enforced only in the out-of-band validator `find_invalid_named_escape_or_group_name` — a single-source-of-truth hole. The GRAMMAR alone accepted a bare/empty `\k` (`\k`/`\kabc`/`\k''`/`\k<>`/`\k{}` — `\k` matched the `simple_escape` shorthand catch-all, trailing chars as literals) and an over-length name.

**What changed.** In PCRE2 (oracle `pcre2test` 10.47), `\k` is ALWAYS a named-backreference introducer needing a non-empty delimited name (`\k<n>` / `\k'n'` / `\k{n}`; bare `\k`/`\kabc` = err 169, empty `\k''`/`\k<>`/`\k{}` = err 162), and every name (definition AND reference) is capped at 128 code units (err 148). `regex.ebnf` now owns all three: (1) `name`'s continue run is bounded `{0,127}` ⇒ ≤ 128 code-points; (2) `\k` is always a backref introducer (`!"k"` on `simple_escape` + `'k'` dropped from `simple_escape_letter_strict`); (3) the missing `\k'name'` quote branch was added to `backreference`. Oracle-verified against `pcre2test` 10.47 (byte-identical gate `2189/1858/285/46`); the regex parser stays differential-CERTIFIED (interpreter byte-identical).

| Rule | Example | Verdict (both = PGEN `1.1.93` = PCRE2 10.47) |
|---|---|---|
| **Malformed `\k` (now grammar-REJECT; was validator-reject)** | `\k` · `\kabc` · `\k''` · `\k<>` · `\k{}` | REJECT |
| **Over-length name ≥ 129 code-units (now grammar-REJECT; was validator-reject)** | `(?<A×129>x)` · `(?P<A×129>x)` · `(?<n>a)\k<A×129>` | REJECT |
| Valid `\k` references over a defined group (unchanged verdict) | `(?<n>a)\k<n>` · `(?<n>a)\k'n'` · `(?<n>a)\k{n}` | ACCEPT |
| Valid capture definitions & the 128-code-point boundary (unchanged verdict) | `(?<name>x)` · `(?'name'x)` · `(?P<name>x)` · `(?<A×128>x)` | ACCEPT |

**Two fidelity refinements (NOT behavior-neutral — read if you consume the `\k` AST or use non-ASCII names).**
- **`\k'name'` AST shape corrected.** Before, `\k'n'` was silently mis-parsed as a shorthand-`k` escape followed by three literal atoms (`'`, `n`, `'`) — accepted, but the WRONG shape. It now parses as a proper `{type:"backreference", kind:"named", ref:"n"}`, matching the `\k<n>` angle form. Downstream consumers that walk the AST of a `\k'…'` backreference will see the corrected `backreference` node.
- **Multi-byte name length is now code-point-faithful.** The deleted validator used an 8-bit BYTE length (`name.len() > 128`); the grammar counts CODE POINTS. RGX is Unicode-only, so the faithful limit is 128 code points (PCRE2's 32-bit code-unit semantics). A non-ASCII name of 65–128 code points (129–512 UTF-8 bytes) is now ACCEPT (was validator-REJECT under 8-bit byte counting) — a correctness improvement aligning with RGX's Unicode-only posture, not a regression. Pure-ASCII names are byte-identical to before (128 chars = 128 bytes).

**AST-dump schema stays `1`** — the `backreference` typed shape already exists; the `\k'name'` fix reuses it within the existing carrier.

**Rejection-layer.** The rule is now grammar-owned (`E_PARSE_FAILURE`); the validator function `find_invalid_named_escape_or_group_name` (+ its 5 exclusive helpers + `PCRE2_MAX_NAME_SIZE` + 3 unit tests) was DELETED. Match on the diagnostic **code**, never message text.

**Action for downstream (RGX):** the invalid-`\k` and over-length-name verdicts are unchanged (the validator rejected them before, the grammar rejects them now). Two things to note: (a) if you inspect the AST of a `\k'name'` quoted backreference, it is now a `backreference` node (was a shorthand-escape + literals); (b) if you use non-ASCII group names, the length limit is now code-point-based (Unicode-faithful) rather than byte-based.

## Release 1.1.92 / Contract 1.1.94 Highlights — REGEX-0102: escape-in-class rejects are now grammar-owned (behavior-neutral validator→grammar migration)

**Bug ledger:** `REGEX-0102` — internal, surfaced during the `REGEX-PCRE2-FIDELITY.4` validator-deletion scoping; **behavior-NEUTRAL for the released parser** (no verdict flips). Root cause: the GRAMMAR alone accepted the escapes PCRE2 forbids inside a character class (`[\B]` parsed as a shorthand escape; `[\C]` via `single_byte_escape`; `[\A-x]`/`[\z-\x{FFFF}]` via the range path); the rejection lived only in the out-of-band validator `find_invalid_char_class_construct` (`read_class_atom`) — a single-source-of-truth hole.

**What changed.** In PCRE2, the escapes `\A \B \C \G \K \R \X \Z \z` are invalid as a character-class member, and `\N` is valid inside a class only in its braced named-codepoint form `\N{…}` (bare `\N` is invalid). `regex.ebnf` now owns this: (1) both `class_simple_escape` variants carry the guards `!"A" !"B" !"C" !"G" !"K" !"R" !"X" !"Z" !"z" !( "N" !"{" )`; (2) `single_byte_escape` (`\C`) is dropped from the class-context alternation (it stays valid in the pattern body); (3) `A`/`G`/`z` are dropped from the class-range escape-letter set (they were reachable as a range endpoint). Oracle-verified against `pcre2test` 10.47 (byte-identical gate `2189/1858/285/46`); the regex parser stays differential-CERTIFIED (interpreter byte-identical).

| Rule | Example | Verdict (both = PGEN `1.1.92` = PCRE2 10.47) |
|---|---|---|
| **Escape invalid in a class (now grammar-REJECT; was validator-reject)** | `[\B]` · `[\K]` · `[\C]` · `a[\NB]c` · `[\A-x]` · `[a-\B]` · `[\z-\x{FFFF}]` | REJECT |
| Legal class shorthands / c-escapes (unchanged) | `[\d]` · `[\w]` · `[\s]` · `[\b]`(backspace) · `[\n]` · `[\a]` · `[\e]` | ACCEPT (unchanged) |
| Braced `\N{…}`, property, hex, literal-transport letters (unchanged) | `[\N{U+00E9}]` · `[\pL]` · `[\x41]` · `[\g]` · `[\j]` · `[\k]` | ACCEPT (unchanged) |
| Ascending literal ranges & pattern-body anchors (unchanged) | `[\I-x]` · `[\a-x]` · `\B` · `\K` · `\A` · `\z` (outside a class) | ACCEPT (unchanged) |

**AST shape.** Every accepted class member/range is byte-identical; no new AST vocabulary, **AST-dump schema stays `1`**.

**Relaxed profile.** These are core PCRE2 rules, not a relaxed extension: the escape-in-class rejection applies in both profiles (identical to the validator it replaces).

**Rejection-layer.** The rule is now grammar-owned (`E_PARSE_FAILURE`); the validator's two `read_class_atom` reject blocks (+ 3 unit tests) were deleted (`scan_char_class` range analysis stays for a later slice). Match on the diagnostic **code**, never message text.

**Action for downstream (RGX):** none — every input's accept/reject verdict is unchanged from `1.1.91`. This release only moves the ownership of the escape-in-class rule from the out-of-band validator into the EBNF (the only observable difference is the rejection message text, which downstream should never match on).

## Release 1.1.91 / Contract 1.1.93 Highlights — REGEX-0101: POSIX character-class NAME validity is now grammar-owned (behavior-neutral validator→grammar migration)

**Bug ledger:** `REGEX-0101` — internal, surfaced during the `REGEX-PCRE2-FIDELITY.4` validator-deletion scoping; **behavior-NEUTRAL for the released parser** (no verdict flips). Root cause: the GRAMMAR alone accepted an unknown POSIX class name (`[[:foo:]]` parsed as a class of literals `[:foo:` because `posix_class` failed on the bad name and the `[`/`:`/letters fell back to `class_literal`); the rejection lived only in the out-of-band validator `find_invalid_char_class_construct` — a single-source-of-truth hole.

**What changed.** In PCRE2, a `[:name:]` token inside a character class is a POSIX-class ATTEMPT: the name (after an optional `^`) must be one of the 14 valid names (`alnum alpha ascii blank cntrl digit graph lower print punct space upper word xdigit`), else it is a compile error (err 130). `regex.ebnf` now owns this: the class-member `[` literal is guarded by an inline negative lookahead for the `[:…:]` posix-token shape (two wrapper rules `class_member_literal` / `class_member_literal_nocaret`), so a valid name is matched by `posix_class` and an invalid name leaves the class unclosable → reject. Oracle-verified against `pcre2test` 10.47 (byte-identical gate `2189/1858/285/46`); the regex parser stays differential-CERTIFIED (interpreter byte-identical).

| Rule | Example | Verdict (both = PGEN `1.1.91` = PCRE2 10.47) |
|---|---|---|
| **Unknown / malformed name (now grammar-REJECT; was validator-reject)** | `[[:foo:]]` · `[a[:<:]]` · `[[::]]` · `[[:^foo:]]` · `[x[:foo:]y]` · `[^[:foo:]]` · `[[:al pha:]]` | REJECT |
| Valid name — plain / negated / multi / embedded (unchanged) | `[[:alpha:]]` · `[[:^alpha:]]` · `[[:alnum:][:digit:]]` · `[x[:alpha:]y]` · `[[:space:]]+` | ACCEPT (unchanged) |
| Word-boundary anchor aliases (unchanged) | `[[:<:]]` · `[[:>:]]` · `[[:<:]]red[[:>:]]` | ACCEPT (unchanged) |
| Non-posix `[:` — no `:]` terminator (unchanged) | `[[:foo]` · `[[:]]` · `([[:]+)` · `[a:foo:]` · `[\Q[:foo:]\E]` | ACCEPT (unchanged) |

**AST shape.** Every accepted class is byte-identical — the 4 contract-pinned POSIX shapes (`[[:space:]]+`, `[[:blank:]]+`, `^[:a[:digit:]]+`, `^[:a[:digit:]:b]+`) are unchanged; no new AST vocabulary, **AST-dump schema stays `1`**.

**Relaxed profile.** POSIX class names are core PCRE2 syntax, not a relaxed extension: the unknown-name rejection applies in both profiles (identical to the validator it replaces).

**Rejection-layer.** The rule is now grammar-owned (`E_PARSE_FAILURE`); the validator's `is_valid_posix_class_name` reject (+ 2 unit tests) was deleted (`scan_posix_class` recognition stays for range analysis). Match on the diagnostic **code**, never message text.

**Honest bound (unchanged, pre-existing).** The grammar (like the validator it replaces) scans to the first `:]` across both escaped and unescaped `]`, whereas PCRE2's posix-name boundary stops at an unescaped `]` (`[x[:foo]bar:]y]` accepts in PCRE2, rejects in PGEN — before AND after this release). This validator↔PCRE2 divergence is unchanged by this slice and is tracked for a dedicated PCRE2-exact-boundary follow-up.

**Action for downstream (RGX):** none — every input's accept/reject verdict is unchanged from `1.1.90`. This release only moves the ownership of the POSIX-name rule from the out-of-band validator into the EBNF (the only observable difference is the rejection message text, which downstream should never match on).

## Release 1.1.90 / Contract 1.1.92 Highlights — REGEX-0100: the bare `\p`/`\P` Unicode-property escape is now grammar-owned (behavior-neutral validator→grammar migration)

**Bug ledger:** `REGEX-0100` — internal, surfaced during the `REGEX-PCRE2-FIDELITY.4` validator-deletion scoping; **behavior-NEUTRAL for the released parser** (no verdict flips). Root cause: the GRAMMAR alone accepted a bad bare property escape (`\pA` parsed as `\p` shorthand + `A` literal) because `simple_escape_letter_strict` enumerated `'P'`/`'p'`; the rejection lived only in the out-of-band validator `find_invalid_property_escape` — a single-source-of-truth hole.

**What changed.** In PCRE2, `\p`/`\P` are ALWAYS Unicode-property introducers — a bare (un-braced) form MUST be one of the 14 one-letter general categories, else it is a compile error. `regex.ebnf` now owns this: `'P'`/`'p'` dropped from `simple_escape_letter_strict` (positive exclusion, generation-faithful), and the `!"p{"`/`!"P{"` guards broadened to whole-letter `!"p"`/`!"P"` on `simple_escape` + both `class_simple_escape` variants. Oracle-verified against `pcre2test` 10.47; the regex parser stays differential-CERTIFIED (interpreter byte-identical).

| Rule | Example | Verdict (both = PGEN `1.1.90` = PCRE2 10.47) |
|---|---|---|
| **Bare non-category / at-EOF (now grammar-REJECT; was validator-reject)** | `\pA` · `\P_` · `\p` · `\P` · `[\pA]` · `[\P_]` · `a\pAb` · `x\p` | REJECT |
| Valid short one-letter category (unchanged) | `\pL` · `\PN` · `\pl` · `\Pn` · `\pC` · `\pZ` · `[\pL\PN]` | ACCEPT (unchanged) |
| Braced `{name}` form (unchanged) | `\p{Lu}` · `\P{Han}` · `[\p{L}]` | ACCEPT (unchanged) |

**AST shape.** Every accepted property-escape is byte-identical — no new AST vocabulary, **AST-dump schema stays `1`**.

**Relaxed profile.** `\p`/`\P` are core PCRE2 syntax, not a relaxed extension: the bare-property rejection applies in both profiles (identical to the validator it replaces).

**Rejection-layer.** The rule is now grammar-owned (`E_PARSE_FAILURE`); `find_invalid_property_escape` (+ its 2 unit tests) was deleted from the validator (7 of the 8 check families remain; capstone `.4` deletes the rest). Match on the diagnostic **code**, never message text.

**Action for downstream (RGX):** none — every input's accept/reject verdict is unchanged from `1.1.89`. This release only moves the ownership of the bare-property rule from the out-of-band validator into the EBNF (the only observable difference is the rejection message text, which downstream should never match on).

## Release 1.1.89 / Contract 1.1.91 Highlights — REGEX-0099: the PCRE2 `\Q` QUOTING model (unterminated quote-to-end + empty-`\Q\E`-quantified); grammar-encoded

**Bug ledger:** `REGEX-0099` — internal, surfaced during the `REGEX-PCRE2-FIDELITY.3.23` `\Q`-model scoping; oracle-differential, hunter-invisible (both PGEN sides agreed). Root cause: `\Q` was a bare shorthand escape (`simple_escape`, char `Q`), so an unterminated `\Q…` region was mis-parsed as live regex instead of a literal quote-to-end run.

**What changed (closes TWO divergence classes at once).** PCRE2 `\Q…\E` quotes everything between `\Q` and `\E` (or, unterminated, from `\Q` to end-of-pattern) as **literal**; the only special sequence inside is `\E`. `regex.ebnf` now models `\Q` as first-class quoting (`Q` dropped from `simple_escape_letter_strict`), oracle-verified against `pcre2test` 10.47 (85-cell matrix) and validated pre-rebuild by the regex-CERTIFIED interpreter (0 divergences):

| Rule | Example | Verdict (both = PGEN `1.1.89` = PCRE2 10.47) |
|---|---|---|
| **Unterminated `\Q…` with a structural metachar tail (was REJECTS-VALID)** | **`\Q)` · `\Q(` · `\Q[` · `\Q^` · `\Q|` · `\Q(?:` · `\Q**` (were wrongly rejected)** | ACCEPT (literal tail) |
| **Empty `\Q\E` + quantifier (was ACCEPTS-INVALID)** | **`\Q\E*` · `\Q\E{2}` · `\Q\E\Q\E*` (were wrongly accepted)** | REJECT (err 109) |
| Terminated `\Q…\E` (unchanged) | `\Qa\E` · `\Qa*b\E` · `\Q)\E` · `\Qa\E*` (quantifier binds last char) | ACCEPT (unchanged) |
| Bare empty `\Q\E` / absorption | `\Q\E` · `a\Q\E*` (= `a*`) | ACCEPT (unchanged / transparent-elision) |

**AST shape.** Terminated `\Q…\E`, bare `\Q\E`, and `\Qa\E*` are byte-identical. The intended semantic corrections: unterminated `\Q…` is now ONE `{type:"atom", kind:"quoted_literal", body:[…]}` (was `\Q`-as-escape + live-regex pieces), and `a\Q\E*` becomes `a*` (empty quote elided, the `.3.19` absorption model). No new AST vocabulary — **AST-dump schema stays `1`**.

**Relaxed profile.** Quantifier-target validity is not a relaxed concern (the `.3.13`/`.3.19`/`.3.20` precedent): the empty-`\Q\E`-quantified tightening applies in both profiles.

**Rejection-layer.** The parse-side `\Q`-model is grammar-owned (`E_PARSE_FAILURE`); the host validator already skipped `\Q…` regions as quote-to-end, so it is unaffected. As always, match on the diagnostic **code**, never message text.

**Action for downstream (RGX):** the newly-accepted unterminated `\Q…` metachar tails were PCRE2-valid all along (rejects-valid fix), and the newly-rejected empty-`\Q\E`-quantified forms were PCRE2-invalid all along (accepts-invalid fix); adopting `1.1.89` aligns both with PCRE2. Terminated `\Q…\E` behavior is unchanged.

**Known deferred (`REGEX-PCRE2-FIDELITY.3.22`, ledger `REGEX-0098`).** A named reference to an UNKNOWN group name is still **accepts-invalid**, byte-UNCHANGED by this release. PGEN `1.1.89` accepts all nine unknown-name spellings — `\k<zzz>` / `\k'zzz'` / `\k{zzz}` / `(?P=zzz)` / `\g{zzz}` / `(?&zzz)` / `(?P>zzz)` / `\g<zzz>` / `\g'zzz'` — where `pcre2test` 10.47 rejects err 115. Deferred to the capstone `REGEX-PCRE2-FIDELITY.4` (named-reference resolution is inherently whole-pattern two-pass: forward references are LEGAL). **Action for downstream (RGX):** treat an unknown-name named reference as PCRE2-invalid regardless of PGEN's current accept, until `1.1.x` closes `REGEX-PCRE2-FIDELITY.4`. — **✅ CLOSED in `1.1.103` (`REGEX-0098`, `REGEX-PCRE2-FIDELITY.4.11`, 2026-07-11):** all nine unknown-name spellings now REJECT (PCRE2-convergent), legal forward references still ACCEPT, via the `phase: final` deferred-obligation predicate. See the `1.1.103 / 1.1.105 Highlights` section.

## Release 1.1.88 / Contract 1.1.90 Highlights — REGEX-0097: a LIMIT `=value` outside [0, 4294967289] now rejects PCRE2-faithfully; grammar-encoded

**Bug ledger:** `REGEX-0097` — internal, surfaced during the `REGEX-PCRE2-FIDELITY.3.14` oracle scoping; oracle-differential, hunter-invisible (both PGEN sides agreed). A purely LATENT accepts-invalid divergence with no prior validator check — no check ever bounded the LIMIT value.

**What changed (behavior-TIGHTENING: out-of-range LIMIT values flip ACCEPT→REJECT; no rejects-valid changes).** PCRE2 bounds a numeric start-option limit value (`(*LIMIT_HEAP=…)`, `(*LIMIT_MATCH=…)`, `(*LIMIT_DEPTH=…)`, `(*LIMIT_RECURSION=…)`) to a maximum of **4294967289** (`0xFFFFFFF9`); a larger value is err 160 "(*VERB) not recognized or malformed". The bound is PCRE2's Horner overflow guard (`n > UINT32_MAX/10 - 1` before appending each digit), so the maximum accepted value is `429496728*10 + 9 = 4294967289` — **NOT** u32 max `4294967295`, which itself rejects. `regex.ebnf` now encodes this (`REGEX-PCRE2-FIDELITY.3.21`), oracle-verified against `pcre2test` 10.47 (one-pattern-per-run binary search):

| Rule | Example | Verdict (both = PGEN `1.1.88` = PCRE2 10.47) |
|---|---|---|
| A LIMIT value ≤ 4294967289 is accepted | `(*LIMIT_HEAP=0)` · `(*LIMIT_HEAP=500)` · `(*LIMIT_HEAP=4294967289)` | ACCEPT (unchanged) |
| Arbitrary leading zeros are value-based | `(*LIMIT_HEAP=00000000004294967289)` · `(*LIMIT_HEAP=0)` | ACCEPT (unchanged) |
| A LIMIT value ≥ 4294967290 is err 160 | **`(*LIMIT_HEAP=4294967290)` · `(*LIMIT_HEAP=4294967295)` · `(*LIMIT_HEAP=99999999999999999999)` (were wrongly accepted)** | REJECT |
| The bound is uniform across all 4 LIMIT names | `(*LIMIT_MATCH=4294967290)` · `(*LIMIT_DEPTH=4294967290)` · `(*LIMIT_RECURSION=4294967290)` | REJECT |

**AST shape.** Every in-range LIMIT value's AST is byte-identical — the `{kind:"named", name, payload:{separator:"=", value:"<digits>"}}` carrier is preserved, and `value` stays the **raw digit string** (leading zeros preserved, e.g. `(*LIMIT_HEAP=00700)` → `value:"00700"`). Only out-of-range values change verdict (ACCEPT→REJECT). **AST-dump schema stays `1`.**

**Relaxed profile.** The value bound applies in `relaxed` too — a recognized LIMIT name keeps its exact PCRE2 value bound in both profiles (the `.3.14`/`.3.20` known-name-shape precedent; `relaxed` re-admits only UNKNOWN directive names, never a recognized name's value range).

**Rejection-layer.** No validator ever owned the LIMIT value bound, so this is a NEW grammar-level rejection (`E_PARSE_FAILURE`). As always, match on the diagnostic **code**, never message text.

**Action for downstream (RGX):** the newly-rejected out-of-range LIMIT values were PCRE2-invalid all along; adopting `1.1.88` aligns the accept set with PCRE2. Only patterns with a `(*LIMIT_…=<value>)` start option whose value exceeds 4294967289 are affected (esoteric). Both profiles behave identically for recognized LIMIT names.

**Known deferred (`REGEX-PCRE2-FIDELITY.3.22`, ledger `REGEX-0098`).** A named reference to an UNKNOWN group name is still **accepts-invalid**, byte-UNCHANGED (no release this slice). PGEN `1.1.88` accepts all nine unknown-name spellings — `\k<zzz>` / `\k'zzz'` / `\k{zzz}` (named backreferences), `(?P=zzz)` (Python named backreference), `\g{zzz}` (braced named backreference), `(?&zzz)` / `(?P>zzz)` / `\g<zzz>` / `\g'zzz'` (named subroutine calls) — where `pcre2test` 10.47 rejects with error 115 "reference to non-existent subpattern". The fix is deferred to the capstone `REGEX-PCRE2-FIDELITY.4` because named-reference resolution is inherently **whole-pattern two-pass**: forward references are LEGAL (`\k<aa>(?'aa'x)` is accepted by both PGEN and PCRE2), so a single left-to-right check would wrongly reject the legal forward form. **This is distinct from the NUMERIC single-digit `\g1`/`\1` N<10 Non-Goal** (REGEX-0083/0086), which is a separate pre-existing item. **Action for downstream (RGX):** treat an unknown-name named reference as PCRE2-invalid regardless of PGEN's current accept; do not rely on PGEN to reject it until `1.1.x` closes `REGEX-PCRE2-FIDELITY.4`. — **✅ CLOSED in `1.1.103` (`REGEX-0098`, `REGEX-PCRE2-FIDELITY.4.11`, 2026-07-11):** all nine unknown-name spellings now REJECT (PCRE2 err-115-convergent); the legal forward reference `\k<aa>(?'aa'x)` still ACCEPTs. Fix = the `phase: final` deferred-obligation predicate (`view: shaped`); the NUMERIC `\g1`/`\1` N<10 Non-Goal is untouched. See the `1.1.103 / 1.1.105 Highlights`.

## Release 1.1.87 / Contract 1.1.89 Highlights — REGEX-0096: only `(*ACCEPT)` may take a quantifier; every other `(*...)` directive quantified now rejects PCRE2-faithfully; grammar-encoded

**Bug ledger:** `REGEX-0096` — internal, surfaced during the `REGEX-PCRE2-FIDELITY.3.20` pre-encode oracle matrix; the verb-quantified class was also hunter-observed as the `(*F)+` duality signature at seed 42. The verb/shorthand/MARK quantifier rejections were already correct (validator-owned); the NEW divergence is the **start-option-quantified** forms (`(*UTF)+`, `(*LIMIT_HEAP=5)+`), latently accepted because the validator's start-option arm only checked POSITION, never a trailing quantifier.

**What changed (behavior-TIGHTENING: the start-option-quantified spellings flip ACCEPT→REJECT; verb/shorthand/MARK verdicts unchanged — the whole rule moves out-of-band validator → grammar; no rejects-valid changes).** PCRE2 (oracle `pcre2test` 10.47) makes `(*ACCEPT)` the ONLY quantifiable directive; every other `(*...)` form quantified is err 109 "quantifier does not follow a repeatable item". `regex.ebnf` now encodes this (`REGEX-PCRE2-FIDELITY.3.20`) via a piece-level split:

| Rule | Example | Verdict (both = PGEN `1.1.87` = PCRE2 10.47) |
|---|---|---|
| Only `(*ACCEPT)` may take a quantifier | `(*ACCEPT)+` · `(*ACCEPT:x)+` · `(*ACCEPT){2,3}` | ACCEPT (unchanged) |
| A quantified non-ACCEPT VERB / the `(*:x)` shorthand / MARK is err 109 | `(*PRUNE)+` · `(*FAIL)*` · `(*:x)+` · `(*MARK:x)+` | REJECT (was validator-owned; now grammar) |
| A quantified START OPTION is err 109 | **`(*UTF)+` · `(*UCP)+` · `(*LIMIT_HEAP=5)+` (were wrongly accepted)** | REJECT |
| A non-quantified directive is unaffected | `(*ACCEPT)` · `(*PRUNE)` · `(*:x)` · `(*UTF)` · `(*LIMIT_HEAP=5)` | ACCEPT (unchanged) |

**AST shape.** Every accepted directive's AST is byte-identical (both `directive_verb` split rules keep the `{type:"atom", kind:"directive_verb", body}` carrier; `directive_accept_named` keeps the `{kind:"named", name, payload}` carrier). Only quantified non-ACCEPT directives change verdict (ACCEPT→REJECT). **AST-dump schema stays `1`.**

**Relaxed profile.** A quantified KNOWN non-ACCEPT directive (`(*PRUNE)+`) rejects in `relaxed` too (recognized names keep their exact PCRE2 shape). A quantified UNKNOWN-name verb (`(*foo)+`) stays `relaxed`-ACCEPTED (relaxed = a strict superset that never newly rejects — the unknown-name catch-all is quantifiable), matching the pre-`.3.20` relaxed surface.

**Rejection-layer.** The migrated verb/shorthand/MARK quantifier rejections move from the contract message (`only ACCEPT verb may be quantified…`) to `E_PARSE_FAILURE`; the start-option-quantified forms newly reject at the grammar (`E_PARSE_FAILURE`). As always, match on the diagnostic **code**, never message text.

**Action for downstream (RGX):** the newly-rejected start-option-quantified spellings were PCRE2-invalid all along; adopting `1.1.87` aligns the accept set with PCRE2. Only patterns with a quantifier directly on a `(*...)` start option are affected (esoteric). Both profiles behave identically for recognized directive names.

## Release 1.1.86 / Contract 1.1.88 Highlights — REGEX-0095: a quantifier on a stray `\E` (a zero-width, TRANSPARENT construct) now rejects PCRE2-faithfully; grammar-encoded

**Bug ledger:** `REGEX-0095` — internal, surfaced during the `REGEX-PCRE2-FIDELITY.3.13` anchor split's oracle scoping; oracle-differential, hunter-invisible (both PGEN sides agreed). A purely LATENT accepts-invalid divergence with no prior validator check.

**What changed (behavior-TIGHTENING: a family of accepts-invalid spellings now REJECT; no rejects-valid changes).** A stray `\E` (an unmatched end-of-quote) is PCRE2 zero-width. Unlike an anchor (opaque — `REGEX-0088`/`.3.13`), it is **TRANSPARENT** to a quantifier: a quantifier binds THROUGH it to the preceding repeatable atom. `regex.ebnf` now encodes this (`REGEX-PCRE2-FIDELITY.3.19`), oracle-verified over a 44-cell `pcre2test` 10.47 interaction map:

| Rule | Example | Verdict (both = PGEN `1.1.86` = PCRE2 10.47) |
|---|---|---|
| A quantifier on a stray `\E` with NO repeatable predecessor reachable through elision is err 109 | **`\E*` · `\E{2}` · `\E\E*` (were wrongly accepted)** | REJECT |
| An anchor is non-repeatable and BLOCKS the bind (even with a repeatable atom before it) | **`^\E*` · `\A\E*` · `a^\E*` (were wrongly accepted)** | REJECT |
| A group-open / alternation edge resets the predecessor | **`(\E*)` · `\|\E*` · `a\|\E*` (were wrongly accepted)** | REJECT |
| A quantifier binds THROUGH the transparent stray `\E` to the preceding repeatable atom | `a\E*` (= `a*`) · `ab\E*` (binds `b`) · `\Ea*` · `()\E*` · `(a\|b)\E*` | ACCEPT (unchanged verdict) |
| A bare stray `\E` or a non-quantifier brace after it | `\E` · `a\E` · `\E{a}` · `(\E)*` | ACCEPT (unchanged) |

**AST shape.** For the 8 curated `<atom>\E<quant>` accept cells (`a\E*`, `ab\E*`, `a\E\E*`, `\Qa\E\E*`, `()\E*`, `(a)\E*`, `(?:)\E*`, `(a|b)\E*`) the quantifier now binds to the repeatable **atom** (PCRE2-faithful — `a\E*` means `a*`) with the stray `\E`(s) **elided**, so the piece changes from `[piece(atom), piece(\E, quant)]` to `[piece(atom, quant)]`. Every other accepted pattern is byte-identical. **AST-dump schema stays `1`.**

**Rejection-layer.** The family was NEVER validator-owned (no compile-contract check existed) — the fix is purely a grammar tightening. As always, match on the diagnostic **code** (`E_PARSE_FAILURE`), never message text.

**Known deferred (`REGEX-PCRE2-FIDELITY.3.23`).** Empty `\Q\E`-quantified (`\Q\E*`, `\Q\E{2}`, …) is still accepts-invalid, byte-UNCHANGED this release — it entangles with the `\Q`-as-`simple_escape` / unterminated-`\Q...\E` quoting model and is owned by a separate leaf.

**Action for downstream (RGX):** the newly-rejected `\E`-quantified spellings were PCRE2-invalid all along; adopting `1.1.86` aligns the accept set with PCRE2. Only patterns containing a redundant `\E` before a quantifier are affected (esoteric). Both profiles behave identically on this surface.

## Release 1.1.85 / Contract 1.1.87 Highlights — REGEX-0092/0093/0094: the PCRE2 counted-quantifier BRACE TOKENIZATION model; the value bound is grammar-encoded

**Bug ledger:** `REGEX-0092` (u32-overflow value hole) + `REGEX-0093` (non-repeatable-position class) + `REGEX-0094` (the brace-whitespace set, both directions) — all internal, found by the `REGEX-PCRE2-FIDELITY.3.18` pre-encode oracle matrix vs `pcre2test` 10.47 (hex-pattern cells froze the whitespace set).

**What changed (behavior-TIGHTENING: 5 accepts-invalid spellings now REJECT; behavior-CORRECTING: 1 rejects-valid spelling now ACCEPTS).** PCRE2's brace tokenization model is now encoded in `grammars/regex.ebnf`, replacing the host validator's value-limit checks (`REGEX-PCRE2-FIDELITY.3.18`, the sixth compile-contract migration). The model, oracle-verified over a 47-cell matrix:

| Rule | Example | Verdict (both = PGEN `1.1.85` = PCRE2 10.47) |
|---|---|---|
| A syntactically-valid quantifier brace — digits with SPACES/TABS anywhere inside, forms `{n}` `{n,}` `{n,m}` `{,m}` — is ALWAYS a quantifier, never a literal | `a{2,5}` · `a{ 2 , 5 }` · tab-spaced forms | ACCEPT (unchanged) |
| Any bound VALUE > 65535 is err 105 — value-based, so leading zeros don't matter, and the former u32-overflow hole is closed | `a{65536}` (unchanged) · **`a{4294967296}` (was wrongly accepted)** · `a{0000000000065535}` accepts | REJECT / ACCEPT per value |
| min > max is err 104 — including tab-spaced spellings | `a{5,2}` (unchanged) · **`a{\t5\t,\t2\t}` (was wrongly accepted)** | REJECT |
| A valid-syntax brace at a non-repeatable position is err 109 | **`{2,5}` at pattern start · `x\|{2,5}` · `a{2}{3}` (all were wrongly accepted)** | REJECT |
| Only space + tab are quantifier whitespace; a `\n`/`\f`/`\r`/`\v` inside the brace makes it a LITERAL | **`a{\n5,2\n}` (was wrongly rejected)** · `a{\n2\n}` | ACCEPT (literal pieces) |
| Non-quantifier-shaped braces stay literal | `a{}` · `{a}` · `a{1,2,3}b` · unterminated `a{65536` | ACCEPT (unchanged) |

**AST shape.** `min`/`max` stay typed ints (the same `@transform` span parse, now on the value-structural `quant_bound_number`); the literal `{` atom's AST is byte-identical (the bare `"{"` terminal). **AST-dump schema stays `1`.** The only AST-shape changes are the control-whitespace accept/accept cells (`a{\n2\n}`-family), which previously mis-parsed as quantifiers and now parse as the literal pieces PCRE2 sees.

**Rejection-layer move.** The > 65535 value family moves from the contract message (`counted quantifier bound exceeds PCRE2 compile limit 65535`) to a standard grammar parse failure — as always, match on the diagnostic **code** (`E_PARSE_FAILURE`), never message text. The validator still owns exactly one counted-quantifier rule: min > max ordering (err 104 class, message `counted quantifier minimum cannot exceed counted quantifier maximum`), now with the PCRE2-exact space+tab whitespace set.

**Generation.** Quantifier bounds are in-range **by construction** (the structural `quant_bound_number` cascade), so the stimuli generator can no longer emit out-of-range bounds. Out-of-order `{n,m}` draws remain a rare theoretical residual (never observed at the 22k-sample `STIMULI-SIGNOFF.13.3` budget; the duality-hunt gate watches).

**Action for downstream (RGX):** the 5 newly-rejected spellings were PCRE2-invalid all along — adopting `1.1.85` aligns the accept set with PCRE2; `a{\n5,2\n}`-class patterns (valid PCRE2 literals) are newly accepted. Both profiles behave identically on this surface.

## Release 1.1.84 / Contract 1.1.86 Highlights — REGEX-0091: character-class member VISIBILITY & the PCRE2 class-open model; the class-emptiness checks are grammar-encoded

**Bug ledger:** `REGEX-0091` (internal — found by the `REGEX-PCRE2-FIDELITY.3.15` pre-encode differential matrix vs `pcre2test` 10.47; the class had been hunter-visible as the standing `[\E]` duality-break signature).

**What changed (behavior-CORRECTING: 17 rejects-valid spellings now ACCEPT).** PCRE2's class-open model is now encoded in `grammars/regex.ebnf`, replacing the host validator's substantive-item emptiness checks (`REGEX-PCRE2-FIDELITY.3.15`, the fourth compile-contract migration). The model, oracle-verified over an 84-cell matrix:

| Rule | Example | Verdict (both = PGEN `1.1.84` = PCRE2 10.47) |
|---|---|---|
| Stray `\E` and the empty `\Q\E` are INVISIBLE — they never count toward class non-emptiness | `[\E]` `[\Q\E]` `[^\E]` | REJECT (err 106 — the `]` became a literal member, the class is unterminated) |
| A `]` seen before any VISIBLE member is a LITERAL member — including after invisibles | `[\E]x]` (the class `]x`) · `[\Q\E]]` · `[^\E]x]` | **ACCEPT (was wrongly rejected)** |
| The negation caret is recognized THROUGH invisibles | `[\E^a]` (a NEGATED class of `a`) · `[\E^]x]` | ACCEPT (`[\E^]` itself still rejects: negated + empty) |
| A caret AFTER the negation is an ordinary member | `[^^]` · `[^\E^]` · `[^^]x]` | **ACCEPT (was wrongly rejected)** |
| A quoted/escaped caret is always a member, never negation | `[\Q^\E]` · `[\^]` | ACCEPT (unchanged) |
| In-class `\Q` is ALWAYS the quote-opener (never a shorthand escape), so an unterminated in-class quote leaves the class unterminated | `[\Q]` `[\Qa]` `[a\Q]` | REJECT (err 106; now at the grammar layer) |

**AST correction (3 spellings).** `[\E^a]`, `[\Q\E^a]`, `[\E^-z]` were previously ACCEPTED but mis-parsed as NON-negated classes carrying the `\E`/`^` as members. They now parse PCRE2-faithfully as `negated: true` with the invisible items dropped from the typed `body` (the established `class_range` zero-width-slot convention). Every other still-accepted pattern's typed AST is byte-identical pre/post (verified over the full matrix, both profiles). **AST-dump schema stays `1`** — the `{kind: "char_class", negated, initial_close, body}` carrier is unchanged; only those 3 spellings' VALUES were corrected.

**Rejection-layer move.** The invisible-only / unterminated-quote / caret-negated-empty families move from the contract message (`unterminated character class`) to a standard grammar parse failure — as always, match on the diagnostic **code** (`E_PARSE_FAILURE`), never message text. The validator still owns the in-class RANGE checks (descending/non-literal endpoints), the class-invalid escape letters (`[\A]` etc. — `.3.11`), and `\N`-in-class; its class scanner now mirrors the grammar's open model (invisibles → optional `^` → invisibles → optional `]`-literal, which can seed a range: `[\E]-z]`).

**Duality closure.** The standing `[\E]` generator-emits/parser-rejects hunter signature is closed at the source: invisible-only class bodies are no longer derivable from the grammar (`class_body_nonempty` requires a VISIBLE member; the no-negation variant is structurally caret-free in its first visible slot), so the stimuli generator can no longer emit them. Duality hunter re-run (seeds 0/7/42): directed rejections 1/1/2 → 1/0/0 per 100; the sole residual signature is the tracked `.3.17` scs capture-list class.

**Action for downstream (RGX):** the 17 newly-accepted forms were PCRE2-valid all along — adopting `1.1.84` aligns the reject set with PCRE2. If you consume the typed `char_class` AST, note the 3 corrected spellings above (`negated` was previously wrong for them). Both profiles behave identically on this surface (`relaxed` still differs only on the `.3.1` escape letters).

## Release 1.1.83 / Contract 1.1.85 Highlights — REGEX-0089/0090: verb & start-option ARGUMENT SHAPES now reject PCRE2-faithfully; the shape checks are grammar-encoded

**Bug ledger:** `REGEX-0089` + `REGEX-0090` (internal — found by the `REGEX-PCRE2-FIDELITY.3.14` pre-encode differential matrix vs `pcre2test` 10.47; no external downstream report).

**What changed (behavior-tightening).** PCRE2's per-name-class verb/start-option ARGUMENT rules are now encoded in `grammars/regex.ebnf` (`directive_named` split into name-class branches), replacing the host validator's shape checks (`REGEX-PCRE2-FIDELITY.3.14`, the third compile-contract migration):

- **MARK** — named `(*MARK:name)` or shorthand `(*:name)` — REQUIRES a non-empty `:`-argument: `(*:)`, `(*MARK)`, `(*MARK:)` reject (PCRE2 err-166 class); `(*MARK=x)` rejects (err-160 class).
- The other **7 verbs** (`ACCEPT F FAIL COMMIT PRUNE SKIP THEN`) take an OPTIONAL `:`-payload, empty allowed: `(*PRUNE)`, `(*PRUNE:)`, `(*PRUNE:x)` accept; every `=`-suffixed verb (`(*SKIP=)`, `(*PRUNE=x)`, …) rejects.
- The **4 numeric-limit options** (`LIMIT_HEAP LIMIT_MATCH LIMIT_DEPTH LIMIT_RECURSION`) REQUIRE `=digits`: `(*LIMIT_HEAP=500)` accepts; bare `(*LIMIT_HEAP)`, `(*LIMIT_HEAP=)`, `(*LIMIT_HEAP=abc)`, `(*LIMIT_HEAP:5)` reject.
- Every **other start option** is BARE-only: `(*UTF)` accepts; `(*UTF:x)`, `(*UTF=5)`, `(*CR=5)`, `(*TURKISH_CASING=5)` reject.

Two real accepts-invalid divergences were fixed by this encoding: **REGEX-0089** — PGEN `1.1.82` wrongly ACCEPTED `=digits` on non-LIMIT options (`(*UTF=5)`-class) and bare `(*LIMIT_HEAP)`; and **REGEX-0090** — the validator's start-option POSITION check skipped `=`-value forms, so `a(*LIMIT_HEAP=500)` and `(*FAIL)(*LIMIT_HEAP=5)a` were wrongly accepted (the position rule remains validator-owned — it is contextual — but now covers all forms). PCRE2 10.47 rejects all of these (err 160).

**What did NOT change.** Every still-accepted pattern's AST is byte-identical (30/30 directive/verb probe matrix + the shape-contract gate; the released `{kind:"named", name, payload}` / `{kind:"mark_shorthand", payload}` carriers are unchanged) — **AST-dump schema stays `1`**. Valid forms across the whole class keep their exact verdicts and shapes: `(*:x)`, `(*MARK:x)`, `(*PRUNE:)`, `(*F:x)`, `(*UTF)`, `(*LIMIT_HEAP=0)`, `(*LIMIT_HEAP=500)a`, `(*LIMIT_MATCH=10)(*UCP)a`, `a(*PRUNE:x)b`, `(*ACCEPT)+`, `(*ACCEPT:x)+`. The tightening applies in BOTH profiles (the `relaxed` catch-all now excludes recognized names at a name boundary, so it cannot resurrect an invalid shape); `relaxed` still re-admits unrecognized names — including extended spellings such as `(*SKIPX)` or `(*LIMIT_HEAPX=5)` — with any suffix.

**Action for downstream (RGX):** the newly-rejected forms were PCRE2-invalid all along — adopting `1.1.83` aligns the accept set with PCRE2. The rejection LAYER for the migrated shapes moves from the contract message ("PCRE2 verb is malformed" / "MARK shorthand verb requires a non-empty argument" / "PCRE2 start option with '=' requires a numeric value") to a standard grammar parse failure — as always, match on the diagnostic **code** (`E_PARSE_FAILURE`), not message text. The position-rule diagnostics (now also covering `=`-forms) keep the contract message ("PCRE2 start option must appear at the start-option prefix"). Known residual bounds (tracked): the LIMIT `=value` RANGE is not yet enforced (`(*LIMIT_HEAP=<u32-overflow>)` still parses; PCRE2 rejects err 160 — `REGEX-PCRE2-FIDELITY.3.21`, blocked on the interpreter value-constraint mirror), and the quantified-verb rule (only `(*ACCEPT)` quantifies) remains contract-owned (`.3.20`).

## Release 1.1.82 / Contract 1.1.84 Highlights — REGEX-0088: quantified anchors now reject PCRE2-faithfully (incl. the escape anchors); the check is grammar-encoded

**Bug ledger:** `REGEX-0088` (internal — found by the STIMULI-SIGNOFF.13 differential probe vs `pcre2test` 10.47; no external downstream report).

**What changed (behavior-tightening).** PGEN previously ACCEPTED a direct quantifier on the 7 escape anchors — `\A* \b* \B? \G+ \z* \Z* \K*` and their counted forms (`\A{2}` `\A{2,}` `\A{2,3}` `\A{,2}`) — which PCRE2 10.47 rejects (error 109, "quantifier does not follow a repeatable item"). All of these now REJECT. `^*`/`$*`/`${2}`-style forms (already rejected via the host validator) continue to reject, but the rejection now comes from the GRAMMAR: the quantified-anchor rule was migrated into `grammars/regex.ebnf` (anchors are their own non-quantifiable `piece` branch, `anchor !quantifier`) and `find_invalid_quantified_anchor` was DELETED from the host validator (`REGEX-PCRE2-FIDELITY.3.13`; one of the ten compile-contract sub-checks, now the second migrated).

**What did NOT change.** Every still-accepted pattern's AST is byte-identical (34/34 probe matrix + the full lib/shape gates). Bare anchors, anchors in concatenation (`a^b$c`), grouped anchors (`(?:^)*` — quantifiable, PCRE2-parity), class members (`[$]*`, `[\b]`), the POSIX word-boundary aliases (`[[:<:]]*`/`[[:>:]]+` — quantifiable, PCRE2-parity), and non-quantifier braces (`${`, `\A{a}`, `\A{2`, `\A{}` — literal braces, PCRE2-parity) all keep their exact prior shapes. **AST-dump schema stays `1`** (no new vocabulary).

**Action for downstream (RGX):** the previously-PGEN-accepted quantified-escape-anchor patterns were PCRE2-invalid all along (any RGX pipeline lowering them would have diverged from PCRE2 at match time) — adopting `1.1.82` aligns the accept set with PCRE2. The `^*`-class diagnostic changes from the contract message ("quantifier cannot be applied directly to an anchor") to a standard grammar parse failure — as always, match on the diagnostic **code** (`E_PARSE_FAILURE`), not message text. Also folded into this release: `simple_escape`'s letter component is now a positive enumeration (same accepted set in the default profile; the `relaxed` profile still re-admits `\i \F \l \L \u \U`) — this makes the exclusions visible to stimuli generation (generation-faithful), with no consumer-visible shape change.

## Release 1.1.81 / Contract 1.1.83 Highlights — PGEN-RGX-0088: octal `>0o377` is mode-dependent — FIX2.3's blanket parse-time reject REVERTED (mode-agnostic emission)

**Bug ledger:** `REGEX-0087` (downstream `PGEN-RGX-0088`; family-linked `REGEX-0086`/`PGEN-RGX-0087`, which stays CLOSED — NOT a reopen).

**What changed (scoped revert; no shape vocab; schema stays `1`).** Release 1.1.80's `PGEN-RGX-0087-FIX2.3` made the bare `\ddd` octal `>0o377` an **unconditional grammar-level parse-time hard-reject**. That is PCRE2-faithful only for **8-bit non-UTF** (error 151); under **UTF / 16-/32-bit** a bare octal escape is valid up to the Unicode codepoint max — `pcre2test` 10.47 ACCEPTs `\777` (U+01FF), `\400`, `\6666666666`, `[\666]`, `[\777]` under `,utf`. PGEN's parser is **mode-agnostic** (it never sees `utf`/8-bit/width at parse time), so a blanket parse-time octal-range reject is the wrong locus. 1.1.81 **reverts exactly FIX2.3's two grammar edits** (`octal_escape_short_payload` → `/([0-7]{1,3})/`; `class_simple_escape` → the FIX2.1 unguarded form) — the grammar's non-comment diff vs the 1.1.79 (`b18cf39f`) state is **zero** (pure revert).

PGEN now emits the **octal atom** for any 1-3-octal-digit run, mode-agnostically; the 8-bit-non-UTF `>0o377` rejection is the **mode-aware consumer's** range check by width (the report-prescribed resolution; `feedback_ast_pipeline_parser_agnostic` — a mode-agnostic grammar must not make a mode-dependent range decision; not a consumer workaround).

| Pattern | 1.1.80 | 1.1.81 (mode-agnostic; = PCRE2 `,utf`) |
|---|---|---|
| `\400` `\777` `\666` `\6666666666` `[\666]` `[\777]` | REJECT | **ACCEPT** (octal atom; range = consumer/mode) |
| `\377` `[\377]` `\10`@9g `\199`@0g `\012` `\07` | ACCEPT | ACCEPT (byte-identical) |
| `[\8]` `[\9]` `[\88]` (FIX2.1) | ACCEPT | ACCEPT (byte-identical) |
| `((((((((x))))))))\81` `\89`@0g (RGX-0087 backref) | REJECT | REJECT (byte-identical — FIX2.3-independent) |

`PGEN-RGX-0087-FIX2-0001` (`.1`/`.2` class scope), `PGEN-RGX-0087-0001` (non-class `[89]`-backref reject), `PGEN-RGX-0084` are FIX2.3-independent ⇒ byte-identical. AST-dump **schema stays `1`** (the in-range/`>0o377` boundary is no longer a parse decision; `\6666666666` again emits `{escape,octal,digits:"666"}`+lits). RGX ADOPTED 1.1.80 (ratchet 12,805/5 → 12,806/4) and rebaselined; this closes the residual testinput10:218 `/\777/,utf` → **12,807/3**. The unsupported `(?u)` inline modifier is a separate pre-existing gap (NOT this bug; `(?u)a` also rejects).

**Behaviour + example:** this book's escapes chapter (`docs/regex_parser_book/src/examples-escapes.md` → "PGEN-RGX-0087" FIX2.3 + RGX-0088 note).

## Release 1.1.80 / Contract 1.1.82 Highlights — PGEN-RGX-0087 FIX2.3: octal escape `>\377` overflow now rejects (PCRE2-faithful); `PGEN-RGX-0087` CLOSED

**Bug ledger:** `REGEX-0086` (downstream `PGEN-RGX-0087` — now fully
**resolved + closed**: all FIX2 sub-leaves done).

**What changed (accept-set tightening; no new shape vocab; schema
stays `1`).** The remaining `PGEN-RGX-0087` residual: PGEN's bare
`\ddd` octal payload `/([0-7]{1,3})/` had **no octal-range check**,
so `\6666666666` (testinput9:287 `(?i:A{1,}\6666666666)`), `\400`,
`\666`, `\777`, `\7777` and the class forms `[\666]`/`[\400]`
were ACCEPTed where PCRE2 (authoritative oracle: `pcre2test` 10.47)
**hard-errors** (error 151, "octal value is greater than \377 in
8-bit non-UTF-8 mode") — in **both** pattern-body and `[...]` class
context. PCRE2 does NOT truncate a `>0o377` triple to a shorter run.

1.1.80 fixes it grammar-only: `octal_escape_short_payload` is split
so a 3-octal-digit run is valid only if `[0-3]`-led (value <= 0o377)
and a 1-2-digit run only if octal-**complete** (the proven
`!"0"…!"7"` negative-lookahead idiom, `-> $1` per branch); an
overflow triple matches neither ⇒ `octal_escape` fails ⇒ the
construct hard-rejects. FIX2.1's `class_simple_escape` gains
`!"0"…!"7"` octal-digit guards (NOT `8`/`9`) so an octal-overflow
`\<octal-digit>` is not class-shorthand-rescued, while `\8`/`\9`
stay (FIX2.1 `[\8]`/`[\9]` preserved).

**Consumer-visible behavior (verified against the PCRE2 10.47
oracle):**

| Pattern | <=1.1.79 | 1.1.80 (= PCRE2 10.47) |
|---|---|---|
| `\400` `\666` `\777` `\7777` `(?i:A{1,}\6666666666)` | ACCEPT (WRONG) | **REJECT** (err 151) |
| `[\666]` `[\400]` | ACCEPT (WRONG) | **REJECT** (err 151, in-class) |
| `\377` `\3777`(=`\377`+lit`7`) `\10` `\012` `\07` `\0` `\77` `\199`@0g `[\377]` `[\012]` `[\0]` | accept | accept (**byte-identical AST**) |
| `[\8]` `[\9]` `[\88]` | accept | accept (**byte-identical**, FIX2.1) |
| `\81`@8g (RGX-0087) ; `\7`@0g (RGX-0084 backref) | reject ; backref | unchanged |

Empirical `--parse-dump-ast-pretty` proof confirmed the entire
RGX-0084 octal family / RGX-0087 / FIX2.1 set is **byte-identical**
pre vs post; only the previously-wrongly-accepted overflow set now
rejects. No new AST `kind`/shape ⇒ **schema stays `1`** (release-only
bump). Grammar-level, parser-agnostic.

**`PGEN-RGX-0087` is now fully resolved & closed.** All FIX2
sub-leaves done (`.1` class scope, `.2` lockstep, `.3` octal
overflow); RGX PCRE2 differential ratchet reaches the report's full
target **12,807/3** (`testinput2:4671`/`:4674` + `testinput9:287`
closed; RGX-0084's `\10` stays closed). The braced `\o{...}`
overflow (PCRE2 err 134, a distinct production never reported) is
out of scope (RGX-0079 owns `\o{}`).

**Behaviour + example:** this book's escapes chapter
(`docs/regex_parser_book/src/examples-escapes.md` → "PGEN-RGX-0087"
FIX2.3 octal-overflow note).

## Release 1.1.79 / Contract 1.1.81 Highlights — PGEN-RGX-0087 FIX2: scope the `[89]`-leading hard-reject to non-character-class context (rel-1.1.78 was over-broad)

**Bug ledger:** `REGEX-0086` (downstream `PGEN-RGX-0087`, stays
`open` until the testinput9:287 octal-overflow sub-leaf
`RGX-0087-FIX2.3`).

**What changed (scope correction; no new shape vocab; schema stays
`1`).** Release 1.1.78's `[89]`-leading multi-digit hard-reject
(Release 1.1.78 Highlights below) was **over-broad**: its
`simple_escape` `!"0"…!"9"` negative-lookahead guard also fired
**inside `[...]` character classes** (single class-member escapes are
reached via `class_escape = escape`, which reused the digit-guarded
outer `simple_escape`). A character class has **no back-references**,
so `\8`/`\9`/`\<digit>` there are octal/literal characters and PCRE2
(authoritative oracle: `pcre2test` 10.47) **ACCEPTs** them. PGEN
1.1.78 wrongly `E_PARSE_FAILURE`d them. (The class-*range* path has a
separate, already-unguarded `class_range_simple_escape`, so
`[\8-\9]` still accepted ⇒ an internal inconsistency.) Net RGX PCRE2
differential ratchet −4 (12,805/5 → 12,801/9) — **not adoptable**.

1.1.79 scopes the fix: `class_escape` no longer reuses the outer
`escape`; it gets its own `class_escape_unit` (mirroring the proven
`class_range_escape_unit` precedent) whose catch-all
`class_simple_escape` is the **pre-RGX-0087 UNGUARDED** form. The
non-class `[89]`-leading hard-reject and the `[1-7]`-led octal-degrade
are **untouched** (the grammar diff is confined to the `class_escape`
block).

**Consumer-visible behavior (verified against the PCRE2 10.47 oracle,
not the fix):**

| Pattern | 1.1.78 | 1.1.79 (= PCRE2 10.47) |
|---|---|---|
| `[\8]` `[\9]` `^[A\8B\9C]+$` `[\88]` `[\89]` | REJECT (WRONG) | **ACCEPT** |
| `[\8-\9]` `[\377]` | ACCEPT | ACCEPT (now consistent) |
| `((((((((x))))))))\81` / `\82` / `\91` | REJECT | REJECT (byte-identical) |
| `\89`@0g / `\80`@0g / `(x)\81`@1g | REJECT | REJECT (byte-identical) |
| `\199`@0g | `\x01`+"99" | `\x01`+"99" (byte-identical) |
| `(((((((((x)))))))))\10` | octal | octal (byte-identical) |

Only the over-broad class-context rejection is reverted to PCRE2-
correct ACCEPT; everything the 1.1.78 fix got right is byte-identical.
No new AST `kind`/shape ⇒ **AST-dump schema stays `1`** (release-only
bump). Grammar-level, parser-agnostic; engine/codegen untouched.

**Known residual (sub-leaved, `PGEN-RGX-0087` stays open):**
`(?i:A{1,}\6666666666)` (testinput9:287) — PGEN's `octal_escape`
performs no PCRE2 octal `>\377` (8-bit non-UTF) range check, so this
is ACCEPTed where PCRE2 10.47 rejects (error 151). A distinct
mechanism (octal range, not the backref/class scoping) touching the
RGX-0084 octal path; tracked as `RGX-0087-FIX2.3` with its own
oracle matrix + RGX-0084-no-regression requirement. The 1.1.79
release is nonetheless net-positive & adoptable (ratchet
12,801/9 → 12,806/4, better than pre-1.1.78 12,805/5; the original
`testinput2:4671`/`:4674` `\81`/`\80` cases stay closed).

**Behaviour + example:** this book's escapes chapter
(`docs/regex_parser_book/src/examples-escapes.md` → "PGEN-RGX-0087")
and its FIX2 class-context note.

## Release 1.1.78 / Contract 1.1.80 Highlights — PGEN-RGX-0087 fix: `[89]`-leading multi-digit escape now hard-rejects (PCRE2-faithful), not a degrade-resplit

**Bug ledger:** `REGEX-0086` (downstream `PGEN-RGX-0087`); family-linked
to `REGEX-0083` (the `\NN…` octal-vs-backref disambiguation —
**`REGEX-0083` stays closed/correct**, this is a separate residual it
did not cover, not a reopen).

**What changed (accept-set tightening; one corrected classification;
no new shape vocabulary).** `REGEX-0083` split numeric back-references
into a GATED multi-digit rule + an UNGATED single-digit rule (`N<10`
Non-Goal). For an `[89]`-leading **multi-digit** run that is *not* a
valid full back-reference (e.g. `((((((((x))))))))\81` — 8 groups,
`N=81`), the GATED branch's `fact_count_at_least` predicate failed and
the PEG **backtracked**, re-splitting `\81` into a single-digit
back-reference `\8` (valid — group 8 exists) + a literal `1` (and even
with the single-digit rule guarded, the `simple_escape` catch-all
would still consume `\8` as a shorthand). `\8`/`\9` are **not octal
digits**, so PCRE2's octal fallback is unavailable and PCRE2
(authoritative oracle: `pcre2test` 10.47, the version family RGX
vendors) **rejects** such a pattern at compile (error 115, reference
to non-existent subpattern). PGEN now likewise **hard-rejects** it at
parse time.

**Consumer-visible behavior (verified against the PCRE2 10.47 oracle,
not the fix — `feedback_corpus_expected_from_spec_not_fix`):**

| Pattern | Groups | Before (PGEN) | After (PGEN, = PCRE2 10.47) |
|---|---|---|---|
| `((((((((x))))))))\81` | 8 | ACCEPT (`\8` backref + `1` lit) | **REJECT** (`E_PARSE_FAILURE`) |
| `((((((((x))))))))\82` / `\91` | 8 | ACCEPT / REJECT | **REJECT** |
| `\89` | 0 | ACCEPT (`\8` backref + `9` lit) | **REJECT** |
| `\80` / `(x)\81` | 0 / 1 | REJECT | REJECT (unchanged) |
| `\199` | 0 | `{backreference,index:1}` + `99` (wrong) | `{escape,octal,digits:"1"}` + `99` (PCRE2: `\x01`+"99") |
| `(((((((((x)))))))))\10` | 9 | octal | octal (**byte-identical**, RGX-0083) |
| `((((((((x))))))))\8` / `(x)\1` | 8 / 1 | backref | backref (**byte-identical**, N<10 Non-Goal) |
| `\012` / `\07` | 0 | octal | octal (unchanged) |

Only the `[89]`-leading multi-digit non-backref accept-set is tightened
(now rejects, matching PCRE2), plus `\199`@0-groups is corrected from a
wrong numeric-backref classification to the correct octal escape. No
new AST `kind`/shape is introduced ⇒ **AST-dump schema stays `1`**
(release bump, no schema bump — same category as `REGEX-0083` /
`REGEX-0084`). The fix is grammar-level (two negative-lookahead guards
in `grammars/regex.ebnf`, the proven RGX-0079 idiom) and
parser-agnostic; the engine/codegen are untouched.

**RGX maintainer note.** The `#[ignore]`d RGX unit test
`parser_multi_digit_non_octal_backref_becomes_literal` asserts
`\89`@0-groups compiles as the literal `"89"`. That expectation is
**wrong vs PCRE2 10.47** (which errors 115). On this fix `\89`@0-groups
is a clean parse REJECT — re-enable the test with a **corrected**
expectation (REJECT), not the stale "literal 89". Its second assertion
(`\199` → `\x01` + "99") is spec-correct and now matches PGEN.

**Behaviour + example:** this book's escapes chapter
(`docs/regex_parser_book/src/examples-escapes.md` → "PGEN-RGX-0087:
`[89]`-leading multi-digit escape hard-rejects").

## Release 1.1.77 / Contract 1.1.79 Highlights — PGEN-RGX-0085 fix: parenthesis-nesting ceiling (deeply nested patterns return a clean error, never abort the host)

**Bug ledger:** `REGEX-0084` (downstream `PGEN-RGX-0085`).

**What changed (robustness; no parse-result change within the limit).**
Before this release, a deeply nested pattern
(`(((…(a)*…)*)*`) overflowed the parser's thread stack and
**hard-aborted the host process** (`SIGABRT` on the stack guard page,
uncatchable even via `catch_unwind`) instead of returning a
recoverable diagnostic — for both the parse path and the AST-dump
serialization path.

(Since release `1.1.121` the grammar holds this limit and the parser asks it at every group it opens; the scan described here is gone, and
the message is the parser's own. Ledger `REGEX-0170`.)

This release adds a **configurable parenthesis-nesting ceiling**:

- `REGEX_MAX_NESTING_DEPTH = 250` — the exact PCRE2
  `PCRE2_CONFIG_PARENSLIMIT` / Rust `regex` crate `nest_limit`
  default. Beyond any sane real-world pattern.
- Enforced at the embedding-API boundary **before the
  recursive-descent parser is invoked**. A pattern whose `(`-group
  nesting exceeds 250 returns a clean `ParseDiagnostic`:
  `code = "E_PARSE_FAILURE"`, `location.byte_offset`/`line`/`column`
  pointing at the `(` that crossed the limit (PCRE2's "parentheses
  are too deeply nested" model). The parser never recurses on
  over-nested input, so a process abort is structurally impossible.

**Compatibility.** No behaviour change for any pattern whose
parenthesis nesting is ≤ 250 — the typed AST / dump is **byte-identical**;
only previously-*aborting* input now returns a clean error. This is
strictly-more-graceful: **AST-dump schema stays `1`** (release-only
bump, no schema change). The change is scoped to the regex
embedding path; the global parser-engine recursion guard is
untouched, so SystemVerilog/VHDL are unaffected.

**Downstream guidance.** (WITHDRAWN 2026-12-16, ledger `REGEX-0169`: the
ceiling does not count every group; keep your own limit.) Consumers that accept untrusted patterns can
now rely on PGEN itself to bound nesting (a clean compile error, not
a crash). A downstream pre-PGEN ceiling (e.g. RGX's
`MAX_NESTING_DEPTH = 1000`) is now belt-and-suspenders rather than
the sole protection; since PGEN's 250 is stricter it triggers first.

## Release 1.1.76 / Contract 1.1.78 Highlights — PGEN-RGX-0084 fix: bare `\NN…` octal-vs-backreference disambiguation now PCRE2-compliant at parse time

Downstream report `PGEN-RGX-0084`: the released regex parser classified a bare numeric escape `\NN…` as `{type:"backreference", kind:"numeric", index:N}` **unconditionally**, regardless of how many capturing groups existed. PCRE2 (`pcre2pattern(3)` BACKREFERENCES) disambiguates by the numeric value `N`:

- **`N` < 10 (single digit `\1`…`\9`): always a numeric back reference** — the "groups opened so far" rule never applies (unchanged pre-existing behavior; explicit Non-Goal of this fix).
- **`N` ≥ 10 (two+ digits): a back reference iff ≥ N capturing groups (plain *or* named) have been opened up to that source position; otherwise an octal escape** (re-split through `escape` → `octal_escape`/`simple_escape`), or a literal digit per PCRE2.

Reproducer `()()()()()()()()()(?:(?(10)\10a|b)(X|Y))+`: only 9 groups precede `\10`, group 10 opens *after*, so `\10` is the octal escape `\010` (U+0008), not backref index 10.

This is a parse-time grammar-level fix via PGEN's always-on, **parser-agnostic** semantic-annotation mechanism (capability `SEMREF-SHAPED`), not a downstream post-parse concern (superseding the earlier "PEG cannot express; left to consumers" framing). Grammar shape (the numeric-backref branch is lifted; capturing-group open markers emit a generic fact; the multi-digit rule is gated by a generic running-count predicate that reads its own produced `index`):

```ebnf
backreference  = numeric_backreference                  -> $1     # multi-digit (N≥10), GATED
               | numeric_backreference_single            -> $1     # single digit (N<10), UNGATED — always backref
               | "\\k" name_ref                          -> {type: "backreference", kind: "named", ref: $2}
               | …                                                  # \k / \g forms unchanged

@predicate: { name: fact_count_at_least, args: [regex_capture_group, $index], phase: post }
numeric_backreference        = "\\" backreference_digits        -> {type: "backreference", kind: "numeric", index: $2}
numeric_backreference_single = "\\" backreference_digits_single -> {type: "backreference", kind: "numeric", index: $2}
backreference_digits        = /([1-9][0-9]+)/   # N ≥ 10
backreference_digits_single = /([1-9])/         # N 1–9

@emit_fact: { kind: regex_capture_group, name: capture }
capture_open = "(" !"?" !"*" -> {type: "atom", kind: "capture_open"}
# named / python-named capturing groups carry the same emit-at-OPEN marker (PCRE2 numbers them too)
```

**Accept set / AST shape:** unchanged. A numeric back reference is still byte-identical `{type:"backreference", kind:"numeric", index:N}` (verified `(a)\1` → `{"index":1,"kind":"numeric","type":"backreference"}`); an octal escape is still `{type:"escape", kind:"octal", digits:"…"}`. Only the **classification** of a previously-misclassified two+-digit `\NN…` changes (backref → octal when < N groups). No new shape vocabulary ⇒ **AST-dump schema stays `1`** (atom re-classification only — same category as `REGEX-0002`/`REGEX-0004`; downstream consumers that pinned to "all `\NNN` are backreferences" should repin to this release). Verified: full PCRE2 family table (single-digit always-backref incl. `\1`/`\8`/`(a)\2`/`(?:abc)\1`; N≥10 gated incl. reported reproducer→octal, 10-group/named-10-group `\10`→backref, `(a)(b)\10`→octal); `regex_parser_pgen_rgx_0081_g_prefixed_backref_preserves_bracket_form` green; `regex_parser_integration_contract_gate` + `regex_ast_shape_contract` + 97/0 `cargo test regex` + `annotation_contract_gate` (41 ✅) all green.

## Release 1.1.75 / Contract 1.1.77 Highlights — PGEN-RGX-0081 + 0082 fixes: typed shape regressions surfaced by RGX walker migration

Two RGX-reported AST shape bugs landed in slices 11+12+13 (parser releases 1.1.41–43) and the code_block typing slice. Both are pure shape fixes; same accept set; schema stays at `1`.

### PGEN-RGX-0081: `\g`-prefixed bracket-form distinction restored

Pre-fix, all 5 `\g`-prefixed forms (`\g<n>`, `\g{n}`, `\g<1>`, `\g{1}`, `\gN`) collapsed to a single `kind:"subroutine"` shape, dropping PCRE2's bracket-form-determines-semantic distinction. Fix splits the `"\\g" subroutine_ref` branch into 7 sub-branches with new kinds:

```ebnf
backreference  = "\\" backreference_digits                              -> {type: "backreference", kind: "numeric",                index: $2}
               | "\\k" name_ref                                          -> {type: "backreference", kind: "named",                  ref:   $2}
               | "\\k" braced_name_ref                                   -> {type: "backreference", kind: "named_braced",           ref:   $2}
               | "\\g" "<" name ">"                                      -> {type: "backreference", kind: "subroutine_named",       ref:   $3}
               | "\\g" "<" signed_digits ">"                             -> {type: "backreference", kind: "subroutine_numeric",     ref:   $3}
               | "\\g" "'" name "'"                                      -> {type: "backreference", kind: "subroutine_named",       ref:   $3}
               | "\\g" "'" signed_digits "'"                             -> {type: "backreference", kind: "subroutine_numeric",     ref:   $3}
               | "\\g" "{" brace_ws? name brace_ws? "}"                  -> {type: "backreference", kind: "named_braced",           ref:   $4}
               | "\\g" "{" brace_ws? signed_digits brace_ws? "}"         -> {type: "backreference", kind: "numeric_backreference",  ref:   $4}
               | "\\g" signed_digits                                     -> {type: "backreference", kind: "numeric_backreference",  ref:   $2}
```

**4 new kinds**: `subroutine_named`, `subroutine_numeric`, `numeric_backreference`. The brace-form `\g{NAME}` routes to existing `kind:"named_braced"` (semantically identical to `\k{NAME}` per PCRE2 spec).

**Empirical reproducer matrix verified:**

| Pattern | Pre-fix kind | Post-fix kind |
|---|---|---|
| `\g<n>`  | `subroutine` | `subroutine_named` |
| `\g'n'`  | `subroutine` | `subroutine_named` |
| `\g<1>`  | `subroutine` | `subroutine_numeric` |
| `\g'1'`  | `subroutine` | `subroutine_numeric` |
| `\g{n}`  | `subroutine` | `named_braced` |
| `\g{1}`  | `subroutine` | `numeric_backreference` |
| `\gN`    | `subroutine` | `numeric_backreference` |
| `\k<n>`  | `named` | `named` (unchanged) |
| `\k{n}`  | `named_braced` | `named_braced` (unchanged) |
| `\1`     | `numeric` | `numeric` (unchanged) |

**Regression-lock test:** `regex_parser_pgen_rgx_0081_g_prefixed_backref_preserves_bracket_form` in `rust/src/embedding_api.rs`.

### PGEN-RGX-0082: `code_block_lang` content drop fixed (off-by-one)

Pre-fix annotation:
```ebnf
code_block_lang = "(?{" code_lang ":" ws? code_content "})"
                  -> {type: "atom", kind: "code_block", lang: $2, content: $4}    // ✗ $4 is `ws?`!
```

The 6-element sequence's positions are: `$1="(?{"`, `$2=code_lang`, `$3=":"`, `$4=ws?`, `$5=code_content`, `$6="})"`. The annotation referenced `$4` (the optional whitespace) instead of `$5` (the actual content). For `(?{native:NAME})`: typed AST emitted `{kind:"code_block", lang:"native", content:[]}` — callback name silently dropped, breaking RGX's `register_native(NAME, callback)` resolution.

Fix: changed `content: $4` → `content: $5`. Now content correctly carries the body chars.

```ebnf
code_block_lang = "(?{" code_lang ":" ws? code_content "})"
                  -> {type: "atom", kind: "code_block", lang: $2, content: $5}    // ✓
```

**Empirical pre/post on `(?{native:check_env})`:**

```text
# Pre: content empty, callback name lost.
{"kind": "code_block", "lang": "native", "content": []}

# Post: content carries the callback name.
{"kind": "code_block", "lang": "native", "content": ["c","h","e","c","k","_","e","n","v"]}
```

**Regression-lock test:** `regex_parser_pgen_rgx_0082_code_block_lang_preserves_content` in `rust/src/embedding_api.rs`.

### Same accept set across both fixes. Schema stays at `1`. Public API surface unchanged.

### Annotation inventory

142 entries (was 138). +4 in this release: 0081 added 6 backreference branches (was 4 → now 10) and 0082 didn't add new entries (just edited `$4` → `$5`).

### mdBook updates

`changelog-index.md`, `schema-versioning.md`, `json-carrier.md`, `rules-misc.md` (backreference subtree) updated. `make regex_parser_book_gate` green.

### Bug ledger update

REGEX-0081 and REGEX-0082 → "Released" (released in `1.1.75`).

### Next slice candidate

Per the user's pending direction: implement `_meta` Phase 1 (span + rule + branch_index on every typed object). Current `1.1.75` shape doesn't yet carry per-node spans — the design is approved and saved in memory `feedback_meta_carrier_design.md`.

## Release 1.1.74 / Contract 1.1.76 Highlights — PGEN-RGX-0078 verification + Optim #14 / #15: embedding-API dispatch overhead eliminated

- **Downstream-driven verification** of PGEN-RGX-0078 (geomean PGEN/PCRE2-no-JIT compile ratio). On the same host RGX measured (Apple M4 Pro), at current HEAD with mimalloc, two methodology issues with RGX's reported 360x figure surfaced:
  1. RGX's PCRE2 numbers (column header "no-JIT p50") are batch-MEAN of 10000 compiles, not p50 (`pcre2_compile_baseline.c:17-23` in the RGX-supplied iteration flow does `clock_gettime` at start/end of a 10000-loop and divides total by 10000) — biasing the PCRE2 number low and the ratio high.
  2. RGX measured at PGEN pin `056f6784` (release `1.1.40`, default macOS allocator); current HEAD has Optim #1–#13 + mimalloc on top.
- **Direct-parser-path geomean ratio at HEAD: ~70x** (down from RGX's reported 360x — a 5x compression already delivered by Optim #1–#13 + mimalloc).
- **Embedding-API path** (`parse_grammar_profile_named`, the path RGX measured) was at ~317x at HEAD because `run_generated_regex_on_dedicated_stack` spawned a fresh 64MB-stack OS thread per parse call. Per-call thread spawn dispatch overhead dominated 60–85% of embedding-API wall time on shallow patterns.
- **Optim #14 (this release): cached worker thread.** Replaced the per-call `std::thread::Builder::spawn(...).join()` in `rust/src/embedding_api.rs:run_generated_regex_on_dedicated_stack` with a single long-lived 64MB-stack worker thread + mpsc channel, lazily initialised via `OnceLock`. Per-call cost drops from ~50–100µs (thread spawn) to ~6–50µs (channel send + condvar wakeup). Panics are caught via `catch_unwind` so a malformed-input panic doesn't kill the worker. **2.5–4.5x speedup** measured across the 8-pattern bench corpus on Apple M4 Pro / mimalloc / current HEAD / 5000 samples / 200 warmup. Geomean embedding-API ratio: ~317x → ~88x.
- **Optim #15 (this release): inline fast path bypasses the worker for shallow inputs.** A per-call `estimate_max_grouping_nesting` byte scan computes the max `(`/`[` nesting depth (single-pass, escape-aware). Inputs at or below the `GENERATED_REGEX_INLINE_DEPTH_THRESHOLD = 16` run inline on the caller's stack with zero cross-thread dispatch overhead. The PGEN-RGX-0073 8-pattern bench corpus has max depth 4, so all 8 always take the inline path. Integration contract stress samples (`nested_capturing_groups_50`, `deep_nested_backreference_80`) exceed the threshold and continue to use the cached worker thread for the 64MB safety margin. **Additional 6–27% reduction** on top of Optim #14. Geomean embedding-API ratio: ~88x → ~80x.
- **Combined compression vs the report**: ~360x → ~80x = **~4.5x compression**.
- **Behavior change**: parses are now SERIALIZED through the single cached worker when the depth threshold is exceeded (vs previously parallel via thread-per-call). For the inline fast path (depth ≤ 16), parses still run on the caller's thread directly so concurrent shallow parses are unaffected. Multi-threaded callers needing concurrent deep-pattern parses can be supported via worker-pool expansion as a follow-up — the per-call setup cost is gone regardless of pool size.
- **Same accept set, same diagnostic codes, same AST shape.** The change is dispatch-only.
- **`stacker::maybe_grow` was investigated** for true zero-dispatch inline execution but its stack-headroom heuristic does not appear to grow segments on cargo test runner threads under Rust 1.95 / macOS arm64 — deeply nested success-sample tests overflow even with `new_stack_size = 64MB`. Tracked as a follow-up; the cached-worker design is the conservative fallback that keeps 497/0 tests green.
- **Validation pass cost confirmed not the bottleneck.** New `regex_validation_microbench` binary (`rust/src/bin/regex_validation_microbench.rs`) measures `validate_regex_compile_contract` in isolation: 41–625 ns per call across the corpus. The remaining 1–17µs gap between inline-path and direct-parser-path is too small to chase further at this layer; the next 16x compression to hit the <5x ROADMAP target is structural (parser-internal hot paths) — Optim #16 candidate territory.
- **New tooling**: `regex_perf_probe_embedding_api` binary (`rust/src/bin/regex_perf_probe_embedding_api.rs`) — apples-to-apples PGEN-RGX-0078 verification probe measuring via the embedding-API path RGX measured.
- **Bug ledger update**: `REGEX-0078` Notes column updated with the verification findings + Optim #14/#15 measurement; status remains "Acknowledged / Deferred (non-blocking)" pending the structural ~16x parser-internal compression.
- Public API surface unchanged. Regex AST schema version stays `1`.

## Release 1.1.73 / Contract 1.1.75 Highlights — PGEN-RGX-0079 fix: invalid braced escapes rejected (no silent misparse)

- **Downstream-driven fix** for PGEN-RGX-0079. Invalid braced escapes (`\o{1239}`, `\o{8}`, `\o{}`, `\o{12abc}`, `\o{12 34}`) are now REJECTED at parse time instead of silently misparsing as `simple_escape("o")` + `counted_quantifier{1239,1239}` (or literal pieces). Same misparse class as PGEN-RGX-0006 (closed in 1.1.3); 0079 is the residual surface area where the 0006 fix only handled valid-octal-digit content.
- **Audit-recommended `\x{12g}` and `\p{!}` cases also fixed** in the same slice (the bug report flagged these as part of the same audit).
- **Pre-fix:** PEG dispatch tried `octal_escape "o{" octal_digits ...` which failed on non-octal content, then fell through to `simple_escape` matching just `\o`. The remaining `{1239}` then parsed as `counted_quantifier{1239,1239}`. Result: parse SUCCEEDED with an `o` repeated 1239 times — structurally wrong AST, not a rejection. PCRE2 rejects with "error 164: non-octal character in \o{}".
- **Fix:** Added negative-lookahead guards to `simple_escape` to block the brace-form fallback:
  ```ebnf
  simple_escape = !"o{" !"x{" !"p{" !"P{" any_char
                    -> {type: "escape", kind: "shorthand", char: $5}
  ```
- **Same accept set for valid escapes.** Bare `\o`/`\x`/`\p`/`\P` (no following `{`) still match as `simple_escape` since the lookaheads require BOTH chars to match. Only the `\X{...}` brace-form fallback is blocked.
- **`\u{...}` already rejected by host-side validator** (slice 15 note) — no `!"u{"` lookahead needed.
- **Annotation index shift:** `simple_escape` annotation `char:$1` → `char:$5` due to 4 added negative-lookahead slots before `any_char`.
- **Reproducer matrix verified:**
  - REJECT: `\o{1239}`, `\o{8}`, `\o{}`, `\o{12abc}`, `\o{12 34}` (all 5 from the bug report)
  - REJECT (audit): `\x{12g}`, `\p{!}`
  - ACCEPT (sanity): `\o{777}`, `\o{0}`, `\o{12}`, `\xFF`, `\x{1F}`, `\pL`, `\p{Lu}`, `\P{Nd}`, `\d`, `\w`, `\s`, `\.`
- **Regression test:** `regex_parser_pgen_rgx_0079_invalid_braced_escapes_rejected_not_misparsed` in `rust/src/embedding_api.rs` pins both the reject-set (7 patterns) and accept-set (12 patterns).
- Public API surface unchanged.
- Regex AST schema version stays `1`.
- **Bug ledger update:** `REGEX-0079` status moves from "Acknowledged" to "Released" (released in `1.1.73`).

## Release 1.1.72 / Contract 1.1.74 Highlights — PGEN-RGX-0080 fix: counted_quantifier accepts inner whitespace (PCRE2-conformance)

- **Downstream-driven fix** for PGEN-RGX-0080. Counted quantifier `{m,n}` now accepts whitespace at every position between `{` and `}`, matching PCRE2 default-mode behavior per `pcre2pattern(3) §"Repetition"` ("spaces and tabs may appear at any point inside the curly brackets").
- **Pre-fix:** Only outer-boundary whitespace worked (`a{ 1,2 }`). Whitespace abutting the comma (`a{ 1 , 2 }`, `a{1 ,2}`, `a{1, 2}`) caused the rule to fail and the parser to fall back to per-character literal pieces — a structurally-wrong successful parse (10 separate atoms for `a{ 1 , 2 }` instead of 1 quantified atom).
- **Fix:** `counted_quantifier_body` rule rewritten to allow `ws?` at every position between digits, comma, and digits.
  - Before: `digits "," digits ws? | digits "," ws? | digits ws? | "," ws? digits`
  - After: `digits ws? "," ws? digits ws? | digits ws? "," ws? | digits ws? | "," ws? digits`
- **Reproducer matrix verified — all 5 patterns now produce identical `quantifier:{min:1, max:2}`:**
  - `a{1,2}` ✓
  - `a{ 1,2 }` ✓
  - `a{ 1 , 2 }` ✓ (was 10 literal pieces)
  - `a{1 ,2}` ✓ (was 7 literal pieces)
  - `a{1, 2}` ✓ (was 7 literal pieces)
- **Regression test:** `regex_parser_pgen_rgx_0080_counted_quantifier_accepts_inner_whitespace` in `rust/src/embedding_api.rs` pins the typed-shape across the 5-pattern matrix.
- **PCRE2 conformance:** testinput1:6679 (`/a{ 1 , 2 }/`) stops being a false-negative.
- **`counted_quantifier_body` annotation index updates:** branch 0 annotation changed from `{min:$1, max:$3}` to `{min:$1, max:$5}` (positional shift due to added `ws?` slots before/after the comma). Other 3 branches unchanged.
- Public API surface unchanged.
- Regex AST schema version stays `1`.
- **Bug ledger update:** `REGEX-0080` status moves from "Acknowledged" to "Released" (released in `1.1.72`).

## Release 1.1.71 / Contract 1.1.73 Highlights — slice 42: quoted_class_range_atom typed (closes class_range start/end end-to-end for the PCRE2 `\Q...\E` form)

- **Internal-driven shape work** (no downstream report). Sub-rule typing slice — last small typed-shape opportunity in the char_class subtree.
- **Rule changed:** `quoted_class_range_atom = "\\Q" quoted_class_literal_char "\\E" -> {type:"class_quoted_range_atom", char:$2}`.
- **AST shape change (visible inside `class_range.start` / `class_range.end` for the PCRE2 quoted-class-range form):**
  - Before: `[\Qa\E-\Qz\E]` → `body:[{type:"class_range", start:["\\Q", "a", "\\E"], end:["\\Q", "z", "\\E"]}]` (raw 3-element seq for the quoted atoms).
  - After: `body:[{type:"class_range", start:{type:"class_quoted_range_atom", char:"a"}, end:{type:"class_quoted_range_atom", char:"z"}}]` (typed objects).
- **`class_range.start` / `class_range.end` now end-to-end typed across all 3 class_atom branches:** `quoted_class_range_atom` (slice 42), `class_range_escape` (slice 29's `-> $2` passthrough surfaces the typed escape_unit), `class_literal` (slice 15's clean string).
- Public API surface unchanged.
- Regex AST schema version stays `1`.

## Release 1.1.70 / Contract 1.1.72 Highlights — slice 40: modifier_item per-branch typed (cleans `[]` interleaving — closes inline_modifiers spec end-to-end)

- **Internal-driven shape work** (no downstream report). Closes `inline_modifiers.spec` and `scoped_inline_modifiers.spec` end-to-end. Eliminates the `[]` interleaving introduced in slice 39's set/unset arrays.
- **Rule changed:** `modifier_item` split from 3 branches with internal optionals into 5 explicit branches:
  - `"a" ascii_restrict_modifier -> {char:"a", restrict:$2}` (with restrict suffix)
  - `"a" -> "a"` (alone)
  - `"xx" -> "xx"` (doubled)
  - `"x" -> "x"` (single)
  - `modifier_char` (passthrough; implicit `$1` returns the matched char)
- **AST shape change (visible inside `spec.seq.set` / `spec.seq.unset`):**
  - `(?ix)` → `set:["i", "x"]`. Was `set:["i", "x", []]` (slice 39).
  - `(?ax)` → `set:["a", "x"]`. Was `set:["a", [], "x", []]`.
  - `(?aDx)` → `set:[{char:"a", restrict:"D"}, "x"]` (mixed string + object).
  - `(?xx)` → `set:["xx"]` (matched the doubled-x branch).
  - `(?ix-m)` → `set:["i", "x"], unset:["m"]`. Was `set:["i", "x", []], unset:["m"]`.
- **Same accept set as the 3-branch form.** PEG ordering tries longest forms first: `"a" ascii_restrict_modifier` before bare `"a"`; `"xx"` before bare `"x"`. Successful match commits; failure backtracks to the next branch. Tested with `aD`, `a`, `xx`, `x`, modifier_char chars — all dispatch correctly.
- **`(?aDx)` mixed shape:** `set` array contains `{char, restrict}` object for the `aD` item and bare strings for plain chars. Consumer dispatches: `match item { Value::String(s) => simple, Value::Object(o) => o.get("char")/o.get("restrict") }`.
- **`inline_modifiers.spec` and `scoped_inline_modifiers.spec` now end-to-end typed.** Combined with slice 24 (atom-level `kind:"inline_modifiers"`) + slice 31 (`spec:{reset, seq}`) + slice 39 (`seq:{set, unset}`) + slice 40 (clean items in set/unset).
- Public API surface unchanged.
- Regex AST schema version stays `1`.

## Release 1.1.69 / Contract 1.1.71 Highlights — slice 39: modifier_seq + modifier_group typed (`{set, unset}` shape)

- **Internal-driven shape work** (no downstream report). Sub-rule typing slice — closes inline_modifiers/scoped_inline_modifiers `spec` one more level.
- **Rules changed:**
  - `modifier_seq` split from 2 branches `modifier_group ("-" modifier_group)? | "-" modifier_group` into 3 explicit branches:
    - `modifier_group "-" modifier_group -> {set:$1, unset:$3}`
    - `modifier_group -> {set:$1, unset:[]}`
    - `"-" modifier_group -> {set:[], unset:$2}`
  - `modifier_group = modifier_item+ -> [$1**]` (flat array of modifier_items).
- **AST shape change (visible inside `inline_modifiers.spec.seq` / `scoped_inline_modifiers.spec.seq`):**
  - `(?i)` → `spec:{reset:false, seq:{set:["i"], unset:[]}}`. Was `spec:{reset:false, seq:[[...], []]}`.
  - `(?ix-m)` → `spec:{reset:false, seq:{set:["i", "x", []], unset:["m"]}}`.
  - `(?-i)` → `spec:{reset:false, seq:{set:[], unset:["i"]}}`.
  - `(?^i)` → `spec:{reset:true, seq:{set:["i"], unset:[]}}`.
- **Set/unset arrays may have interleaved `[]` markers** for optional-sub-element items: `(?ix)` → `set:["i", "x", []]` (the trailing `[]` is the un-matched `"x"?` slot for the `"x" "x"?` modifier_item branch). Per-rule typing of `modifier_item` (which would clean these — split `"x" "x"?` into `"xx" | "x"`, type `"a" ascii_restrict_modifier?` to `{char, restrict}`) is a separate concern. For most simple cases (`(?i)`, `(?-i)`, `(?ix-m)`), set/unset are clean arrays of single-char strings.
- **`modifier_seq` 3-branch split rationale:** annotation language doesn't currently support extracting from a parens-grouped optional pair (`("-" modifier_group)?`). Splitting into 3 explicit branches gives the cleanest typed shape. Same accept set; PEG tries longest form first.
- Public API surface unchanged.
- Regex AST schema version stays `1`.

## Release 1.1.68 / Contract 1.1.70 Highlights — slice 38: returned_capture_subroutine outer typed

- **Internal-driven shape work** (no downstream report). Sub-rule typing slice — closes the with-captures variant of `subroutine_call.target` outer level.
- **Rule changed:** `returned_capture_subroutine = subroutine_target returned_capture_group_list -> {subroutine:$1, captures:$2}`.
- **AST shape change (visible inside `subroutine_call.target` for branch 0 / with-captures form):**
  - Before: `(?&name(1))` → `target:[<typed_subroutine_target>, <raw_capture_list>]` (raw 2-element seq).
  - After: `(?&name(1))` → `target:{subroutine:{kind:"named", name:"name"}, captures:["(", {sign:[], value:1}, [], ")"]}`.
- **Inner field named `subroutine` (not `target`)** to avoid `target.target.kind` field path collision with the outer `subroutine_call.target`. Consumer reads `obj.target.subroutine.kind` for the typed form (named/python_named/recursion/numeric) and `obj.target.captures` for the capture list.
- **`captures` still raw shape.** The list itself (`returned_capture_group_list`) is still the parens-grouped repetition `["(", first_group, [<comma-pair>...], ")"]`. Per-rule typing of the list (would deliver a flat array of typed captures) requires either annotation language extension to extract from parens-grouped pairs, or a grammar restructuring to a recursive pair form. Saved for a follow-up slice.
- Public API surface unchanged.
- Regex AST schema version stays `1`.

## Release 1.1.67 / Contract 1.1.69 Highlights — slice 37: version_number `{major, minor}` typed (closes version_condition end-to-end)

- **Internal-driven shape work** (no downstream report). Sub-rule typing slice — closes `version_condition.number` shape.
- **Rule changed:** `version_number` split into 2 explicit branches (instead of `digits ("." digits)?`) so each carries a clean `{major:int, minor:int|null}` typed shape:
  - `digits "." digits -> {major:$1, minor:$3}`
  - `digits -> {major:$1, minor:null}`
- **AST shape change (visible inside `conditional.condition.number`):**
  - `(?(VERSION>=10.0)foo)` → `condition:{kind:"version", operator:">=", number:{major:10, minor:0}}`. Was `number:[10, [".", 0]]` (raw 2-element with parens-grouped pair).
  - `(?(VERSION>=11)foo)` → `number:{major:11, minor:null}`.
  - `(?(VERSION=10.40)foo)` → `number:{major:10, minor:40, operator:"="}`.
- **Why split into 2 branches:** the annotation language doesn't currently support extracting from a parens-grouped optional pair via positional or field access. Splitting into explicit branches gives the cleanest typed shape with `null` (not `[]`) for the absent-minor case. Same accept set as the original single-branch form (PEG tries longer form first).
- **`version_condition` now end-to-end typed.** Combined with slice 32's outer typing: `(?(VERSION>=10.0)foo)` surfaces as `condition:{kind:"version", operator:">=", number:{major:10, minor:0}}`.
- Public API surface unchanged.
- Regex AST schema version stays `1`.

## Release 1.1.66 / Contract 1.1.68 Highlights — slice 36: condition_assertion / alpha_condition_assertion / condition_callout_assertion / condition_callout typed (closes the condition Or-of-9 fully)

- **Internal-driven shape work** (no downstream report). Closes the remaining 4 of the 9 condition Or-alternatives that surface inside `conditional.condition`. Combined with slice 32's 3 (define_condition / version_condition / recursion_condition), 7 of the 9 are now typed. The 2 remaining (`name_ref` and `name`) are reused outside condition context and stay as bare strings.
- **Rules changed:**
  - `condition_assertion` per-branch typed (4 branches + 1 passthrough):
    - `"?=" pattern -> {kind:"lookahead", positive:true, body:$2}`
    - `"?!" pattern -> {kind:"lookahead", positive:false, body:$2}`
    - `"?<=" pattern -> {kind:"lookbehind", positive:true, body:$2}`
    - `"?<!" pattern -> {kind:"lookbehind", positive:false, body:$2}`
    - `alpha_condition_assertion` (passthrough via implicit `$1`)
  - `alpha_condition_assertion = "*" atomic_alpha_lookaround_name ":" pattern? -> {kind:"alpha_lookaround", name:$2, body:$4}`. Parallels slice 23's atom-level `alpha_lookaround` typing.
  - `condition_callout = "?C" callout_arg? ")" -> {kind:"callout", arg:$2}`. Inside-condition variant of the atom-level `callout` (without the leading `(?` since the surrounding `(?(...)` already consumed it). Same `{kind, arg}` shape; `arg` is the typed `callout_arg` (digits → typed int, or typed callout_string from slice 33, or `[]` un-matched).
  - `condition_callout_assertion = condition_callout "(" condition_assertion -> {kind:"callout_assertion", callout:$1, assertion:$3}`. Wraps the 2 sub-shapes.
- **AST shape change (visible inside `conditional.condition`):**
  - `(?(?=foo)yes)` → `condition:{kind:"lookahead", positive:true, body:<pattern>}` (was 3-element raw seq).
  - `(?(?!bar)yes)` → `condition:{kind:"lookahead", positive:false, body:<pattern>}`.
  - `(?(?<=baz)yes)` → `condition:{kind:"lookbehind", positive:true, body:<pattern>}`.
  - `(?(?<!qux)yes)` → `condition:{kind:"lookbehind", positive:false, body:<pattern>}`.
  - `(?(*pla:foo)yes)` → `condition:{kind:"alpha_lookaround", name:"pla", body:<pattern>}`.
  - `(?((?C42)(?=foo))yes)` → `condition:{kind:"callout_assertion", callout:{kind:"callout", arg:42}, assertion:{kind:"lookahead", positive:true, body:<pattern>}}`.
- **`kind` value collisions with slice 23's atom-level lookaround typing are intentional.** Both produce `{kind:"lookahead", positive, body}` — the distinguishing field is `type:"atom"` (atom-level only). Inside `conditional.condition`, there's no `type` field. Consumer dispatches first on `condition.kind`, then on contextual surroundings.
- **`condition` Or-of-9 status after slice 36:**
  - Typed: `define_condition` (slice 32), `version_condition` (slice 32), `recursion_condition` (slice 32, ×2), `condition_callout_assertion` (slice 36), `condition_assertion` (slice 36, ×4 branches + passthrough), `alpha_condition_assertion` (slice 36).
  - Untyped (reused outside condition context): `name_ref` (clean string), `name` (clean string), `signed_digits` (`{sign, value}`), `digits` (typed int).
- Public API surface unchanged.
- Regex AST schema version stays `1`.

## Release 1.1.65 / Contract 1.1.67 Highlights — slice 35: directive_payload_suffix typed + directive_payload_simple regex-literal rewrite (closes directive_verb.body.payload end-to-end)

- **Internal-driven shape work** (no downstream report). Sub-rule typing slice — closes the `payload` field inside `directive_verb.body`.
- **Rules changed:**
  - `directive_payload_suffix` per-branch typed `{separator, value}`:
    - `":" directive_payload_simple? -> {separator: ":", value: $2}`
    - `"=" directive_payload_simple? -> {separator: "=", value: $2}`
  - `directive_payload_simple` rewritten from `directive_payload_char*` chain to `/([^)]*)/` regex literal — emits clean string Terminal of the payload body. Same pattern as `comment_text` from slice 20.
- **AST shape change (visible inside `directive_verb.body.payload`):**
  - `(*MARK:foo)` → `body:{kind:"named", name:"MARK", payload:{separator:":", value:"foo"}}`. Was `payload:[":", ["f","o","o"]]`.
  - `(*COMMIT)` (no payload) → `payload:[]` (un-matched optional `directive_payload_suffix?` slot — consumer maps to null).
  - `(*:short)` (mark_shorthand) → `body:{kind:"mark_shorthand", payload:"short"}` — `payload` is now a clean string (`directive_payload_simple` regex-literal rewrite directly applies).
- **`directive_verb.body` now end-to-end typed.** All 3 sub-rule levels (body / named|shorthand / payload) produce typed shapes.
- Public API surface unchanged.
- Regex AST schema version stays `1`.

## Release 1.1.64 / Contract 1.1.66 Highlights — slice 34: directive_body / directive_named / directive_mark_shorthand typed + directive_name regex-literal rewrite

- **Internal-driven shape work** (no downstream report). Sub-rule typing slice — types the inner shape that shows up under `directive_verb.body`.
- **Rules changed:**
  - `directive_named -> {kind:"named", name:$1, payload:$2}`
  - `directive_mark_shorthand -> {kind:"mark_shorthand", payload:$2}`
  - `directive_name` rewritten from `directive_name_start directive_name_continue*` chain to `/([A-Za-z][A-Za-z0-9_\-]*)/` regex literal — emits clean string Terminal of the matched verb name.
- **AST shape change (visible inside `directive_verb.body`):**
  - `(*MARK:foo)` → `body:{kind:"named", name:"MARK", payload:[":", ["f","o","o"]]}`. Was `body:[["M", ["A","R","K"]], [":", [...]]]` (raw chain of name + payload).
  - `(*COMMIT)` → `body:{kind:"named", name:"COMMIT", payload:[]}`.
  - `(*:bar)` → `body:{kind:"mark_shorthand", payload:["b","a","r"]}`.
- **`directive_name` regex-literal rewrite** continues the multi-char-chain → regex-literal pattern from slices 11/15/16/17/20/29 (name, hex_digits, octal_digits, prop_name, comment_text, etc.). `name` now a clean string ("MARK", "COMMIT", "ACCEPT", "FAIL", etc.) instead of a 2-element chain.
- **`payload` carries raw `directive_payload_suffix` / `directive_payload_simple` shape.** Per-rule typing of the payload (would unify to `{separator:":", value:"foo"}` or similar) is a separate concern.
- Public API surface unchanged.
- Regex AST schema version stays `1`.

## Release 1.1.63 / Contract 1.1.65 Highlights — slice 33: callout_string typed (8 quote-form variants)

- **Internal-driven shape work** (no downstream report). Sub-rule typing slice — types the 8 callout-string quote variants that surface inside `callout.arg`.
- **Rules changed:**
  - `callout_backtick_string -> {quote:"backtick", payload:$2}`
  - `callout_single_string -> {quote:"single", payload:$2}`
  - `callout_double_string -> {quote:"double", payload:$2}`
  - `callout_caret_string -> {quote:"caret", payload:$2}`
  - `callout_percent_string -> {quote:"percent", payload:$2}`
  - `callout_hash_string -> {quote:"hash", payload:$2}`
  - `callout_dollar_string -> {quote:"dollar", payload:$2}`
  - `callout_brace_string -> {quote:"brace", payload:$2}`
- **AST shape change (visible inside `callout.arg` for string-callout forms):**
  - `(?C\`hello\`)` → `arg:{quote:"backtick", payload:"hello"}` (was `["\`", "hello", "\`"]`).
  - `(?C'world')` → `arg:{quote:"single", payload:"world"}`.
  - `(?C"dq")` → `arg:{quote:"double", payload:"dq"}`.
  - `(?C{brace})` → `arg:{quote:"brace", payload:"brace"}`.
- **`quote` is a text label, not the literal delimiter character.** Discovered during this slice that PGEN's bootstrap annotation parser does NOT support `"\""` (escaped double-quote) inside annotation string literals — it silently emits a "/* WARNING: Return annotation ... failed to parse */" block and falls back to the raw shape. Switched all 8 forms to text labels for uniformity. Saved as a workflow gotcha.
- **Numeric callout `arg`:** `(?C42)` continues to surface `arg:42` (typed int via `digits` @transform — slice 1). Consumer dispatches: object → string callout; number → numeric callout; `[]` → empty `(?C)`.
- Public API surface unchanged.
- Regex AST schema version stays `1`.

## Release 1.1.62 / Contract 1.1.64 Highlights — slice 32: define_condition / version_condition / recursion_condition typed (3 of 9 condition Or-alternatives now typed)

- **Internal-driven shape work** (no downstream report). Sub-rule typing slice — types 3 of the 9 condition Or-alternatives that surface inside `conditional.condition`.
- **Rules changed:**
  - `define_condition = "DEFINE" -> {kind:"define"}` — disambiguates from a `name`/`name_ref` string condition that happens to match `"DEFINE"` (rare but semantically distinct).
  - `version_condition = "VERSION" version_operator version_number -> {kind:"version", operator:$2, number:$3}`. `operator` is `">="` or `"="`; `number` is the raw `version_number` shape (`digits ("." digits)?` — major.minor pair).
  - `recursion_condition` per-branch:
    - `"R" digits? -> {kind:"recursion", group:$2}` — `group` is `[]` (`(?(R)...)` no group ref) or typed int (`(?(R3)...)` numbered ref).
    - `"R&" name -> {kind:"recursion_named", name:$2}` — named recursion ref.
- **AST shape change (visible inside `conditional.condition`):**
  - `(?(DEFINE)foo)` → `condition:{kind:"define"}`. Was bare string `"DEFINE"`.
  - `(?(VERSION>=10.0)foo)` → `condition:{kind:"version", operator:">=", number:[10, [".", 0]]}`. Was 3-element raw seq.
  - `(?(R)bar)` → `condition:{kind:"recursion", group:[]}`. Was `["R", []]`.
  - `(?(R3)baz)` → `condition:{kind:"recursion", group:3}` (typed int from digits @transform).
  - `(?(R&name)abc)` → `condition:{kind:"recursion_named", name:"name"}`.
- **6 of 9 condition Or-alternatives now disambiguated.** The remaining 6 (`condition_callout_assertion`, `condition_assertion`, `name_ref`, `name`, `signed_digits`, `digits`) are reused outside the condition context and weren't wrapped in `{kind: ...}` to avoid changing their shape across all callers. Consumer dispatches by inspecting condition shape:
  - Object with `kind`: typed condition (define / version / recursion / recursion_named). 
  - Object with `sign`/`value`: `signed_digits` (numeric with sign).
  - Number: `digits` (typed int).
  - String: `name`/`name_ref` (named ref). NOTE — `name` matching `"DEFINE"` is now disambiguated from `define_condition` because the latter wraps as `{kind:"define"}`.
  - Other: `condition_callout_assertion` / `condition_assertion` (not yet typed; raw shape).
- Public API surface unchanged.
- Regex AST schema version stays `1`.

## Release 1.1.61 / Contract 1.1.63 Highlights — slice 31: modifier_spec typed

- **Internal-driven shape work** (no downstream report). Sub-rule typing slice — types the inner shape that shows up under `inline_modifiers.spec` and `scoped_inline_modifiers.spec`.
- **Rule changed:**
  - `modifier_spec` per-branch annotations:
    - `"^" modifier_seq? -> {reset:true, seq:$2}` (the `(?^...)` form that resets all flags first)
    - `modifier_seq -> {reset:false, seq:$1}` (the plain form)
- **AST shape change (visible inside `inline_modifiers.spec` / `scoped_inline_modifiers.spec`):**
  - `(?i)` → `spec:{reset:false, seq:[["i"], []]}`. Was `spec:[[...], []]` (raw 2-element).
  - `(?^i)` → `spec:{reset:true, seq:[["i"], []]}` — `reset` boolean distinguishes the form.
  - `(?ix-m)` → `spec:{reset:false, seq:[["i", ["x", []]], ["-", ["m"]]]}`.
- **`seq` carries the raw `modifier_seq` shape.** Per-rule typing of `modifier_seq` / `modifier_group` / `modifier_item` (which would unify the flag-set into `{set:["i", "x"], unset:["m"]}` shape) is a separate concern. Atom-level dispatch on `reset` is what slice 31 delivers.
- Public API surface unchanged.
- Regex AST schema version stays `1`.

## Release 1.1.60 / Contract 1.1.62 Highlights — slice 30: subroutine_target typed (subroutine_call.target now end-to-end typed)

- **Internal-driven shape work** (no downstream report). Sub-rule typing slice — types the inner shape that shows up under already-typed `subroutine_call.target`.
- **Rule changed:**
  - `subroutine_target` per-branch annotations:
    - `"&" name -> {kind:"named", name:$2}`
    - `"P>" name -> {kind:"python_named", name:$2}` (preserves Python syntax origin, paralleling slices 19/22)
    - `"R" -> {kind:"recursion"}`
    - `signed_digits -> {kind:"numeric", value:$1.value, sign:$1.sign}` (inlines signed_digits' typed `{sign, value}` shape from slice 13)
- **AST shape change (consumer-visible):**
  - Before: `(?&name)` → `{kind:"subroutine_call", target:["&", "name"]}`.
  - After: `(?&name)` → `{kind:"subroutine_call", target:{kind:"named", name:"name"}}`.
  - Before: `(?R)` → `target:"R"`.
  - After: `(?R)` → `target:{kind:"recursion"}`.
  - Before: `(?+1)` → `target:{sign:"+", value:1}` (signed_digits raw shape).
  - After: `(?+1)` → `target:{kind:"numeric", sign:"+", value:1}` (kind-tagged uniform shape).
- **`subroutine_call.target` now end-to-end typed.** All 4 syntactic forms surface as `{kind, ...}` objects with consistent dispatch.
- **Consumer normalization across name-based forms:** `target.kind in {"named", "python_named"}` → name-based subroutine; `target.name` carries the name string in both. Same convention as slice 19's `python_named_backreference` and slice 22's `python_named_group`.
- **`returned_capture_subroutine` (the with-captures form) propagates the typed `subroutine_target` automatically:** `(?<target>(<groups>))` → `target:{<typed subroutine_target>, <capture-list raw shape>}`. Sub-rule typing of `returned_capture_subroutine` and `returned_capture_group_list` is a separate concern.
- Public API surface unchanged.
- Regex AST schema version stays `1`.

## Release 1.1.59 / Contract 1.1.61 Highlights — slice 29: class_range / quoted_class_literal / class_range_escape typed (char_class sub-rule typing)

- **Internal-driven shape work** (no downstream report). First sub-rule typing slice — typing the inner shapes that show up under the already-typed `char_class` body.
- **Rules changed:**
  - `class_range = class_atom class_zero_width* "-" class_zero_width* class_atom -> {type:"class_range", start:$1, end:$5}`. Drops the two `class_zero_width*` slots from the typed shape (rare PCRE2 `\E`/`\Q\E` markers around the dash; consumers needing them fall back to raw shape).
  - `quoted_class_literal = "\\Q" quoted_class_literal_char* "\\E" -> {type:"class_quoted_literal", body:$2}`. Parallels `quoted_literal` from slice 18.
  - `class_range_escape = "\\" class_range_escape_unit -> $2`. Transparent passthrough; mirrors slice 14's outer `escape -> $2` annotation. Drops the leading `\` so the typed escape_unit shape (already produced by hex/unicode/octal/control/simple/single_byte/property branches via slices 14-17) surfaces directly.
- **AST shape change (consumer-visible):**
  - Before: `[a-z]` body → `[["a", [], "-", [], "z"]]` (raw 5-element class_range Sequence).
  - After: `[a-z]` body → `[{type:"class_range", start:"a", end:"z"}]`.
  - Before: `[\xA-\xFF]` body → `[[["\\", ["x", "A", []]], [], "-", [], ["\\", ["x", "F", [["F"]]]]]]` (deeply nested).
  - After: `[\xA-\xFF]` body → `[{type:"class_range", start:{type:"escape", kind:"hex", digits:"A"}, end:{type:"escape", kind:"hex", digits:"FF"}}]` — fully typed end-to-end.
  - Before: `[\Qa-z\E]` body → `[["\\Q", ["a", "-", "z"], "\\E"]]`.
  - After: `[\Qa-z\E]` body → `[{type:"class_quoted_literal", body:["a", "-", "z"]}]`.
- **`class_range`'s `class_zero_width*` slots dropped from typed shape.** The two slots exist to handle PCRE2 syntax like `[a\E-z]` where `\E` after `\Q...\E` regions can fall around a class-range dash. They're rare and semantically opaque (PCRE2 just ignores them). The typed shape drops them for a cleaner consumer interface; consumers needing them can fall back to the raw `class_range` shape.
- **Char_class typing now end-to-end inside body for typed branches.** Plain literals (`class_literal`) emit clean strings; ranges emit `{type:"class_range"}` typed objects; class-quoted-literals emit `{type:"class_quoted_literal"}`; escapes emit the typed escape_unit shapes (slices 14-17). The remaining un-typed class_item branches are `quoted_class_range_atom` (already typed by PGEN-RGX-0068 fix), `posix_class` (already typed slice 8), `class_escape` (already propagates typed escape via implicit `$1`), and `stray_class_end_quote` / `empty_quoted_class_literal` (rare auxiliary rules).
- Public API surface unchanged.
- Regex AST schema version stays `1`.
- **Sub-rule typing campaign progress:** First slice. The atom subtree (25/25) is still 100% typed at the outer level; this slice cleans up the most-visible inner shapes used inside `char_class.body`.

## Release 1.1.58 / Contract 1.1.60 Highlights — atom subtree slice 28: extended_class typed (recursive structures all closed)

- **Internal-driven shape work** (no downstream report).
- **Rule changed:** `extended_class = "(?[" extended_class_content "])" -> {type:"atom", kind:"extended_class", body:$2}`.
- **AST shape change:** `(?[abc])` → `{type:"atom", kind:"extended_class", body:["a","b","c"]}` (was `["(?[", <content>, "])"]`).
- **`body` is the raw `extended_class_content` shape** (Quantified-* of extended_class_element). Sub-rule typing of content/element/nested (the recursive set-operation structure) is a separate concern.
- **Empirical:**
  - `(?[abc])` → `body:["a","b","c"]`.
  - `(?[a-z])` → `body:["a","-","z"]` (the `-` is a literal in extended-class set-op syntax).
  - `(?[[abc][def]])` → `body:[["[", ["a","b","c"], "]"], ["[", ["d","e","f"], "]"]]` (nested classes preserved).
  - `(?[])` → `body:[]`.
- Public API surface unchanged.
- Regex AST schema version stays `1`.
- **Atom subtree campaign progress: 25/25 atom alternatives directly typed.** All recursive structures closed. Only the 3 deferred leaf-char alternatives (literal, whitespace_literal, dot) remain as a separate decision (intentionally deferred for AST-volume reasons — typing each leaf char to a 4-field object would inflate AST size 4× for the most common case).

## Release 1.1.57 / Contract 1.1.59 Highlights — atom subtree slice 27: conditional typed

- **Internal-driven shape work** (no downstream report).
- **Rules changed:**
  - `conditional = "(?(" condition ")" yes_branch ("|" no_branch)? ")" -> {type:"atom", kind:"conditional", condition:$2, yes_branch:$4, no_branch:$5}`
  - `conditional_branch = piece* -> [$1**]` (flat array of pieces, paralleling `concatenation`).
- **AST shape change (consumer-visible):**
  - Before: `(?(1)abc)` → 5-element Sequence `["(?(", <condition>, ")", <yes_branch>, [], ")"]`.
  - After: `(?(1)abc)` → `{type:"atom", kind:"conditional", condition:{sign:[], value:1}, yes_branch:[<3 piece objects>], no_branch:[]}`.
  - With else-clause `(?(1)abc|xyz)` → `no_branch:["|", [<3 piece objects>]]` — the parens-grouped pair preserves the `|` separator.
- **`condition` is the heterogeneous Or-of-9 raw shape:** typed `signed_digits` `{sign, value}` for numeric refs (slice 13 propagation); `"DEFINE"` string for `(?(DEFINE)...)`; `["R", []]` 2-element Sequence for recursion conditions; `name` string for named-group refs (already typed by slice 11); etc. Sub-rule typing of `condition` is a separate concern.
- **`no_branch` shape:** `[]` when no else-clause, `["|", <pieces>]` when matched. Consumer reads `no_branch[1]` to extract the actual no-branch pieces, or maps `[]` to null. The `|` separator preservation is intentional — disambiguates "no else-clause" (null/missing) from "empty else-clause" (`["|", []]`).
- **`conditional_branch` flat-piece-array shape** parallels `concatenation`'s `[$1**]` form. Consumer iterates the array directly.
- **Recommended RGX integration steps:**
  1. Update PGEN dependency to the post-`1.1.57` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser` or `make regex_parser_fresh`.
  3. Update any code that walked the raw `["(?(", <condition>, ")", <yes>, <no?>, ")"]` shape to use typed `obj.kind == "conditional"` dispatch + `obj.condition` (heterogeneous shape) + `obj.yes_branch` (piece array) + `obj.no_branch` (`[]` or `["|", <pieces>]`).
- Public API surface unchanged.
- Regex AST schema version stays `1`.
- **Atom subtree campaign progress:** 24/25 atom alternatives directly typed. Remaining 1: `extended_class`. (Plus the 3 deferred leaf-char alternatives.)

## Release 1.1.56 / Contract 1.1.58 Highlights — atom subtree slice 26: char_class outer typed

- **Internal-driven shape work** (no downstream report).
- **Rules changed:**
  - `char_class = "[" negation? class_initial_close? class_body "]" -> {type:"atom", kind:"char_class", negated:$2, initial_close:$3, body:$4}`
  - `negation = "^" -> true` (paralleling `posix_negation` from slice 8 / PGEN-RGX-0076).
  - `class_initial_close = "]" -> true` (`true` for matched, `[]` for un-matched optional slot).
- **AST shape change (consumer-visible):**
  - `[abc]` → `{type:"atom", kind:"char_class", negated:[], initial_close:[], body:["a","b","c"]}`. Was `["[", [], [], <class_body>, "]"]` (5-element Sequence).
  - `[^abc]` → `{kind:"char_class", negated:true, body:["a","b","c"]}`.
  - `[]abc]` (literal `]` first char) → `{kind:"char_class", initial_close:true, body:["a","b","c"]}`.
  - `[^]abc]` → `{negated:true, initial_close:true, body:["a","b","c"]}`.
  - `[[:alpha:]]` → `{kind:"char_class", body:[{type:"posix_class", name:"alpha", negated:[]}]}` — the already-typed `posix_class` shape (slice 8) propagates inside `body`.
- **`negated` and `initial_close` are real booleans** (matched) OR `[]` (un-matched optional slot — consumer maps to false, same convention as `posix_negation`/`negated` in posix_class).
- **`body` is the raw `class_body` shape.** The `class_body` rule is `class_item*` — Quantified of class_items. Each class_item is one of `posix_class` (typed by slice 8), `class_range`, `quoted_class_literal`, `class_literal`, `class_escape`. The typed inner shapes propagate; `class_body` per-rule typing is its own concern.
- **Recommended RGX integration steps:**
  1. Update PGEN dependency to the post-`1.1.56` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser` or `make regex_parser_fresh`.
  3. Update any code that walked the raw `["[", <negation?>, <initial_close?>, <class_body>, "]"]` shape to use typed `obj.kind == "char_class"` dispatch + `obj.negated` + `obj.initial_close` boolean reads + `obj.body` array iteration.
- Public API surface unchanged.
- Regex AST schema version stays `1`.
- **Atom subtree campaign progress:** 23/25 atom alternatives directly typed. Remaining 2 atom alternatives:
  - `conditional` (multi-branch with condition + yes_branch + no_branch).
  - `extended_class` (recursive nested classes).
  - (Plus the 3 deferred leaf-char alternatives — separate decision.)

## Release 1.1.55 / Contract 1.1.57 Highlights — atom subtree slice 25: scan_substring / script_run / subroutine_call typed

- **Internal-driven shape work** (no downstream report). Batched slice — 4 annotations across 3 atom alternatives.
- **Rules changed:**
  - `scan_substring_group = "(*" scan_substring_name ":" returned_capture_group_list pattern? ")" -> {type:"atom", kind:"scan_substring_group", name:$2, captures:$4, body:$5}`
  - `script_run_group = "(*" script_run_name ":" pattern? ")" -> {type:"atom", kind:"script_run_group", name:$2, body:$4}`
  - `subroutine_call` per-branch (both branches collapse to same kind):
    - Branch 0 (with returned captures): `"(?" returned_capture_subroutine ")" -> {type:"atom", kind:"subroutine_call", target:$2}`
    - Branch 1 (plain target): `"(?" subroutine_target ")" -> {type:"atom", kind:"subroutine_call", target:$2}`
- **AST shape change (consumer-visible):**
  - `(*sr:abc)` → `{kind:"script_run_group", name:"sr", body:<pattern>}`. `name` carries `sr`/`script_run`/`asr`/`atomic_script_run` directly.
  - `(*scs:(1)abc)` (with surrounding `(a)` capture so the validator accepts) → `{kind:"scan_substring_group", name:"scs", captures:<raw_capture_list>, body:<pattern>}`.
  - `(?&name)` → `{kind:"subroutine_call", target:["&", "name"]}`.
  - `(?P>name)` → `{kind:"subroutine_call", target:["P>", "name"]}`.
  - `(?R)` → `{kind:"subroutine_call", target:"R"}`.
  - `(?+1)` → `{kind:"subroutine_call", target:{sign:"+", value:1}}` — `signed_digits` already typed by slice 13 propagates through.
- **`subroutine_call` two-branch collapse:** Both branches produce `kind:"subroutine_call"` with `target` carrying the inner shape. Branch 0's `target` is a `returned_capture_subroutine` (subroutine_target + returned_capture_group_list); branch 1's `target` is just a subroutine_target. Consumer inspects `target` shape to determine the syntactic form.
- **Sub-rule shapes deferred:** `returned_capture_group_list`, `returned_capture_subroutine`, `subroutine_target` carry raw shapes. Per-rule typing is a separate concern.
- **Pre-existing host-validator note:** PGEN's host-side compile validator rejects scan_substring capture-list references that don't have a corresponding group in the surrounding pattern. The slice 25 annotation is correct when the validator allows the input through; for inputs the validator rejects, no AST is produced. Out of scope for this slice.
- Public API surface unchanged.
- Regex AST schema version stays `1`.
- **Atom subtree campaign progress:** 22/25 atom alternatives directly typed. Remaining 3 atom alternatives:
  - **Leaf chars (deferred — high-volume):** `literal`, `whitespace_literal`, `dot`.
  - **Recursive structures:** `char_class` outer, `conditional`, `extended_class`.
  - (Note: counted differently — the leaves are 3 separate alternatives but conceptually one decision; recursive structures are 3 separate alternatives.)

## Release 1.1.54 / Contract 1.1.56 Highlights — atom subtree slice 24: inline-modifier / callout / directive_verb / code_block typed

- **Internal-driven shape work** (no downstream report). Batched slice — 6 annotations across 5 atom alternatives (code_block has 2 branches both producing `kind:"code_block"`).
- **Rules changed:**
  - `inline_modifiers = "(?" modifier_spec? ")" -> {type:"atom", kind:"inline_modifiers", spec:$2}`
  - `scoped_inline_modifiers = "(?" modifier_spec ":" pattern? ")" -> {type:"atom", kind:"scoped_inline_modifiers", spec:$2, body:$4}`
  - `callout = "(?C" callout_arg? ")" -> {type:"atom", kind:"callout", arg:$2}`
  - `directive_verb = "(*" directive_body ")" -> {type:"atom", kind:"directive_verb", body:$2}`
  - `code_block_plain = "(?{" code_content "})" -> {type:"atom", kind:"code_block", lang:null, content:$2}`
  - `code_block_lang = "(?{" code_lang ":" ws? code_content "})" -> {type:"atom", kind:"code_block", lang:$2, content:$4}`
- **AST shape change (consumer-visible):**
  - `(?i)` → `{type:"atom", kind:"inline_modifiers", spec:[["i"], []]}`. `spec` carries raw `modifier_spec` shape (sub-rule typing is a separate concern).
  - `(?i:abc)` → `{type:"atom", kind:"scoped_inline_modifiers", spec:<modifier_spec>, body:<pattern>}`.
  - `(?C42)` → `{type:"atom", kind:"callout", arg:42}` (callout_arg's digits sub-rule is already typed-int via `@transform`).
  - `(*MARK:foo)` → `{type:"atom", kind:"directive_verb", body:<raw_directive_body>}`.
  - `(?{print})` → `{type:"atom", kind:"code_block", lang:null, content:<chars>}`. `lang:null` distinguishes plain form.
  - `(?{lua: print})` → `{type:"atom", kind:"code_block", lang:"lua", content:<chars>}`.
- **`code_block` two-branch collapse:** Both `code_block_plain` and `code_block_lang` produce `kind:"code_block"`, distinguished by `lang` (null vs string). Consumer always reads `obj.lang` and `obj.content` — no need to dispatch on which branch matched.
- **`spec`/`body`/`arg`/`content` carry raw shapes.** Sub-rule typing (modifier_spec, callout_arg, directive_body, code_content) is left to follow-up slices. Atom-level dispatch on `kind` is what slice 24 delivers.
- Public API surface unchanged.
- Regex AST schema version stays `1`.
- **Atom subtree campaign progress:** 19/25 atom alternatives directly typed (counting code_block as 1 atom alternative; the 2 branches collapse). Remaining ~6 atom alternatives: literal, whitespace_literal, dot, char_class outer, conditional, scan_substring_group, script_run_group, extended_class, subroutine_call.

## Release 1.1.53 / Contract 1.1.55 Highlights — atom subtree slice 23: lookaround family typed (7 sub-rules)

- **Internal-driven shape work** (no downstream report). Largest slice yet — 7 annotations across 7 lookaround sub-rules in one batch.
- **Rules changed:**
  - `lookahead_pos = "(?=" pattern ")" -> {type:"atom", kind:"lookahead", positive:true, body:$2}`
  - `lookahead_neg = "(?!" pattern ")" -> {type:"atom", kind:"lookahead", positive:false, body:$2}`
  - `lookbehind_pos = "(?<=" pattern ")" -> {type:"atom", kind:"lookbehind", positive:true, body:$2}`
  - `lookbehind_neg = "(?<!" pattern ")" -> {type:"atom", kind:"lookbehind", positive:false, body:$2}`
  - `non_atomic_lookahead_pos = "(?*" pattern ")" -> {type:"atom", kind:"non_atomic_lookahead", positive:true, body:$2}`
  - `non_atomic_lookbehind_pos = "(?<*" pattern ")" -> {type:"atom", kind:"non_atomic_lookbehind", positive:true, body:$2}`
  - `alpha_lookaround = "(*" alpha_lookaround_name ":" pattern? ")" -> {type:"atom", kind:"alpha_lookaround", name:$2, body:$4}`
- **AST shape change (consumer-visible):**
  - Before: `(?=foo)` → `["(?=", <pattern>, ")"]` (3-element Sequence).
  - After: `(?=foo)` → `{type:"atom", kind:"lookahead", positive:true, body:<pattern>}`.
- **`kind` + `positive` design:** `lookahead_pos`/`lookahead_neg` collapse to `kind:"lookahead"` with `positive:true`/`false` (consistent with property_escape's `negated` field convention). Same for `lookbehind`. Non-atomic forms get distinct `kind` values (`non_atomic_lookahead`/`non_atomic_lookbehind`) since PCRE2 only supports positive variants for them — no need for a `positive:true` boolean (it's always true), but the field is included for uniform consumer code.
- **Alpha-form `(*<name>:...)` carries `alpha_lookaround_name` in `name` field.** PCRE2 admits `pla` / `positive_lookahead` / `nla` / `negative_lookahead` / `plb` / `positive_lookbehind` / `nlb` / `negative_lookbehind` / `napla` / `non_atomic_positive_lookahead` / `naplb` / `non_atomic_positive_lookbehind`. Consumers map by `name` to dispatch on the semantic equivalent.
- **Recommended RGX integration steps:**
  1. Update PGEN dependency to the post-`1.1.53` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser` or `make regex_parser_fresh`.
  3. Update any code that walked the raw `["(?=", <pattern>, ")"]` (or `(?!`/`(?<=`/`(?<!`/`(?*`/`(?<*`/`(*<name>:` equivalents) to use typed `obj.kind` dispatch + `obj.positive` (where present) + `obj.body` (always) + `obj.name` (alpha-form only) field reads.
- Public API surface unchanged.
- Regex AST schema version stays `1`.
- **Atom subtree campaign progress:** 14/25 atom alternatives directly typed (counting `lookaround` as 1 atom alternative now that all 7 sub-rules are typed via `lookaround`'s implicit `-> $1` propagation). Group typing end-to-end. Lookaround family typed end-to-end. 7/7 escape_unit branches typed.

## Release 1.1.52 / Contract 1.1.54 Highlights — atom subtree slice 22: named groups typed (named/python_named)

- **Internal-driven shape work** (no downstream report). Continues the group-typing campaign from slice 21.
- **Rules changed:**
  - `named_group` per-branch annotations producing typed `{type:"atom", kind:"named_group", name:<string>, body:<pattern>}`. Both `(?<name>...)` (angle) and `(?'name'...)` (quote) syntactic forms collapse to `kind:"named_group"`.
  - `python_named_group = "(?P<" name ">" pattern? ")" -> {type:"atom", kind:"python_named_group", name:<string>, body:<pattern>}`.
- **AST shape change (consumer-visible):**
  - Before: `(?<foo>abc)` → `["(?<", "foo", ">", <pattern>, ")"]` (5-element Sequence).
  - After: `(?<foo>abc)` → `{type:"atom", kind:"named_group", name:"foo", body:<pattern>}` (typed object).
- **`kind:"python_named_group"` distinct from `kind:"named_group"`** (paralleling slice 19's `python_named_backreference`/`backreference` distinction). PCRE2 treats them as functionally equivalent for matching, but the syntactic origin is preserved. Consumers normalizing across all name-based group forms: `kind in {"named_group", "python_named_group"}` → name-based group; `name` is the name string in both.
- **Recommended RGX integration steps:**
  1. Update PGEN dependency to the post-`1.1.52` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser` or `make regex_parser_fresh`.
  3. Update any code that walked the raw `["(?<", "foo", ">", <pattern>, ")"]` (or `(?'...'` / `(?P<...>` equivalents) to use typed `obj.kind` dispatch + `obj.name` + `obj.body` field reads.
- Public API surface unchanged.
- Regex AST schema version stays `1`.
- **Atom subtree campaign progress:** 13/25 atom alternatives directly typed (capturing_group, noncapturing_group, named_group, python_named_group, branch_reset_group, atomic_group all counted via `group`'s `-> $1` propagation; the count is "atom alternatives that surface a typed atom shape"). All 6 group sub-rules (capturing/noncapturing/named/python_named under `group`; branch_reset and atomic standalone) are now typed. Group typing is now end-to-end.

## Release 1.1.51 / Contract 1.1.53 Highlights — atom subtree slice 21: simple groups typed (capturing/noncapturing/branch_reset/atomic)

- **Internal-driven shape work** (no downstream report). Largest atom-subtree slice yet — types 4 group forms (5 annotations counting atomic_group's 2 syntactic branches) in one pass.
- **Rules changed:**
  - `capturing_group = "(" pattern? ")" -> {type:"atom", kind:"capturing_group", body:$2}`.
  - `noncapturing_group = "(?:" pattern? ")" -> {type:"atom", kind:"noncapturing_group", body:$2}`.
  - `branch_reset_group = "(?|" pattern? ")" -> {type:"atom", kind:"branch_reset_group", body:$2}`.
  - `atomic_group = "(?>" pattern? ")" -> {type:"atom", kind:"atomic_group", body:$2}` and `"(*atomic:" pattern? ")" -> {type:"atom", kind:"atomic_group", body:$2}` — both syntactic forms produce the same typed shape (PCRE2 treats them as semantically equivalent).
- **AST shape change (consumer-visible):**
  - Before: `(abc)` → `["(", <pattern>, ")"]` (3-element Sequence).
  - After: `(abc)` → `{type:"atom", kind:"capturing_group", body:<pattern>}` (typed object).
- **`body` is the raw pattern shape**, NOT itself typed. Pattern outer typing is a separate slice (the `pattern → alternation → alternative → concatenation → piece+` chain has its own rule-typing story).
- **Empty groups** `()` / `(?:)` emit `body: [[], []]` (the empty alternation shape from `pattern? = alternation?` matched-empty).
- **Recommended RGX integration steps:**
  1. Update PGEN dependency to the post-`1.1.51` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser` or `make regex_parser_fresh`.
  3. Update any code that walked the raw `["(", <pattern>, ")"]` (or sub-rule equivalents) to use typed `obj.kind` dispatch + `obj.body` field read for the pattern content.
- Public API surface unchanged.
- Regex AST schema version stays `1`.
- **Atom subtree campaign progress:** 11/25 atom alternatives directly typed (counting `capturing_group` and `noncapturing_group` separately even though both are sub-rules of `group`; the typing reaches `group`'s output transparently). 7/7 escape_unit branches typed; backreference family fully typed.

## Release 1.1.50 / Contract 1.1.52 Highlights — atom subtree slice 20: comment_group typed

- **Internal-driven shape work** (no downstream report).
- **Rules changed:**
  - `comment_group` annotated `-> {type:"atom", kind:"comment", text:$2}`.
  - `comment_text` rewritten from `comment_char*` (multi-element chain) to `/([^)]*)/` (regex literal) — emits a clean string Terminal of the comment body.
  - The `?` after `comment_text` in `comment_group` body is dropped (the regex literal accepts the empty match, so `?` was redundant).
- **AST shape change:** `(?#hello)` → `{type:"atom", kind:"comment", text:"hello"}` (was `["(?#", [<comment_char chain>], ")"]` 3-element Sequence).
- **Empty comment** `(?#)` now emits `text:""` (a real empty string), not `[]` from the un-matched `?` slot.
- **Char-set coverage:** `comment_text = /([^)]*)/` matches any char except `)`, which is the same semantic coverage as the previous `comment_char*` chain (which enumerated letter/digit/whitespace/special/unicode_char alternatives that together excluded `)`).
- Public API surface unchanged.
- Regex AST schema version stays `1`.
- **Atom subtree campaign progress:** 8/25 atom alternatives directly typed; 7/7 escape_unit branches typed.

## Release 1.1.49 / Contract 1.1.51 Highlights — atom subtree slice 19: python_named_backreference typed

- **Internal-driven shape work** (no downstream report).
- **Rule changed:** `python_named_backreference = "(?P=" name ")" -> {type:"backreference", kind:"python_named", ref:$2}`.
- **AST shape change:** `(?P=foo)` → `{type:"backreference", kind:"python_named", ref:"foo"}` (was `["(?P=", "foo", ")"]` 3-element Sequence; `name` was already a clean string after slice 11).
- **Why a separate `kind` value:** PCRE2 treats `(?P=foo)` as functionally equivalent to `\k<foo>` for matching purposes, but the syntax origin (Python-specific `(?P=...)` vs PCRE2 `\k<...>`) is preserved in `kind` for tooling. Consumers that don't care about syntax origin can normalize: `kind in {"named", "named_braced", "python_named"}` → "name-based backref"; `ref` is the name in all three.
- Public API surface unchanged.
- Regex AST schema version stays `1`.
- **Atom subtree campaign progress:** 7/25 atom alternatives directly typed; 7/7 escape_unit branches typed. Backreference family typing is now end-to-end across all 5 syntactic forms (numeric `\N`, named `\k<...>`/`\k'...'`, named_braced `\k{...}`, subroutine `\g<...>`/`\g'...'`/`\g{...}`/`\g+digit`, python_named `(?P=...)`).

## Release 1.1.48 / Contract 1.1.50 Highlights — atom subtree slice 18: quoted_literal typed

- **Internal-driven shape work** (no downstream report). First atom-subtree slice after the escape subtree closure.
- **Rule changed:**
  - `quoted_literal` annotated `-> {type:"atom", kind:"quoted_literal", body:$2}`. `body` is the array of `quoted_literal_char*` matched chars.
- **AST shape change (consumer-visible):**
  - Before: `\Qhello\E` → `["\\Q", ["h","e","l","l","o"], "\\E"]` (3-element Sequence).
  - After: `\Qhello\E` → `{type:"atom", kind:"quoted_literal", body:["h","e","l","l","o"]}` (typed object).
- **`body` is an array of single-char strings**, one per `quoted_literal_char` match. `quoted_literal_escaped_char` produces 2 chars (the `\` and the tail). Consumers that want the raw string join the array; consumers with semantic needs can distinguish escaped vs raw chars from the array element shapes (escaped chars stay as 2-char strings).
- **Recommended RGX integration steps:**
  1. Update PGEN dependency to the post-`1.1.48` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser` or `make regex_parser_fresh`.
  3. Update any code that walked the raw `["\\Q", <chars>, "\\E"]` shape to use typed `obj.kind == "quoted_literal"` dispatch + `obj.body.join("")` to recover the literal string.
- Public API surface unchanged.
- Regex AST schema version stays `1`.
- **Atom subtree campaign progress:** 6/25 alternatives directly typed (+1 from slice 17 to count quoted_literal); 7/7 escape_unit branches typed (escape subtree closed). Remaining atom alternatives: literal, whitespace_literal, dot, char_class outer, group/conditional/lookaround/atomic_group/scan_substring_group/script_run_group/inline_modifiers/scoped_inline_modifiers/branch_reset_group/callout/directive_verb/extended_class/code_block/comment_group/python_named_backreference/group/subroutine_call.

## Release 1.1.47 / Contract 1.1.49 Highlights — atom subtree slice 17: escape subtree closes (property)

- **Internal-driven shape work** (no downstream report). Closes the escape-subtree typed-shape campaign — all 7 `escape_unit` branches are now typed.
- **Rules changed:**
  - `property_escape` per-branch annotations producing typed `{type:"escape", kind:"property", name:<string>, negated:<bool>}`.
  - `prop_name` rewritten from `prop_name_chars+` chain to `/([A-Za-z0-9 \t\n\r\f\v_:\-=&^]+)/` regex literal — emits clean string Terminal.
  - `short_prop_letter` rewritten from Or-of-single-chars chain to `/([CLMNPSZclmnpsz])/` regex literal.
- **AST shape change (consumer-visible):** PCRE2 `\p{...}`/`\P{...}` (braced) and `\pX`/`\PX` (short) atoms now emit typed `{type, kind, name, negated}` objects. `negated` is a real boolean (`true` for `\P` forms, `false` for `\p` forms) rather than presence-of-`P` structural inference.
  - Before: `\p{Lu}` → `["\\", ["p{", [["L"], ["u"]], "}"]]` (3-level chain with multi-element prop_name).
  - After: `\p{Lu}` → `{type:"escape", kind:"property", name:"Lu", negated:false}` (typed object).
- **Recommended RGX integration steps:**
  1. Update PGEN dependency to the post-`1.1.47` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser` or `make regex_parser_fresh`.
  3. Update any code that walked the raw `["p{", <prop_name chain>, "}"]` shape or that inferred negation from the leading `"p"` vs `"P"` token to use typed `obj.kind == "property"` dispatch + `obj.name` field read + `obj.negated` boolean.
- Public API surface unchanged.
- Regex AST schema version stays `1`.
- **Atom subtree campaign progress:** 5/25 alternatives directly typed; **7/7 escape_unit branches typed** (single_byte, simple, control, hex, unicode, octal, property). The escape subtree is now closed. Remaining atom alternatives: literal, whitespace_literal, dot, quoted_literal, char_class outer, group/modifier/conditional/lookaround/atomic_group/scan_substring_group/script_run_group/directive_verb/extended_class/code_block/comment_group/python_named_backreference/group/inline_modifiers/scoped_inline_modifiers/branch_reset_group/callout/subroutine_call.

## Release 1.1.46 / Contract 1.1.48 Highlights — atom subtree slice 16: escape subtree continues (octal)

- **Internal-driven shape work** (no downstream report). Continues the escape-subtree typed-shape campaign from slice 15.
- **Rules changed:**
  - `octal_escape` per-branch annotations producing typed `{type:"escape", kind:"octal", digits:<octal-string>}`.
  - New `octal_escape_short_payload = /([0-7]{1,3})/` regex literal for the bare 1-3-digit form.
  - `octal_digits` rewritten from `octal_digit+` chain to `/([0-7]+)/` regex literal.
  - Removed duplicate inline `octal_digits` definition near `octal_escape` (was defined twice; kept the canonical definition in the char-categories section).
- **AST shape change (consumer-visible):**
  - Braced `\o{NNN...}` → `{type:"escape", kind:"octal", digits:"NNN..."}`.
  - Bare `\NNN` *inside character classes* (where the `class_range_escape_unit` path reaches the bare octal branch) → `{type:"escape", kind:"octal", digits:"NNN"}`.
  - Bare `\NNN` at atom-level remains parsed as `backreference` (`{type:"backreference", kind:"numeric", index:NNN}`) under the existing PEG ordering — the numeric backref branch shadows the bare-octal branch in `atom`. Pre-existing behavior; not changed by this slice. Disambiguating numeric-backref vs bare-octal at atom-level requires PCRE2-style contextual logic ("if NNN ≤ 9 OR there are NNN capture groups, treat as backref; else octal") that PEG cannot express directly — separate slice if/when warranted.
- **`digits` is a string, not an int.** Consumers parse with `usize::from_str_radix(digits, 8)`. Same constraint as hex/unicode; extending `@transform` to support `from_str_radix` is a separate codegen-feature slice.
- **Recommended RGX integration steps:**
  1. Update PGEN dependency to the post-`1.1.46` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser` or `make regex_parser_fresh`.
  3. Update any code that walked the raw `["o{", ..., <digits chain>, ..., "}"]` shape for braced-octal escapes to use typed `obj.kind == "octal"` dispatch + `obj.digits` field read. Parse with `usize::from_str_radix(obj.digits, 8)`.
- Public API surface unchanged.
- Regex AST schema version stays `1`.
- Atom subtree campaign progress: 5/25 alternatives directly typed; 6/7 escape_unit branches typed. Only remaining un-typed escape_unit branch: `property_escape`.

## Release 1.1.45 / Contract 1.1.47 Highlights — atom subtree slice 15: escape subtree continues (hex/unicode)

- **Internal-driven shape work** (no downstream report). Continues the escape-subtree typed-shape campaign from slice 14.
- **Rules changed:**
  - `hex_escape` per-branch annotations producing typed `{type:"escape", kind:"hex", digits:<hex-string>}`.
  - `unicode_escape` annotated `-> {type:"escape", kind:"unicode", digits:<hex-string>}`.
  - New `hex_escape_short_payload = /([0-9A-Fa-f]{1,2})/` regex literal for the short `\xNN` form.
  - `hex_digits` rewritten from `hex_digit+` (multi-element chain) to `/([0-9A-Fa-f]+)/` (regex literal emitting clean string Terminal).
- **AST shape change (consumer-visible):** PCRE2 `\xF`/`\xFF`/`\x{NNN...}` and `\u{NNN...}` atoms now emit typed `{type, kind, digits}` objects.
  - Before: `\xFF` → `["\\", ["x", "F", [["F"]]]]` (4-level chain).
  - After: `\xFF` → `{type:"escape", kind:"hex", digits:"FF"}` (typed object).
- **`digits` is a string, not an int.** Consumers parse with `usize::from_str_radix(digits, 16)`. The rule's `@transform` is currently hard-coded to `str::parse::<TYPE>().unwrap_or(DEFAULT)`-style which doesn't accommodate `from_str_radix(s, 16)`. Extending the transform machinery is a separate codegen-feature slice.
- **`\u{...}` validator note:** PGEN's host-side compile validator currently rejects `\u{...}` escapes ("unsupported regex escape `\u`"). The annotation IS in place and works correctly when the validator permits the escape; for inputs the validator rejects, no AST is produced. That validator behavior is pre-existing and out of scope for this slice.
- **Recommended RGX integration steps:**
  1. Update PGEN dependency to the post-`1.1.45` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser` or `make regex_parser_fresh`.
  3. Update any code that walked the raw `["\\", ["x", ...]]` shape for hex escapes to use typed `obj.kind == "hex"` dispatch + `obj.digits` field read. Parse with `usize::from_str_radix(obj.digits, 16)`.
- Public API surface unchanged.
- Regex AST schema version stays `1`.
- Atom subtree campaign progress: 5/25 alternatives directly typed; 5/7 escape_unit branches typed.

## Release 1.1.44 / Contract 1.1.46 Highlights — atom subtree slice 14: escape subtree starts (simple/single_byte/control)

- **Internal-driven shape work** (no downstream report). First slice of the escape-subtree typed-shape campaign.
- **Rules changed:** `escape` and 3 of its 7 `escape_unit` branches in `grammars/regex.ebnf`.
  - `escape = "\\" escape_unit -> $2` — transparent wrapper.
  - `single_byte_escape -> {type:"escape", kind:"single_byte"}` — `\C`.
  - `simple_escape -> {type:"escape", kind:"shorthand", char:$1}` — `\d`/`\w`/`\s`/`\.`/`\\`/etc.
  - `control_escape -> {type:"escape", kind:"control", char:$2}` — `\cA`/`\cZ`/`\cz`.
- **AST shape change (consumer-visible):** the most common escape forms (shorthand classes like `\d`/`\w`/`\s`, escaped metacharacters like `\.`/`\\`, single-byte `\C`, control escapes `\cX`) now emit a typed `{type:"escape", kind:<form>, char?}` object directly.
  - Before: `\d` → atom is `["\\", [[[[[ "d" ]]]]]]` (5-level un-annotated chain).
  - After: `\d` → atom is `{"type":"escape","kind":"shorthand","char":"d"}` (typed object, single field read).
- **Limitation — 4 escape_unit branches still raw.** Hex (`\xFF`/`\x{...}`), unicode (`\u{...}`), octal (`\377`/`\o{...}`), and property (`\p{...}`/`\PL`) escapes still emit their pre-fix raw shapes. Each requires digit-decoding or property-name extraction. Follow-up slices will type them one by one.
- **Recommended RGX integration steps:**
  1. Update PGEN dependency to the post-`1.1.44` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser` or `make regex_parser_fresh`.
  3. Update any code that walked the `["\\", <inner-chain>]` shape for shorthand/control/single_byte escapes to use typed `obj.kind` dispatch + `obj.char` field read.
  4. Keep the existing raw-walking path for hex/unicode/octal/property until follow-up slices type them.
- Public API surface unchanged.
- Regex AST schema version stays `1`.
- Atom subtree campaign progress: 5/25 alternatives directly typed (anchor, posix_class, posix_word_boundary_alias, backreference, escape outer). 3/7 escape_unit branches typed.

## Release 1.1.43 / Contract 1.1.45 Highlights — atom subtree slice 13: signed_digits typing (backref family fully typed end-to-end)

- **Internal-driven shape work** (no downstream report). Direct follow-up to slices 11+12; types the last raw shape in the backref family.
- **Rule changed:** `signed_digits` in `grammars/regex.ebnf`. Annotated `-> {sign: $1, value: $2}` so numeric subroutine refs surface a typed `{sign, value}` object.
- **AST shape change (consumer-visible):** numeric subroutine refs (`\g<1>`, `\g+1`, `\g-3`, `\g42`, etc.) now produce `ref:{sign:..., value:...}` typed objects.
  - Before: `\g<-2>` → `ref:["-", 2]`. After: `ref:{"sign":"-","value":2}`.
  - Before: `\g+1` → `ref:["+", 1]`. After: `ref:{"sign":"+","value":1}`.
  - Before: `\g42` → `ref:[[], 42]`. After: `ref:{"sign":[],"value":42}`.
- **`sign` convention:** `"+"` or `"-"` when matched, `[]` (empty array — un-matched `Quantified-?` slot) when no sign was present. Consumers map `[]` → `null`/unsigned. Same convention as `quantifier.greediness` and `posix_class.negated`. Future coalesce-operator slice will let the rule emit `null` directly.
- **Backreference family typed end-to-end.** All shapes are field-readable:
  - `kind:"numeric"` → read `obj.index` as integer.
  - `kind:"named"` / `kind:"named_braced"` → read `obj.ref` as string.
  - `kind:"subroutine"` → read `obj.ref` as string (named) OR `obj.ref.sign` + `obj.ref.value` (numeric).
- **Recommended RGX integration steps:**
  1. Update PGEN dependency to the post-`1.1.43` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser` or `make regex_parser_fresh`.
  3. Update any code that walked the `[<sign?>, <int>]` 2-element array shape for numeric subroutine refs to read `obj.ref.sign` and `obj.ref.value` directly.
- Public API surface unchanged.
- Regex AST schema version stays `1`.

## Release 1.1.42 / Contract 1.1.44 Highlights — atom subtree slice 12: subroutine_ref cleanup (closes backref family)

- **Internal-driven shape work** (no downstream report). Direct follow-up to slice 11 — closes the named/subroutine-reference family typing started in slice 10.
- **Rules changed:**
  - `subroutine_ref` in `grammars/regex.ebnf` — 4 per-branch annotations (`-> $1` / `-> $2` / `-> $2` / `-> $1`) to drop the angle/quote/brace delimiters and surface the inner `signed_digits_or_name` directly.
  - `braced_subroutine_ref` in `grammars/regex.ebnf` — annotated `-> $3` to extract from `{...}` wrappers.
- **AST shape change (consumer-visible):** `\g<...>` family backreferences now surface clean inner values:
  - `\g<name>` → `ref:"name"` (was `["<", "name", ">"]`).
  - `\g{42}` → `ref:[[], 42]` (was `["{", _, [[], 42], _, "}"]`).
  - `\g<-2>` → `ref:["-", 2]` (was `["<", ["-", 2], ">"]`).
  - `\g+1` → `ref:["+", 1]` (already raw signed_digits, unchanged).
- **Backreference family typing closed.** All 4 backreference kinds now produce clean inner values:
  - `kind:"named"` / `kind:"named_braced"` → `ref:<string>`.
  - `kind:"numeric"` → `index:<int>` (typed integer).
  - `kind:"subroutine"` → `ref:<string>` (named form) OR `[<sign?>, <digit-int>]` (numeric form).
- **Limitation — `signed_digits` still raw.** `signed_digits = sign? digits` is un-annotated; numeric subroutine refs surface as `[<sign?-Quantified>, <typed-int>]`. Consumer dispatch by `ref.is_string()` (named) vs `ref.is_array()` (numeric). Future sub-slice will type `signed_digits` to `{sign:<"+"|"-"|null>, value:<int>}` for cleaner ergonomics.
- **Recommended RGX integration steps:**
  1. Update PGEN dependency to the post-`1.1.42` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser` or `make regex_parser_fresh`.
  3. Update any code that walked subroutine_ref's wrappers (`["<", <inner>, ">"]` etc.) to read the inner directly. For named refs: `obj.ref.as_str()`. For numeric refs: walk `obj.ref.as_array()` for `[<sign>, <int>]`.
- Public API surface unchanged.
- Regex AST schema version stays `1`.

## Release 1.1.41 / Contract 1.1.43 Highlights — atom subtree slice 11: named-ref cleanup (clean name strings)

- **Internal-driven shape work** (no downstream report). Direct follow-up to slice 10's `backreference` typing — surfaces clean name strings throughout the named-reference family.
- **Rules changed:**
  - `name` in `grammars/regex.ebnf` — rewritten from `name_start name_continue*` (multi-element chain producing `[first_char, [rest_chars]]`) to a single regex literal `/((?:[A-Za-z_]|[^\x00-\x7F])(?:[A-Za-z0-9_]|[^\x00-\x7F])*)/` that emits the matched name string as a Terminal directly. `name_start`/`name_continue`/`letter`/`digit`/`unicode_char` sub-rules retained for compatibility but no longer participate in `name`'s body.
  - `name_ref` in `grammars/regex.ebnf` — both branches annotated `-> $2` to extract just the matched name (drops the `<...>` / `'...'` wrappers).
  - `braced_name_ref` in `grammars/regex.ebnf` — annotated `-> $3` to extract from `{...}` wrappers.
- **AST shape change (consumer-visible):** every consumer of `name` now sees a clean name string instead of a character-chain Sequence.
  - `\k<foo>` → `{type:"backreference", kind:"named", ref:"foo"}` (was `ref:["<", <chain>, ">"]`).
  - `\k{foo}` → `{type:"backreference", kind:"named_braced", ref:"foo"}` (was `ref:["{", _, <chain>, _, "}"]`).
  - `(?<foo>...)`, `(?P<foo>...)`, `(?'foo'...)`, `(?P=foo)` — every named group form's `name` slot is now a clean string.
  - Subroutine targets (`(?&name)`, `(?P>name)`) — `name` slot is now clean.
  - Conditions (`(?(name)...)`, `(?(R&name)...)`) — `name` slot is now clean.
- **`subroutine_ref` still un-annotated.** `\g<name>` etc. emit `ref: ["<", "name", ">"]` (the inner `name` is clean, but the angle/brace/quote wrappers remain). Follow-up slice will type `subroutine_ref` to drop the wrappers.
- **Recommended RGX integration steps:**
  1. Update PGEN dependency to the post-`1.1.41` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser` or `make regex_parser_fresh`.
  3. Update any code that walked the raw `name` character chain to read the matched value as a string directly. For backreferences: `obj.kind == "named"` → read `obj.ref.as_str()`. For named groups: read the `name` field of the group atom directly as a string.
  4. For subroutine refs (`\g<name>` etc.), inner `name` is now a clean string within the otherwise-raw `["<", <inner>, ">"]` shape; consumers walking subroutine refs benefit from the partial cleanup but full typing waits on the next slice.
- Public API surface unchanged: `RegexParser::new`, `parser.parse_full_regex()`, `parser.parse_regex()`, `parse_regex_typed()`, `parse_regex_default_ast_dump_named()` keep the same signatures. `ParseNode` and `ParseContent` enum unchanged.
- Regex AST schema version stays `1`.

## Release 1.1.40 / Contract 1.1.42 Highlights — PGEN-RGX-0077 typed-shape fix for `\Q...\E quantifier?` pieces

- **Driven by RGX bug report PGEN-RGX-0077** (`/Users/richarddje/Documents/github/rgx/pgen-issues/PGEN-RGX-0077.yaml`).
- **What was wrong:** for `\Q...\E quantifier?` matched runs, `pattern[0][0]` carried one extra wrapping layer — `[[<N pieces>]]` (1-element array containing the pieces array) instead of the documented flat `[<N pieces>]`. The PCRE2 family-table from the PGEN-RGX-0074 fix (`\Qab*\E{2,}` → 3 pieces, `\Qabc\E?` → 3 pieces, etc.) was structurally correct but consumers walking `pattern[0][0]` saw a 1-element array. RGX's typed-shape walker surfaced this as `pgen AST contract mismatch: expected typed piece object, got array`.
- **Root cause and scope:** the `[$1**]` flatten-spread codegen in `rust/src/ast_pipeline/ast_return_transform.rs` did not peel `Alternative` wrapping before inspecting child content for the unwrap decision. The codegen wraps Or-rule and rule-reference branch results in `Alternative(boxed_inner)`; for `concatenation = piece+ -> [$1**]`, each piece node arrives as `Alternative(piece_inner_node)`. Pre-fix, the inner `match node.content` saw `Alternative` and fell into the `other_content` "push as-is" arm, wrapping the whole Sequence-of-pieces (from `piece_quoted_run_quantified -> [$2**, ...]`) as a single element instead of spreading. Adjacent regression to PGEN-RGX-0075 (which fixed `$1`-on-Quantified auto-peel) on a different codegen path.
- **Fix:** the FlattenSpread codegen now peels `Alternative` recursively before inspecting child content. Also adds a `ParseContent::Json(Value::Array(_))` arm in case a future annotation produces a typed-Json array directly (preventative; not exercised by current grammar but guards against the same family of regressions for any rule that builds `[$N**, ...]` shapes).
- **AST shape change (consumer-visible):** every multi-char `\Q...\E quantifier?` now produces a flat `[<N pieces>]` typed array at `pattern[0][0]`. Empirical proof from the bug-report family table:
  - `\Qab*\E{2,}` → 3 pieces (a, b, *) flat. The trailing `*` carries `quantifier:{type:"quantifier",min:2,max:null,greediness:[]}` — PGEN-RGX-0074's "quantifier binds to last char" doctrine preserved.
  - `\Qab\E{3}` → 2 pieces (a, b{3}) flat.
  - `\Qabcdef\E+` → 6 pieces (a-f) flat.
  - `\Qa\E{3}` and `\Q\E{2}` (degenerate cases) unchanged — they hit the atom-fallback path, not `piece_quoted_run_quantified`, so they were never affected by the bug.
- **Regression-lock test:** `regex_parser_pgen_rgx_0077_quoted_run_quantified_pieces_flat_in_concatenation` in `rust/src/embedding_api.rs` pins the family-table coverage from the bug report (9 multi-char `\Q...\E quantifier?` shapes). Asserts piece count + atom values + quantifier-attached-to-last-piece + no-quantifier-on-inner-pieces. The bug cannot regress without the test failing.
- **Recommended RGX integration steps:**
  1. Update PGEN dependency to the post-`1.1.40` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser` or `make regex_parser_fresh`.
  3. RGX's typed-shape walker should now see flat piece arrays at `pattern[0][0]` for every `\Q...\E quantifier?` source — no adapter changes needed if RGX was already walking the documented flat shape; the bug surface goes away.
- Public API surface unchanged: `RegexParser::new`, `parser.parse_full_regex()`, `parser.parse_regex()`, `parse_regex_typed()`, `parse_regex_default_ast_dump_named()` keep the same signatures. `ParseNode` and `ParseContent` enum unchanged.
- Regex AST schema version stays `1`.

## Release 1.1.39 / Contract 1.1.41 Highlights — atom subtree slice 10: typed `backreference` shape

- **Internal-driven shape work** (no downstream report). Continues the atom-subtree campaign.
- **Rules changed:**
  - `backreference` in `grammars/regex.ebnf` — 4 per-branch annotations producing typed `{type:"backreference", kind:<form>, ...}` objects. Forms: `numeric` (`\1`, `\23`), `named` (`\k<name>`/`\k'name'`), `named_braced` (`\k{name}`), `subroutine` (`\g<...>`/`\g'...'`/`\g{...}`/`\g+1`/`\g42`).
  - `backreference_digits` in `grammars/regex.ebnf` — rewritten from `nonzero_digit digit*` to a regex literal `/([1-9][0-9]*)/` with `@transform: str::parse::<usize>().unwrap_or(0)`, so the rule emits a typed integer directly. Mirrors how `digits` was typed in slice 1.
- **AST shape change (consumer-visible):** every backreference atom is now a typed `{type, kind, ...}` object instead of a 2-element `["\\<prefix>", <inner>]` array.
  - Before: `\1` → `["\\", ["1"]]`; `\23` → `["\\", ["2", ["3"]]]`; `\k<foo>` → `["\\k", ["<", <name-chain>, ">"]]`.
  - After: `\1` → `{"type":"backreference","kind":"numeric","index":1}` (typed integer); `\23` → `{"type":"backreference","kind":"numeric","index":23}`; `\k<foo>` → `{"type":"backreference","kind":"named","ref":<raw name_ref shape>}`.
- **Limitation (deliberate scope):** for branches 1-3 (`named` / `named_braced` / `subroutine`), the `ref` field carries the inner sub-rule's RAW shape — `name_ref`, `braced_name_ref`, and `subroutine_ref` are still un-annotated. Consumers walking the name string need to descend the raw chain. A follow-up slice will type those rules so `ref` becomes a typed `{name: <str>}` (for named) or `{kind:..., value:...}` (for subroutine refs).
- **Recommended RGX integration steps:**
  1. Update PGEN dependency to the post-`1.1.39` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser` or `make regex_parser_fresh`.
  3. Update any code that pattern-matched on the `["\\", <inner>]` 2-tuple at backreference positions to use the typed `obj.kind` dispatch. The numeric form's `index` is now a typed integer ready to use; the named/subroutine forms still require walking `ref` (raw inner shape) for now.
- Public API surface unchanged: `RegexParser::new`, `parser.parse_full_regex()`, `parser.parse_regex()`, `parse_regex_typed()`, `parse_regex_default_ast_dump_named()` keep the same signatures. `ParseNode` and `ParseContent` enum unchanged.
- Regex AST schema version stays `1`.
- Atom subtree campaign progress: 4 of 25 alternatives annotated (anchor, posix_class, posix_word_boundary_alias, backreference).

## Release 1.1.38 / Contract 1.1.40 Highlights — atom subtree slice 9: typed `posix_word_boundary_alias` (closes anchor family)

- **Internal-driven shape work** (no downstream report). Closes the anchor-family typing started in slice 7.
- **Rule changed:** `posix_word_boundary_alias` in `grammars/regex.ebnf`. The 2 branches each got a per-branch `-> {type: "anchor", kind: "<name>"}` annotation. PCRE2's BSD-style word-boundary aliases `[[:<:]]` and `[[:>:]]` now emit the same typed anchor shape as the regular `anchor` rule.
- **AST shape change (consumer-visible):** `[[:<:]]` and `[[:>:]]` atoms emit typed `{type:"anchor", kind:<name>}` objects instead of bare 7-char terminal strings.
  - Before: `[[:<:]]foo[[:>:]]` → `[<bare-string-anchor>, "f", "o", "o", <bare-string-anchor>]`.
  - After: `[[:<:]]foo[[:>:]]` → 5 pieces with anchors as `{"type":"anchor","kind":"posix_word_start"}` and `{"type":"anchor","kind":"posix_word_end"}`.
- **Anchor family closed.** All 11 anchor variants — 9 from `anchor` (slice 7) + 2 from `posix_word_boundary_alias` (this slice) — now emit the same typed `{type:"anchor", kind:<name>}` shape:
  - `^` → `start_of_line`, `$` → `end_of_line`, `\A` → `start_of_input`, `\Z` → `end_of_input_or_before_last_newline`, `\z` → `end_of_input`, `\b` → `word_boundary`, `\B` → `non_word_boundary`, `\G` → `match_start`, `\K` → `keep_out`, `[[:<:]]` → `posix_word_start`, `[[:>:]]` → `posix_word_end`.
- **Recommended RGX integration steps:**
  1. Update PGEN dependency to the post-`1.1.38` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser` or `make regex_parser_fresh`.
  3. Update any code that pattern-matched on the raw `"[[:<:]]"` / `"[[:>:]]"` 7-char terminal strings to use the typed kind dispatch (`obj.get("kind").as_str() == "posix_word_start"` etc.). Drop any string-match fallback.
- Public API surface unchanged: `RegexParser::new`, `parser.parse_full_regex()`, `parser.parse_regex()`, `parse_regex_typed()`, `parse_regex_default_ast_dump_named()` keep the same signatures. `ParseNode` and `ParseContent` enum unchanged.
- Regex AST schema version stays `1`.
- Atom subtree campaign progress: 3 of 25 alternatives annotated (anchor, posix_class, posix_word_boundary_alias). Anchor family is now closed; remaining work covers `literal`, `whitespace_literal`, `dot`, `backreference`, `quoted_literal`, `escape`, `char_class` (outer rule), and the group/modifier/conditional/lookaround families.

## Release 1.1.37 / Contract 1.1.39 Highlights — PGEN-RGX-0076 typed-shape fix for `posix_class`

- **Driven by RGX bug report PGEN-RGX-0076** (`/Users/richarddje/Documents/github/rgx/pgen-issues/PGEN-RGX-0076.yaml`).
- **What was wrong:** the `posix_class` rule used a placeholder annotation `-> $1` which extracted only the first element of the rule body (the literal `"[:"` opener), silently discarding the matched POSIX class name and the optional `posix_negation`. Every POSIX class inside `[...]` collapsed to the same string `"[:"` in the typed AST. RGX could not distinguish `[:alpha:]` from `[:digit:]`; multi-class bodies like `[[:alpha:][:digit:]]` produced two identical-looking truncated entries.
- **Root cause and scope:** mostly a grammar-side fix (the annotation was a known placeholder per the regex-parser-book inline acknowledgment). Surfaced two latent codegen bugs in `rust/src/ast_pipeline/ast_return_transform.rs`:
  - `BooleanLiteral` rule-level scalar path emitted `ParseContent::Terminal(<bool_str>)` (a string Terminal `"true"`) instead of `ParseContent::Json(serde_json::Value::Bool(...))`. Detected because `posix_negation -> true` produced the string `"true"` initially.
  - `NumberLiteral` rule-level scalar path had the analogous bug (preventative fix; no current grammar exercises it).
- **Fix:** grammar annotation upgraded from placeholder to typed object construction, and codegen now emits typed `Json(Bool)` / `Json(Number)` for rule-level scalar literals.
  ```ebnf
  posix_class = "[:" posix_negation? posix_name ":]"
  -> {type: "posix_class", name: $3, negated: $2}
  posix_negation = "^" -> true
  ```
- **AST shape change (consumer-visible):** every `posix_class` element inside a character class body now emits a typed `{type, name, negated}` object.
  - Before: `[[:alpha:]]` → `class_body[0] = "[:"`.
  - After: `[[:alpha:]]` → `class_body[0] = {"type":"posix_class","name":"alpha","negated":[]}`.
  - Negated case: `[[:^alpha:]]` → `class_body[0] = {"type":"posix_class","name":"alpha","negated":true}`.
  - Multi-class: `[[:alpha:][:digit:]]` → 2-element class_body, both POSIX classes typed and disambiguated.
- **`negated` convention:** typed boolean `true` when `^` matched, empty array `[]` when un-matched (the `posix_negation?` slot's runtime shape). Consumers map `[]` → `false`. Same convention as `quantifier.greediness`. A future coalesce-operator slice will let the rule emit a bare `false` directly.
- **Recommended RGX integration steps:**
  1. Update PGEN dependency to the post-`1.1.37` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser` or `make regex_parser_fresh`.
  3. Update RGX's adapter to read `class_item.get("type") == "posix_class"`, then `class_item.get("name").as_str()` for the POSIX name and `class_item.get("negated").as_bool().unwrap_or(false)` for the negation flag. Drop any source-span fallback used to recover the POSIX name.
  4. RGX's regression-pin tests `tests::ucp_pragma_unicodefies_posix_classes` and `tests::ucp_graph_includes_format_and_private_use` should pass after the bump.
- Public API surface unchanged: `RegexParser::new`, `parser.parse_full_regex()`, `parser.parse_regex()`, `parse_regex_typed()`, `parse_regex_default_ast_dump_named()` keep the same signatures. `ParseNode` and `ParseContent` enum unchanged.
- Regex AST schema version stays `1`.

## Release 1.1.36 / Contract 1.1.38 Highlights — atom subtree slice 7: typed `anchor` shape

- **Internal-driven shape work** (no downstream report). First slice of the atom-subtree typed-shape campaign.
- **Rule changed:** `anchor` in `grammars/regex.ebnf`. The 9 branches each got a per-branch `-> {type: "anchor", kind: "<name>"}` annotation. Previously the rule emitted a `Terminal` of the matched escape text; now it emits a typed object with the semantic anchor kind directly.
- **AST shape change (consumer-visible):** every piece atom for an anchor (`^`, `$`, `\A`, `\Z`, `\z`, `\b`, `\B`, `\G`, `\K`) is now a typed `{type:"anchor", kind:"<name>"}` object instead of a bare escape string.
  - Before: `^foo$` → `[anchor "^", literal "f", literal "o", literal "o", anchor "$"]` with anchors as `"^"` / `"$"` strings.
  - After: `^foo$` → same 5 pieces but anchors are `{"type":"anchor","kind":"start_of_line"}` and `{"type":"anchor","kind":"end_of_line"}`.
- **Anchor kind names** are stable identifiers, not the raw escape text:
  - `^` → `start_of_line`
  - `$` → `end_of_line`
  - `\A` → `start_of_input`
  - `\Z` → `end_of_input_or_before_last_newline`
  - `\z` → `end_of_input`
  - `\b` → `word_boundary`
  - `\B` → `non_word_boundary`
  - `\G` → `match_start`
  - `\K` → `keep_out`
- **`posix_word_boundary_alias` NOT YET typed.** The POSIX aliases `[[:<:]]` and `[[:>:]]` (handled by a separate rule) still emit raw 7-char terminals. They will join the typed `anchor` family in a follow-up slice. For now consumers walking those need a fallback string-match.
- **Recommended RGX integration steps:**
  1. Update PGEN dependency to the post-`1.1.36` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser` or `make regex_parser_fresh`.
  3. Update any code that pattern-matched on the raw anchor strings (`atom.as_str() == "\\b"` etc.) to use the typed kind dispatch (`obj.get("kind").as_str() == "word_boundary"`).
  4. Keep the `[[:<:]]` / `[[:>:]]` string-match path for now — it'll converge with the typed family in a later slice.
- Public API surface unchanged: `RegexParser::new`, `parser.parse_full_regex()`, `parser.parse_regex()`, `parse_regex_typed()`, `parse_regex_default_ast_dump_named()` keep the same signatures. `ParseNode` and `ParseContent` enum unchanged.
- Regex AST schema version stays `1`.
- This is slice **7 of N** in the broader regex.ebnf annotation campaign (task #40). The quantifier subtree closed in slice 6; the atom subtree starts here.

## Release 1.1.35 / Contract 1.1.37 Highlights — quantifier-subtree typed-shape closure (slice 6/N)

- **Internal-driven shape work** (no downstream report). Final slice of the quantifier-subtree typed-shape campaign. Consolidates and closes the subtree.
- **Rules changed:**
  - `quant_base` in `grammars/regex.ebnf` — per-branch annotations replaced positional-passthrough with typed `{min, max}` for every alternative. Shorthand quantifiers expand to PCRE2-equivalent bounds (`*` → `{0,null}`, `+` → `{1,null}`, `?` → `{0,1}`); the counted-quantifier branch passes through via `$1`.
  - `quantifier` in `grammars/regex.ebnf` — new annotation `-> {type: "quantifier", min: $1.min, max: $1.max, greediness: $2}` produces a typed shape directly.
- **AST shape change (consumer-visible):** the piece's `quantifier` field is now a fully typed object instead of a `[<base>, <suffix>]` 2-tuple.
  - Before: `a*` → `quantifier: ["*", []]`; `a{2,5}` → `quantifier: [{"min":2,"max":5}, []]`; `a+?` → `quantifier: ["+", "lazy"]`.
  - After: `a*` → `quantifier: {"type":"quantifier","min":0,"max":null,"greediness":[]}`; `a{2,5}` → `quantifier: {"type":"quantifier","min":2,"max":5,"greediness":[]}`; `a+?` → `quantifier: {"type":"quantifier","min":1,"max":null,"greediness":"lazy"}`.
  - Pieces with no quantifier still have `quantifier: []` (empty `quantifier?` slot — unchanged).
- **Greediness convention:** `greediness` carries `"lazy"` (when source has `?` suffix) or `"possessive"` (when `+` suffix); the un-matched `quant_suffix?` slot surfaces as `[]` (empty array). Consumers MUST map `[]` → `"greedy"` (the PCRE2 default). A future slice will introduce a coalesce operator in the annotation language so `greediness: $2 ?? "greedy"` becomes a literal `"greedy"` string directly. Until then, this is a one-line consumer-side mapping.
- **Quantifier-subtree campaign closed.** All six rules (`digits`, `quant_suffix`, `counted_quantifier_body`, `counted_quantifier`, `quant_base`, `quantifier`) are now annotated. Consumer-side `extract_quantifier` walker collapses to a six-line typed-field read — see the [Quantifier Subtree](../regex_parser_book/src/rules-quantifier.md#putting-it-together) chapter in the regex parser mdBook for the canonical recipe.
- **Recommended RGX integration steps:**
  1. Update PGEN dependency to the post-`1.1.35` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser` (default emit) or `make regex_parser_fresh` for a clean rebuild.
  3. Update any code that pattern-matched on the `[<base>, <suffix>]` 2-tuple at the `quantifier` position. Replace string-vs-object dispatch with a single typed-object read on `quantifier`. Map `greediness: []` → `"greedy"`.
- Public API surface unchanged: `RegexParser::new`, `parser.parse_full_regex()`, `parser.parse_regex()`, `parse_regex_typed()`, `parse_regex_default_ast_dump_named()` keep the same signatures. `ParseNode` and `ParseContent` enum unchanged.
- Regex AST schema version stays `1`.

## Release 1.1.34 / Contract 1.1.36 Highlights — PGEN-RGX-0075 typed-shape correctness for multi-piece concatenation

- **Driven by RGX bug report PGEN-RGX-0075** (`/Users/richarddje/Documents/github/rgx/pgen-issues/PGEN-RGX-0075.yaml`).
- **What was wrong:** for inputs like `"abc"`, the typed `regex.pattern` field surfaced only the first piece — `"b"` and `"c"` were silently dropped. Span correctly covered the full input (so the parser DID match all three pieces), but the typed-shape rendering of `concatenation = piece+ -> [$1**]` collapsed to a 1-element array instead of the documented 3-element flat array.
- **Root cause:** the `$N` codegen in `rust/src/ast_pipeline/ast_return_transform.rs` peeled `elements[0].content.clone()` from a `Quantified` base when `captured_vars.len() == 1`, treating the Quantified like a single-element Sequence wrapper. This violated the doctrine in `docs/book/src/annotation-system.md` which says `$1` on a Quantified body is "the whole capture group". The fix removes the `Quantified` peel-arm in three codegen sites (`generate_positional_ref`, `generate_value_extraction`, `generate_quantified_extraction`); Quantified bases now fall through to `other.clone()`, passing the whole Quantified content to the caller (e.g. flatten-spread `[$1**]` then iterates correctly).
- **Grammar adjustment (compensating change):** the regex entry rule `regex = pattern? -> {type: "regex", pattern: $1}` previously relied on the buggy auto-peel to unwrap the `Quantified-?`. With the codegen fix, `$1` correctly returned the wrapper `[pattern_value]` instead of the bare pattern. Rule changed to `regex = pattern -> ...` (the inner `alternative = concatenation?` already handles emptiness, so `pattern` is total). Empty input still parses successfully with span `0..0`.
- **AST shape (consumer-visible):**
  - Before fix: input `"abc"` → `pattern: [[[ {atom:"a",...} ]], []]` (single-piece array — buggy).
  - After fix: input `"abc"` → `pattern: [[[ {atom:"a",...}, {atom:"b",...}, {atom:"c",...} ]], []]` (all three pieces — correct).
  - Top-level pattern shape `[<head_alt>, <tail>]` is **unchanged** thanks to the compensating grammar change. The fix purely surfaces the missing pieces.
- **No public API surface change.** `RegexParser::new`, `parser.parse_full_regex()`, `parser.parse_regex()`, `parse_regex_typed()`, `parse_regex_default_ast_dump_named()` keep the same signatures. `ParseNode` and `ParseContent` enum unchanged.
- **Regression-lock test:** `regex_parser_pgen_rgx_0075_multi_piece_concatenation_surfaces_all_pieces` in `rust/src/embedding_api.rs` pins the empirical shape for `"a"`, `"ab"`, `"abc"`, `"hello"`. The bug cannot return without the test failing.
- **RGX integration impact:** consumers walking `regex.pattern[0][0]` get the documented flat array of all pieces. The earlier observation "RGX lib tests dropped to ~73% pass rate purely from this single PGEN issue" should be addressed when RGX bumps PGEN to a release containing this fix and re-runs the test suite.
- Regex AST schema version stays `1` — the byte-shape change is a buggy-to-correct fix within the schema, not a structural redesign.

## Release 1.1.33 / Contract 1.1.35 Highlights — quantifier-subtree typed-shape rollout (slice 2/N: `quant_suffix`)

- Internal-driven shape work (no downstream report). Part of an ongoing campaign to make the regex AST fully typed — every field directly usable, no consumer-side parsing/extraction needed (per project doctrine).
- **Rule changed: `quant_suffix`** in `grammars/regex.ebnf`. Per-branch annotations replaced raw token output with semantic strings:
  - `quant_suffix = "?" -> "lazy" | "+" -> "possessive"`.
- **AST shape change (consumer-visible)**: the `quant_suffix?` slot inside `quantifier` now carries the typed string `"lazy"` / `"possessive"` directly. Empirical:
  - Before: input `a*?` → `quantifier: ["*", "?"]` (raw `Terminal("?")` in the Quantified-? slot).
  - After:  input `a*?` → `quantifier: ["*", "lazy"]` (typed string).
  - Same for `a*+` → `["*", "possessive"]`. Inputs without a suffix keep the existing `[]` shape (empty `Quantified-?`).
- Public API surface unchanged: `RegexParser::new`, `parser.parse_regex()`, `parser.parse_full_regex()`, `parse_regex_typed()` keep the same signatures. `ParseNode` and `ParseContent` enum unchanged.
- This is a **partial step** in the quantifier-subtree work. The final published `quantifier` shape (target: `{type:"quantifier", min, max, greediness}`) is still pending the slices that close `counted_quantifier_body`, `counted_quantifier`, `quant_base`, and `quantifier`. Until then, RGX integrating against this version sees:
  - Typed `min`/`max` integer scalars at the digits positions inside `counted_quantifier`.
  - Typed `"lazy"` / `"possessive"` strings at the `quant_suffix` position in `quantifier`.
  - Raw shape for the `quant_base` and outer `quantifier` slots (still `Sequence`/`Quantified` carriers).
- Recommended RGX integration steps:
  1. Update PGEN dependency to the post-`1.1.33` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser` (default emit).
  3. Update any code that pattern-matched on `Terminal("?")` / `Terminal("+")` at the `quant_suffix` position to match the typed strings instead.
- Regex AST schema version stays `1`.

## Release 1.1.32 / Contract 1.1.34 Highlights — quantifier-subtree typed-shape rollout (slice 1/N: `digits`)

- Internal-driven shape work (no downstream report). First slice of the quantifier-subtree typed-shape campaign.
- **Rule changed: `digits`** in `grammars/regex.ebnf`. Rewrote `digits = digit+` to `digits = /([0-9]+)/` paired with `@transform: str::parse::<usize>().unwrap_or(0)`. Output is now a typed integer at the rule directly.
- **AST shape change (consumer-visible)**: every position in the AST that contained a `digits` sub-tree now contains a typed integer instead of a raw `Quantified(Terminal-per-char)` carrier. Affected positions:
  - `counted_quantifier_body`'s digit slots (the `min` and `max` of `{n}`, `{n,}`, `{n,m}`, `{,m}`).
  - `version_number`'s digit slots inside conditional version checks `(?(VERSION>=1.55)...)`.
  - `recursion_condition`'s optional `digits?` slot inside `(?(R)...)` style conditions.
  - `callout_arg`'s numeric form `(?C12)`.
  - `backreference_digits = nonzero_digit digit*` is **NOT** affected — it uses the per-char `digit` rule.
- Empirical: input `\Qab*\E{2,}` → `quantifier`'s digit position is `2` (integer) instead of `[["2"]]` (raw nested array).
- Other digits-collection rules (`hex_digits`, `octal_digits`) are NOT included in this slice — they keep their existing per-char emit, queued as future slices in the campaign.
- Public API surface unchanged. Regex AST schema version stays `1`.
- Recommended RGX integration steps:
  1. Update PGEN dependency to the post-`1.1.32` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser`.
  3. Update any code that walked digits positions expecting a `Quantified`/`Terminal-per-char` shape — these positions now carry typed integers directly.

## Release 1.1.31 / Contract 1.1.33 Highlights — PGEN-RGX-0074 `\Q...\E` quantifier-attachment correctness

- `1.1.31` closes RGX correctness report **PGEN-RGX-0074**.
- Per `pcre2pattern(3)` §"Backslash", a quantifier following `\Q...\E` applies only to the **last character** of the literal sequence; PGEN previously bound the quantifier to the entire quoted block.
- AST shape change for `\Q...\E quantifier?` patterns (consumer-visible):
  - **Before:** one `piece` with `atom = quoted_literal(\Q...\E)` and the trailing quantifier attached to the whole block.
  - **After:** N pieces under the parent `concatenation` — one independent `{type:"piece", atom, quantifier:[]}` per prefix char and one final `{type:"piece", atom:<last>, quantifier:<the trailing quantifier>}` for the last char.
  - Single-char `\Qx\E quantifier?` and empty `\Q\E quantifier?` remain handled by the original `atom quantifier?` branch (no behavior change for those degenerate cases).
- Family-table proof, all matching PCRE2 semantics: `\Qab*\E{2,}` -> 3 pieces (a, b, *{2,}); `\Qabc\E{2}` -> 3 pieces (a, b, c{2}); `\Qab\E{3}` -> 2 pieces (a, b{3}); `\Qa\E{3}` -> 1 piece; `\Q\E{2}` -> 1 piece (atom-fallback).
- Parser-agnostic implementation:
  - New `**` (flatten-spread) primitive added to the return-annotation language (`grammars/return_annotation.ebnf`). Like single-`*` spread, but for each pushed child whose `content` is `Sequence`/`Quantified`, unwraps one level so a child rule may produce either a single value OR an array of values that appear flat in the parent's accumulator.
  - New `piece` rule alternative `piece_quoted_run_quantified = "\\Q" quoted_run_inner_piece* quoted_literal_char "\\E" quantifier -> [$2**, {type:"piece", atom:$3, quantifier:$5}]`. The trailing `!"\\E"` negative lookahead in `quoted_run_inner_piece` keeps the greedy `*` from over-consuming the last char.
  - `concatenation = piece+ -> [$1**]` flattens piece arrays into a flat piece accumulator.
- Public API surface unchanged: `RegexParser::new`, `parser.parse_regex()`, `parser.parse_full_regex()`, `parse_regex_typed()` keep the same signatures. `ParseNode` and `ParseContent` enum unchanged. `ParseContent::to_json_value() -> serde_json::Value` produces the corrected attachment shape across the family.
- **Quantifier-shape typing remains a separate slice** (tracked under task #40 — "Annotate regex.ebnf for full AST usability"). This release fixes attachment correctness; the quantifier subtree (`quantifier`, `quant_base`, `counted_quantifier`, `counted_quantifier_body`, `quant_suffix`, `digits`) still leaks raw parse-tree shape pending the dedicated typing slice.
- Recommended RGX integration steps:
  1. Update PGEN dependency to the post-`1.1.31` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser` (default emit).
  3. Audit any code that walks `pattern[*]` expecting a single piece for `\Q...\E quantifier?` inputs — the AST now exposes N pieces with attachment on the last only.
  4. Run existing tests; the new pieces shape matches PCRE2 semantics so behavioral tests should align.
- Regex AST schema version stays `1`.

## Release 1.1.30 / Contract 1.1.32 Highlights — PGEN-RGX-0073 perf closure
- `1.1.30` is the PGEN-RGX-0073 perf-closure release over parser release `1.1.29`; regex AST dump schema version stays `1` and JSON output via `ParseContent::to_json_value()` is byte-equivalent to `1.1.29`.
- This specifically covers RGX perf report `PGEN-RGX-0073` (regex parse times in the ms range vs the PRIMARY <50µs target).
- **Closure result on the 8-pattern bug corpus** (Apple M-series, release, mimalloc allocator, 5000 samples / 200 warmup, p50): `literal_simple` 13µs, `digit_sequence` 28µs, `character_class` 35µs, `alternation` 26µs, `capture_groups` 51µs, `url_simple` 23µs, `email_basic` 36µs, `anchor_complex` 76µs. **7/8 patterns under PRIMARY 50µs on the legacy `parser.parse_full_regex()` path.** `capture_groups` is at the line (50.9µs, 0.9µs over — sample noise can flip it under or over). `anchor_complex` retains a 26µs structural gap from the `atom` rule's 25-way Or chain over different rule shapes (cannot be collapsed to a single regex; closure would require grammar restructuring beyond the current contract).
- **Cumulative speedup vs the original PGEN-RGX-0073 bug-bundle baseline**: literal_simple 22×, digit_sequence 20×, **character_class 53×**, alternation 29×, capture_groups 22×, url_simple 28×, email_basic 23×, **anchor_complex 27×**. Geomean ~25× faster across all 8 patterns. The biggest single-pattern win is `character_class` (originally 1.87ms, now 35µs).
- **Public API surface unchanged**: `RegexParser::new`, `parser.parse_regex()`, `parser.parse_full_regex()` keep the same signatures. `ParseNode { content: ParseContent, rule_name, span }` and the `ParseContent` enum (`Terminal`, `TransformedTerminal`, `Json`, `Sequence`, `Alternative`, `Quantified`) are unchanged. `ParseContent::to_json_value() -> serde_json::Value` produces byte-equivalent output across the 8 corpus patterns (machine-verified by the maintained `make regex_typed_differential_gate` target on every regen with `--enable-parser-hooks`).
- **`ParseNode` shape change for 11 leaf rules** (the only consumer-visible change): the rules `letter`, `digit`, `nonzero_digit`, `hex_digit`, `octal_digit`, `whitespace`, `literal_char`, `class_literal`, `class_safe_special`, `any_char`, `special_char` were rewritten in `grammars/regex.ebnf` from `Or`-of-single-character alternatives to `/.../` regex literals. The legacy emit's `ParseNode` for these rules now carries `ParseContent::Terminal(matched_str)` directly instead of `ParseContent::Alternative(child_node)` (where `child_node.content` was the `Terminal`). Consumers that rely on `to_json_value()` (or any code path that consumes JSON transitively) see no change. Consumers that pattern-match on `ParseContent::Alternative` for these specific 11 rules need to update to match `ParseContent::Terminal` instead.
- **New optional typed entry-point** (opt-in): `parser.parse_regex_typed() -> ParseResult<serde_json::Value>` and per-rule `parse_<rule>_typed()` methods bypass `ParseNode` allocation and return `serde_json::Value` directly. Available only when the parser was regenerated with `--enable-parser-hooks` (registers the regex parser hook at `rust/src/parser_hooks/regex.rs`). Default `make regex_parser` does NOT register the hook → the default emit doesn't carry these methods. Output is byte-equivalent to `parse_regex()?.content.to_json_value()` (verified by `make regex_typed_differential_gate` 8/8 across the corpus). Consumers can migrate to this fast path for the JSON-direct case; otherwise no action required.
- **Recommended RGX integration steps**:
  1. Update PGEN dependency to the post-`1.1.30` commit on `main`.
  2. Regenerate the regex parser via `make regex_parser` (default emit, legacy API).
  3. Audit any code that destructures `ParseContent` for the 11 leaf rules listed above; update `Alternative` → `Terminal` matches as needed.
  4. Run existing tests; JSON output via `to_json_value()` is byte-equivalent so JSON-consuming tests should pass unchanged.
  5. Optional: migrate to `parser.parse_regex_typed()` for the JSON-direct fast path (regenerate with `--enable-parser-hooks`).
- **Differential gate verification**: `make regex_typed_differential_gate` ran 8/8 byte-equivalent at every slice of the 16-slice closure campaign. The maintained gate compares `parser.parse_regex()?.content.to_json_value()` (legacy reference) against `parser.parse_regex_typed()` (typed entry, when the hook is registered) byte-for-byte across the 8 PGEN-RGX-0073 corpus patterns. The gate is the regression-lock for any future grammar change touching the 11 rewritten rules.
- This release is a perf-closure release over the already-closed regex family row, not a reopening of the family status. The regex family proof remains green (frontend overall `pass`, dual-run overall `pass`, parser-backed stimuli `5911/5197/714`, closed target debt `804 -> 0`); this release does not alter any conformance test counts.

## Release 1.1.29 / Contract 1.1.31 Highlights
- `1.1.29` is a generated-host compile-contract maintenance release over parser release `1.1.28`; regex AST dump schema version stays `1`.
- This specifically covers RGX PCRE2 conformance report `PGEN-RGX-0072`.
- Bare octal class-range endpoints now participate in the same decoded-codepoint ordering contract as braced hex, single-byte hex, braced octal, control escapes, simple escaped literals, and plain literal codepoints.
- `\NNN` escapes are now consumed as one character-class atom with one to three octal digits before range validation. This keeps trailing octal digits from being re-read as separate class literals.
- Ascending ranges such as `[\000-\037]`, `[\010-\037]`, `[a-\377]`, `[\001-\x1f]`, and `[\001-\x{1f}]` are accepted by comparing decoded endpoint values.
- Descending decoded endpoint pairs such as `[\x1f-\0]`, `[\037-\000]`, and `[\377-a]` are rejected by the generated-host compile contract.
- The regex integration contract now has `93` success samples and `25` failure samples, including `bare_octal_class_range_endpoint`, `literal_to_bare_octal_class_range_endpoint`, and `descending_decoded_class_range_endpoint`.
- This release is compatibility maintenance over the already-closed regex family row, not a reopening of the family status.

## Release 1.1.28 / Contract 1.1.30 Highlights
- `1.1.28` is a generated-host compile-contract maintenance release over parser release `1.1.27`; regex AST dump schema version stays `1`.
- This specifically covers RGX PCRE2 conformance report `PGEN-RGX-0071`.
- Braced hex class-range endpoints are now ordered by decoded codepoint value, not by the escaped payload's leading byte. `[z-\x{100}]` is accepted because `U+007A < U+0100`, while `[\x{100}-z]` remains rejected as a descending range.
- The same endpoint decoder now handles single-byte hex, braced octal, control escapes, and simple escaped literals consistently for class-range ordering.
- Malformed braced class escapes still preserve the existing PCRE2 `bad_escape_is_literal` oracle behavior; they do not become invented validator failures when they are not valid numeric endpoint payloads.
- The regex integration contract now has `91` success samples and `24` failure samples, including `wide_braced_hex_class_range_endpoint` and `descending_wide_braced_hex_class_range`.
- The maintained `regex_pcre2_compile_oracle_gate` baseline remains green at the measured `pcre2-10.47` slice: `2195` cases executed, `1613` compile-ok cases, `582` compile-fail cases, `1843` expectation matches, `352` mismatches, `307` false accepts, and `45` false rejects.
- The refreshed regex family proof still computes `Done`: frontend overall `pass`, dual-run overall `pass`, `perl_rule_count=104`, `rust_rule_count=194`, parser-backed stimuli `5911/5197/714`, diagnostic target-drive parser rejections `714`, and closed target debt `804 -> 0` after `6526` target-drive attempts. This release is compatibility maintenance over the already-closed regex family row, not a reopening of the family status.

## Release 1.1.27 / Contract 1.1.29 Highlights
- `1.1.27` is a PCRE2 source-derived grammar and generated-host compile-contract maintenance release over parser release `1.1.26`; regex AST dump schema version stays `1`.
- This specifically covers RGX PCRE2 conformance reports `PGEN-RGX-0067`, `PGEN-RGX-0068`, `PGEN-RGX-0069`, and `PGEN-RGX-0070`.
- Plain `\N` is now rejected inside character classes by the generated-host compile contract, matching PCRE2's class scanner where `\N` is not a class escape unless it is a braced named-character form.
- Single-character `\Q...\E` regions inside character classes can now serve as range endpoints. `^[\Qa\E-\Qz\E]+` transports the range as `class_range` with two `quoted_class_range_atom` endpoints rather than as two independent `quoted_class_literal` items around a literal dash.
- Shorthand and property escapes are rejected as character range endpoints. The contract pins both `[\\d-x]` and `[\\pL-x]` as failures so downstream consumers can rely on the general nonliteral-endpoint rule rather than a one-off repro spelling.
- Backslashes inside a `\Q...\E` quoted literal body are preserved as literal quoted content until the terminating `\E`. The sample `\Qabc\$xyz\E` transports as one `quoted_literal` and includes `quoted_literal_escaped_char = "\\$"` instead of degrading to `simple_escape`.
- The regex integration contract now has `90` success samples and `23` failure samples, including `quoted_class_literal_single_char_range_endpoints`, `quoted_literal_body_keeps_literal_backslash`, `not_newline_escape_forbidden_in_class`, `shorthand_escape_forbidden_as_class_range_endpoint`, and `property_escape_forbidden_as_class_range_endpoint`.
- The maintained `regex_pcre2_compile_oracle_gate` baseline is ratcheted to the measured `pcre2-10.47` slice: `2195` cases executed, `1613` compile-ok cases, `582` compile-fail cases, `1843` expectation matches, `352` mismatches, `307` false accepts, and `45` false rejects.
- The refreshed regex family proof still computes `Done`: frontend overall `pass`, dual-run overall `pass`, `perl_rule_count=104`, `rust_rule_count=194`, parser-backed stimuli `5911/5197/714`, diagnostic target-drive parser rejections `714`, and closed target debt `804 -> 0` after `6526` target-drive attempts. This release is compatibility maintenance over the already-closed regex family row, not a reopening of the family status.

## Release 1.1.26 / Contract 1.1.28 Highlights
- `1.1.26` is a PCRE2 source-derived generated-host compile-contract maintenance release over parser release `1.1.25`; regex AST dump schema version stays `1`.
- This specifically covers RGX PCRE2 conformance reports `PGEN-RGX-0065` and `PGEN-RGX-0066`.
- PCRE2 UTF width start-option aliases are now accepted by the generated-host compile contract. The published `regex_default` profile accepts `(*UTF8)` alongside `(*UTF)`, and also admits the documented width-family aliases `(*UTF16)` and `(*UTF32)` as start options so downstream consumers do not have to special-case those spellings before PGEN parsing.
- Scan-substring capture-list validation now resolves against the full pattern capture inventory for absolute and named references, matching PCRE2's ability to accept forward references such as `(*scs:(1)a)(a)|x` and `(*scs:(<GOOD_NAME>)a)(?<GOOD_NAME>a)`.
- Relative scan-substring references retain their directionality: `+n` is resolved against later captures visible in the full inventory, while `-n` still requires enough captures before the scan-substring group.
- The regex integration contract now has `88` success samples and `20` failure samples, including `pcre2_utf8_start_option_alias`, `scan_substring_forward_numeric_capture_ref`, and `scan_substring_forward_named_capture_ref`.
- The maintained `regex_pcre2_compile_oracle_gate` baseline is ratcheted to the measured `pcre2-10.47` slice: `2195` cases executed, `1613` compile-ok cases, `582` compile-fail cases, `1840` expectation matches, `355` mismatches, `309` false accepts, and `46` false rejects.
- The focused generated-host regression coverage also exercises optional/lazy scan-substring forms and the PCRE2 `(+1,+2)` forward-relative grouplist shape from RGX's `testinput2` cluster.
- The refreshed regex family proof still computes `Done`; this release is compatibility maintenance over the already-closed regex family row, not a reopening of the family status.

## Release 1.1.25 / Contract 1.1.27 Highlights
- `1.1.25` is a PCRE2 source-derived grammar and compile-contract maintenance release over parser release `1.1.24`; regex AST dump schema version stays `1`.
- This specifically covers RGX PCRE2 conformance reports `PGEN-RGX-0063` and `PGEN-RGX-0064`.
- PCRE2 POSIX word-boundary aliases are now accepted only in their exact standalone forms `[[:<:]]` and `[[:>:]]`, modeled as `posix_word_boundary_alias` atoms. Mixed character classes such as `[a[:<:]]` remain rejected, matching `pcre2pattern(3)` and the dedicated `pcre2_compile.c` branch for these BSD/POSIX compatibility aliases.
- The generated-host compile contract now treats `(?(DEFINE)...)` conditionals as declarative zero-width groups while scanning lookbehind bodies for unbounded quantifiers. This keeps `(?<=X(?(DEFINE)(.*))Y).` accepted because the runtime lookbehind body is fixed-width `XY`, while ordinary unbounded lookbehind forms remain rejected.
- The regex integration contract now has `85` success samples and `20` failure samples, including `pcre2_posix_word_boundary_aliases`, `define_conditional_is_zero_width_for_lookbehind_length`, and `mixed_posix_word_boundary_alias_is_not_pcre2`.
- The maintained `regex_pcre2_compile_oracle_gate` baseline is ratcheted to the measured `pcre2-10.47` slice: `2195` cases executed, `1613` compile-ok cases, `582` compile-fail cases, `1834` expectation matches, `361` mismatches, `309` false accepts, and `52` false rejects.
- The refreshed regex family proof still computes `Done` with frontend overall `pass`, dual-run overall `pass`, `perl_rule_count=100`, `rust_rule_count=189`, parser-backed stimuli `5292/4677/615`, diagnostic target-drive parser rejections `615`, and closed target debt `758 -> 0` after `5825` target-drive attempts.

## Release 1.1.24 / Contract 1.1.26 Highlights
- `1.1.24` is a PCRE2 source-derived grammar and AST-contract maintenance release over parser release `1.1.23`; regex AST dump schema version stays `1`.
- This specifically covers RGX PCRE2 conformance reports `PGEN-RGX-0061` and `PGEN-RGX-0062`.
- PCRE2 `\C` now transports through `escape` -> `escape_unit` -> `single_byte_escape`, not through generic `simple_escape("C")`. This preserves the downstream distinction between PCRE2 single-code-unit matching and ordinary escaped literal fallback.
- Conditional assertion tests may now be preceded by an explicit callout, matching PCRE2's documented and source-implemented form. Representative accepted forms are `^(?(?C25)(?=abc)abcd|xyz)` and `^(?(?C$abc$)(?=abc)abcd|xyz)`.
- The conditional-callout assertion contract preserves both pieces: `condition_callout` carries the numeric or string callout payload via the existing `callout_arg` shape, and `condition_assertion` carries the following assertion body.
- The regex integration contract now has `83` success samples and `19` failure samples, including `single_byte_escape_code_unit`, `conditional_numeric_callout_assertion`, and `conditional_string_callout_assertion`.
- The maintained `regex_pcre2_compile_oracle_gate` baseline is ratcheted to the measured `pcre2-10.47` slice: `2195` cases executed, `1613` compile-ok cases, `582` compile-fail cases, `1832` expectation matches, `363` mismatches, `309` false accepts, and `54` false rejects.
- The refreshed regex family proof still computes `Done` with frontend overall `pass`, dual-run overall `pass`, `perl_rule_count=100`, `rust_rule_count=188`, parser-backed stimuli `5266/4615/651`, diagnostic target-drive parser rejections `651`, and closed target debt `750 -> 0` after `5812` target-drive attempts.

## Release 1.1.23 / Contract 1.1.25 Highlights
- `1.1.23` is a PCRE2 source-derived grammar and compile-contract maintenance release over parser release `1.1.22`; regex AST dump schema version stays `1`.
- This specifically covers RGX PCRE2 conformance reports `PGEN-RGX-0058`, `PGEN-RGX-0059`, and `PGEN-RGX-0060`.
- Bounded variable-length lookbehind is now accepted through the generated-host compile contract. Representative accepted forms include `(?<=a{1,3})b` and control-verb-bearing lookbehind such as `(?<=a(*ACCEPT)b)c`.
- Unbounded variable-length lookbehind remains rejected. Forms such as `(?<=a+)b`, `(?<=a*)b`, and `(?<=a{2,})b` still fail the generated-host compile contract.
- PCRE2 directive/control-verb groups such as `(*ACCEPT)`, `(*COMMIT)`, `(*FAIL)`, `(*PRUNE)`, `(*SKIP)`, `(*THEN)`, and `(*:MARK)` are skipped as directive groups while scanning lookbehind bodies for unbounded quantifiers. Their leading `*` is not treated as a regex repetition operator.
- Capture names and named-reference payloads now follow the UTF-shaped PCRE2 name contract: names are non-empty, must not start with a digit, may contain `_`, alphabetic characters, and numeric characters, and are bounded by PCRE2's `MAX_NAME_SIZE=128` byte limit. Representative accepted form: `(?'ABáC'...)\g{ABáC}`.
- Malformed named-reference spellings such as bare `\k`, empty `\k{}`, and overlong capture names are rejected by the generated-host compile contract instead of falling through as false accepts.
- Inside a character class, orphan `\E` is modeled as a zero-width scanner marker, matching the `pcre2_compile.c` `ESC_E` class branch. It may appear inside a non-empty class and around range dashes, so `^[\Eabc]` and `^[a-\Ec]` are accepted, but `[\E]` is still rejected because it has no substantive class atom.
- The regex integration contract now has `80` success samples and `19` failure samples, including bounded lookbehind, lookbehind control verbs, Unicode capture names, orphan class `\E`, unbounded-lookbehind failures, malformed named-reference failures, and overlong-name failures.
- The maintained `regex_pcre2_compile_oracle_gate` baseline is ratcheted to the measured `pcre2-10.47` slice: `2195` cases executed, `1613` compile-ok cases, `582` compile-fail cases, `1828` expectation matches, `367` mismatches, `309` false accepts, and `58` false rejects.
- The regex family contract gate now exposes a bounded `stimuli_target_max_attempts=10000` budget so the enlarged grammar target surface can still close to `final_targets=0` without relaxing the `Done` status rule.

## Release 1.1.22 / Contract 1.1.24 Highlights
- `1.1.22` is a PCRE2 source-derived grammar and compile-contract maintenance release over parser release `1.1.21`; regex AST dump schema version stays `1`.
- This specifically covers RGX PCRE2 conformance reports `PGEN-RGX-0056` and `PGEN-RGX-0057`.
- Short Unicode property escapes now transport through `property_escape` instead of falling back to `simple_escape` plus a following literal. The supported unbraced one-letter general-category family is `C`, `L`, `M`, `N`, `P`, `S`, and `Z`, in either case, matching PCRE2's `\pX` / `\PX` shorthand for `\p{X}` / `\P{X}`.
- Character classes now accept quoted literal regions through `quoted_class_literal`. For example, `[z\Qa-d]\E]` preserves `\Qa-d]\E` as quoted class literal text, so the `]` inside the quote belongs to the class rather than closing it.
- The generated-host compile contract rejects malformed short properties such as `\pA`, `\P_`, and bare `\p`.
- Empty `\Q\E` inside a character class is treated as zero-width: it is allowed when another class atom already exists, but it is rejected when it would make an otherwise empty class valid or act as a range endpoint. This keeps PCRE2's scanner nuance without pretending the empty quote is a substantive class item.
- At `1.1.22`, orphan `\E` inside a character class remained outside the PGEN contract and was rejected by the generated-host validator. Release `1.1.23` supersedes that limitation by modeling orphan class `\E` as a zero-width scanner marker.
- The regex integration contract now has `75` success samples and `16` failure samples, including short property escapes, quoted class literals, invalid short properties, and empty-quote/range edge cases.
- The maintained `regex_pcre2_compile_oracle_gate` baseline is ratcheted to the measured `pcre2-10.47` slice: `2195` cases executed, `1613` compile-ok cases, `582` compile-fail cases, `1814` expectation matches, `381` mismatches, `314` false accepts, and `67` false rejects.

## Release 1.1.21 / Contract 1.1.23 Highlights
- `1.1.21` is a PCRE2 source-derived grammar and compile-contract audit release over parser release `1.1.20`; regex AST dump schema version stays `1`.
- This release follows the source-of-truth workflow in `docs/reference/REGEX_BOOTSTRAP_ARCHITECTURE.md`: use `pcre2syntax(3)` / `pcre2pattern(3)` for prose intent, `src/pcre2_compile.c` for edge-case authority, and PCRE2 `testdata/testinput*` through `regex_pcre2_compile_oracle_gate` as executable regression evidence.
- Grammar-level additions and corrections include:
  - `\K` as an anchor-like atom outside forbidden contexts
  - one-digit `\xA` and whitespace-braced `\x{ 41 }` / `\o{ 101 }` escape payloads
  - string callouts such as `(?C"alpha""beta")` and `(?C{left}}right})`, with doubled delimiter escaping
  - `(*atomic:...)`, non-atomic symbolic lookarounds `(?*...)` / `(?<*...)`, and non-atomic alpha lookarounds such as `(*napla:...)`
  - `(*scs:...)` / `(*scan_substring:...)` scan-substring groups and `(*sr:...)` / `(*script_run:...)` / `(*asr:...)` / `(*atomic_script_run:...)` script-run groups
  - stricter inline modifier spelling, including ASCII restrictors such as `(?aD)` and extended-mode `(?xx:...)`
  - strict PCRE2 VERSION conditional syntax with no whitespace around the operator, such as `(?(VERSION=10)cat|dog)` and `(?(VERSION>=10.0)cat|dog)`
  - comma-only `{,}` as literal text rather than a counted quantifier, while valid left-open counted quantifiers such as `{,4}` remain counted quantifiers
- Generated-host compile-contract additions include:
  - rejecting numeric callouts above PCRE2's `255` limit
  - validating the PCRE2 start-option and verb-name tables derived from `pcre2_compile.c`
  - rejecting quantified non-ACCEPT verbs
  - rejecting `\K` inside lookaround assertions
  - rejecting forbidden character-class escapes such as `\A`, `\B`, `\C`, `\E`, `\G`, `\K`, `\Q`, `\R`, `\X`, `\Z`, and `\z`
  - validating POSIX class names while still allowing malformed opener text to fall back as literals where PCRE2 does
  - validating scan-substring capture lists against the whole-pattern capture inventory for absolute/named/forward-positive references, while retaining prior-capture requirements for negative relative references
  - rejecting unsupported default-mode escapes such as `\i`, `\F`, `\l`, `\L`, `\u`, and `\U`
  - rejecting suffixed whole-pattern recursion syntax such as `(?R1)` while retaining whole-pattern recursion `(?R)` and proper returned-capture calls such as `(?R(1))`
- The maintained `regex_pcre2_compile_oracle_gate` baseline was ratcheted to the then-measured `pcre2-10.47` slice: `2195` cases executed, `1613` compile-ok cases, `582` compile-fail cases, `1806` expectation matches, `389` mismatches, `318` false accepts, and `71` false rejects. Release `1.1.22` ratchets this further.

## Release 1.1.20 / Contract 1.1.22 Highlights
- `1.1.20` is a generated-regex resource-depth hardening release over parser release `1.1.19`; regex AST dump schema version stays `1`.
- This specifically covers RGX PCRE2 conformance reports `PGEN-RGX-0054` and `PGEN-RGX-0055`.
- `PGEN-RGX-0054` is a legal PCRE2 pattern with `80` nested capturing groups followed by `\80`. The earlier generated-host path aborted on the worker stack or stopped at byte `0` after the runtime recursion guard was exceeded. The published regex host now uses a larger bounded generated-regex worker stack (`64 MiB`) and a widened generated parser recursion guard (`4096`), so the pattern parses successfully instead of aborting.
- `PGEN-RGX-0055` is a legal PCRE2 pattern modeled after a Python variable-interpolation grammar, with mutually recursive named groups and nested `\g<...>` references. The same resource-depth fix keeps that grammar-like regex parseable through the stable `regex_default` profile.
- The code-generation guard remains bounded: this is not an unbounded recursion allowance. It is a deliberately larger generated parser headroom target for real PCRE2 conformance inputs that are legal but syntactically deep.
- Integration contract `1.1.22` adds representative manifest samples for both shapes so downstream consumers can detect a regression through the normal regex integration contract gate.

## Contract 1.1.21 Highlights
- `1.1.21` is a downstream AST-contract clarification over parser release `1.1.19`; it does not change the regex grammar, parser release version, or AST dump schema version.
- This specifically covers RGX PCRE2 conformance report `PGEN-RGX-0053`, `[[:digit:]-   ]`.
- PCRE2 treats `[:digit:]` as a complete POSIX character-class item. A following `-` after a POSIX class is not a range opener; in the reported spelling it transports as a literal `-`, followed by three literal spaces, before the class closes.
- PGEN already emits this shape as `class_item` -> `posix_class` with `posix_name = "digit"`, followed by separate `class_item` -> `class_literal` nodes for `-`, ` `, ` `, and ` `. The contract now pins that exact mixed class shape so downstream adapters can handle it explicitly.

## Release 1.1.19 / Contract 1.1.20 Highlights
- `1.1.19` is a PCRE2-conformance braced `\k{...}` named backreference transport patch over the `1.1.18` parser release.
- This specifically covers RGX PCRE2 conformance report `PGEN-RGX-0051` and models the general PCRE2 brace-delimited name-reference shape rather than only the concrete `\k{ name }` spelling.
- PCRE2's brace-delimited subpattern-name reader permits spaces or tabs after `{` and before `}`. PGEN now models that parser-side shape as `braced_name_ref`, with the named payload preserved under `name`.
- Patterns such as `(?'name'ab)\k{ name }(?P=name)` now transport `\k{ name }` through `backreference` -> `braced_name_ref`, instead of degrading `\k` to `simple_escape` and treating `{ name }` as literals. Regex AST schema version stays `1`.

## Release 1.1.18 / Contract 1.1.19 Highlights
- `1.1.18` is a PCRE2-conformance braced `\g{...}` backreference transport patch over the `1.1.17` parser release.
- This specifically covers RGX PCRE2 conformance report `PGEN-RGX-0050` and models the general PCRE2 braced numeric `\g{...}` shape rather than only the concrete `\g{ -2 }` spelling.
- PCRE2 permits spaces or tabs after `{` and before `}` for braced `\g{...}` numeric references. PGEN now models that parser-side shape as `subroutine_ref` -> `braced_subroutine_ref`, with the signed or unsigned numeric payload preserved under `signed_digits`.
- Patterns such as `(A)(\g{ -2 }B)` now transport `\g{ -2 }` through `backreference` -> `subroutine_ref` -> `braced_subroutine_ref` -> `signed_digits`, with `signed_digits = "-2"`, instead of degrading `\g` to `simple_escape` and treating `{ -2 }` as literals. Regex AST schema version stays `1`.

## Release 1.1.17 / Contract 1.1.18 Highlights
- `1.1.17` is a PCRE2-conformance alpha-lookaround assertion patch over the `1.1.16` parser release.
- This specifically covers RGX PCRE2 conformance report `PGEN-RGX-0034` and models the general atomic alpha-lookaround family rather than only the concrete `(*pla:...)` spelling.
- PCRE2 supports lower-case assertion aliases for the four atomic lookaround forms: `(*pla:...)` / `(*positive_lookahead:...)`, `(*nla:...)` / `(*negative_lookahead:...)`, `(*plb:...)` / `(*positive_lookbehind:...)`, and `(*nlb:...)` / `(*negative_lookbehind:...)`.
- In conditional assertion position, patterns such as `(?(*pla:foo).{6}|a..)` now transport the condition through `conditional` -> `condition_assertion` -> `alpha_condition_assertion` -> `atomic_alpha_lookaround_name`, with the `yes_branch` and `no_branch` preserved under the existing conditional shape.
- Non-atomic lookaround aliases such as `(*napla:...)` / `(*naplb:...)` and script-run alpha assertions remain outside this atomic-lookaround condition contract for now. Regex AST schema version stays `1`.

## Release 1.1.16 / Contract 1.1.17 Highlights
- `1.1.16` is a PCRE2-conformance directive-payload generalization over the `1.1.15` parser release.
- This specifically covers RGX PCRE2 conformance reports `PGEN-RGX-0031` and `PGEN-RGX-0032` and broadens the contract for the backtracking-control verb payload family instead of pinning only the concrete failing payload string.
- PCRE2's default verb-name rule is that `(*VERB:NAME)` payload text is a sequence of characters up to the verb-closing `)`: `MARK` requires a non-empty payload/name, while `PRUNE`, `SKIP`, and `THEN` accept optional payload/name text. PGEN now models that parser-side payload shape conceptually as `directive_payload_char = /([^)])/`: any character except `)` is payload text in default `regex_default` directive parsing. This is a family-level grammar rule derived from PCRE2's default backtracking-control verb-name semantics, not a special case for `m(m` or any one RGX repro payload.
- MARK shorthand still transports through `directive_verb` -> `directive_mark_shorthand` -> `directive_payload_simple`; named backtracking-control verb payloads transport through `directive_verb` -> `directive_named` -> `directive_payload_suffix` -> `directive_payload_simple`. Regex AST schema version stays `1`.
- PGEN does not yet model PCRE2 `PCRE2_ALT_VERBNAMES` escape-processing semantics for verb names; under the stable `regex_default` profile, an unescaped `)` terminates the directive payload.

## Release 1.1.15 / Contract 1.1.16 Highlights
- `1.1.15` is a PCRE2-conformance directive-payload patch over the `1.1.14` parser release.
- This specifically covers RGX PCRE2 conformance reports `PGEN-RGX-0029` and `PGEN-RGX-0030`.
- MARK shorthand directives such as `(*:m(m)` and named directives such as `(*PRUNE:m(m)` now accept literal `(` inside the directive payload, so full patterns like `(*:m(m)(?&y)(?(DEFINE)(?<y>b))` and `(*PRUNE:m(m)(?&y)(?(DEFINE)(?<y>b))` parse as a directive atom followed by the named subroutine call and the `DEFINE` conditional.
- MARK shorthand payloads transport through `directive_verb` -> `directive_mark_shorthand` -> `directive_payload_simple`; named directive payloads transport through `directive_verb` -> `directive_named` -> `directive_payload_suffix` -> `directive_payload_simple`; regex AST schema version stays `1`.

## Release 1.1.14 / Contract 1.1.15 Highlights
- `1.1.14` is a PCRE2-conformance quoted-literal patch over the `1.1.13` parser release; integration contract `1.1.15` pins the downstream AST shape.
- This specifically covers RGX PCRE2 conformance report `PGEN-RGX-0023`.
- `abc\Q(*+|\Eabc` now treats the metacharacters inside `\Q...\E` as quoted literal payload instead of re-reading `(`, `*`, `+`, and `|` as active regex syntax.
- The quoted segment transports as a first-class `quoted_literal` atom whose rule text includes the delimiters, for example `\Q(*+|\E`.
- Downstream AST adapters should handle `quoted_literal` alongside `literal` and `escape`; regex AST schema version stays `1`.

## Contract 1.1.14 Highlights
- `1.1.14` is a downstream AST-contract clarification over parser release `1.1.13`; it does not change the regex grammar, parser release version, or AST dump schema version.
- This specifically covers RGX PCRE2 conformance reports `PGEN-RGX-0021`, `PGEN-RGX-0022`, and the mixed literal/POSIX-class reports `PGEN-RGX-0027` and `PGEN-RGX-0028`.
- `[[:space:]]+`, `[[:blank:]]+`, `^[:a[:digit:]]+`, `^[:a[:digit:]:b]+`, and `[[:digit:]-]+` emit a `class_item` containing the first-class `posix_class` variant, with `posix_name = "space"`, `posix_name = "blank"`, or `posix_name = "digit"` respectively.
- Downstream AST adapters that walk character classes must handle `posix_class` alongside `class_range`, `class_literal`, and `class_escape` instead of treating it as an unknown `class_item` shape.

## Release 1.1.13 Highlights
- `1.1.13` is a PCRE2-conformance character-class recovery patch over the `1.1.12` downstream handoff.
- The headline change in `1.1.13` is accepting malformed POSIX-class opener text inside a character class when PCRE2 treats the second `[` as a literal fallback, such as `([[:]+)`.
- This specifically covers RGX PCRE2 conformance report `PGEN-RGX-0018`.
- The same bracket-literal fallback also covers the related malformed equivalence-opener spelling from `PGEN-RGX-0019`, `([[=]+)`, malformed collating-opener spelling from `PGEN-RGX-0020`, `([[.]+)`, nested literal-bracket class spelling from `PGEN-RGX-0024`, `[[,abc,]+]`, malformed POSIX-class body spelling from `PGEN-RGX-0025`, `[[:abcd:xyz]]`, and malformed POSIX-looking class text with an escaped `]` from `PGEN-RGX-0026`, `[abc[:x\]pqr]`.
- The fix is deliberately narrow:
  - `posix_class` now wins before literal fallback inside `class_item`
  - `[` is allowed as a `class_literal` fallback only after the stricter POSIX-class path fails
  - the compile-style validator now mirrors that fallback instead of reporting an unterminated POSIX class for the same malformed opener text
  - regex AST schema version stays `1`
- `1.1.13` carries forward the `1.1.12` control-escape validator hardening and all prior regex parser contract guarantees.

## Release 1.1.12 Highlights
- `1.1.12` is a PCRE2-conformance validator patch over the `1.1.11` downstream handoff.
- The headline change in `1.1.12` is accepting PCRE2 control escapes whose target byte looks like regex syntax, such as `^\ca\cA\c[;\c:`.
- This specifically covers RGX PCRE2 conformance report `PGEN-RGX-0017`.
- The fix is deliberately narrow:
  - the regex grammar already transports `\cX` forms through `control_escape`
  - the compile-style validator now skips the complete `\cX` escape instead of leaving the target byte behind for later class/quantifier scans
  - regex AST schema version stays `1`
- `1.1.12` carries forward the `1.1.11` malformed counted-quantifier compatibility and all prior regex parser contract guarantees.

## Release 1.1.11 Highlights
- `1.1.11` is a PCRE2-conformance syntax-compatibility patch over the `1.1.10` downstream handoff.
- The headline change in `1.1.11` is accepting malformed counted-quantifier spellings as ordinary literal text when PCRE2 treats them that way, rather than rejecting the pattern during PGEN parseability.
- This specifically covers the RGX PCRE2 conformance cluster `PGEN-RGX-0040` through `PGEN-RGX-0049`, plus `PGEN-RGX-0052`, including forms such as:
  - `a{1,2,3}b`
  - `a{65536`
  - `X{`
  - `X{}`
  - `X{12ABC}`
  - `X{,9]`
  - `a{(?#XYZ),2}`
- The grammar change is deliberately narrow:
  - valid counted quantifiers still bind through `quantifier` before literal fallback
  - malformed brace forms now fall back through `literal_char`, so downstream RGX receives the literal pattern surface PCRE2 accepts
  - the compile-style validator still rejects truly invalid closed counted quantifiers such as inverted ranges and closed bounds above `65535`
- `1.1.11` strengthens the upstream regression surface for that widening:
  - `regex_parser_integration_contract_v1.json` now declares representative malformed counted-quantifier literal samples
  - the generated-backend parseability adapter now covers the full fixed RGX cluster
  - the compile validator now has an explicit PCRE2 literal-malformed-counted-quantifier regression test
- `1.1.11` carries forward the `1.1.10` PCRE2 VERSION conditional support and all prior regex parser contract guarantees.

## Release 1.1.10 Highlights
- `1.1.10` is a syntax-widening patch over the `1.1.9` downstream handoff.
- The headline change in `1.1.10` is publishing PCRE2 VERSION conditionals requested in RGX bug report `PGEN-RGX-0016`.
- `1.1.10` adds support for conditional forms such as:
  - `(?(VERSION>=10.0)cat|dog)`
  - `(?(VERSION>=10)cat|dog)`
- `1.1.10` transports those condition bodies structurally as:
  - `version_condition`
  - `version_operator`
  - `version_number`
- This keeps RGX's parse-time short-circuit path simple: downstream can slice the complete `condition` body and evaluate it against its fixed PCRE2 compatibility version before constructing a runtime conditional node.
- `1.1.10` strengthens the upstream regression surface for that widening:
  - the published regex integration manifest now explicitly includes:
    - a compact VERSION comparison sample
    - a whitespace-bearing VERSION comparison sample with a missing minor component
  - the generated-backend integration tests now assert:
    - correct `version_condition`, `version_operator`, and `version_number` text preservation
    - absence of bare-name fallback on VERSION condition bodies
- `1.1.10` carries forward the `1.1.9` returned-capture subroutine widening:
  - `1.1.9` published PCRE2 `10.47+` returned-capture subroutine syntax requested in RGX feature request `PGEN-RGX-0015`.
  - `1.1.9` adds support for parenthesized subroutine-return forms such as:
    - `(?1(1))`
    - `(?&callee(+1,<cap>,'alt'))`
  - `1.1.9` transports those forms structurally as:
    - `subroutine_call`
    - `returned_capture_subroutine`
    - `subroutine_target`
    - `returned_capture_group_list`
    - `returned_capture_group`
  - `1.1.9` strengthens the upstream regression surface for that widening:
    - the published regex integration manifest now explicitly includes:
      - a numeric returned-capture subroutine sample
      - a named-target returned-capture subroutine sample with mixed numeric/named grouplist entries
    - the generated-backend integration tests now assert:
      - correct returned-capture spans for `(?1(1))`
      - absence of `inline_modifiers` misclassification on the widened subroutine surface
- `1.1.10` carries forward the `1.1.8` syntax and depth-resilience fixes:
  - non-ASCII literal atoms such as `🎉` now parse as real `literal` nodes instead of rejecting at byte `0`
  - mixed ASCII/UTF-8 literal runs such as `café` now preserve `literal = ["c", "a", "f", "é"]` instead of stopping at the first multibyte codepoint
  - nested capturing groups now accept at least `50` levels cleanly instead of tripping the generated parser's overly conservative recursion guard around depth `12`
- `1.1.10` also carries forward the public regex host hardening from `1.1.8`:
  - generated regex entrypoints now execute on a dedicated larger-stack worker thread
  - the generated recursion guard is widened but still bounded (`512`)
- `1.1.10` also carries forward the `1.1.8` regression-surface strengthening:
  - the published regex integration manifest now explicitly includes:
    - a pure Unicode literal sample (`🎉`)
    - a mixed ASCII/Unicode literal sample (`café`)
    - a `50`-level nested capturing-group sample
  - the generated-backend integration tests now assert:
    - exact literal text preservation for Unicode samples
    - exact nested capturing-group count for the `50`-level sample
- `1.1.10` carries forward the `1.1.7` accepted-tree disambiguation fix:
  - `(?(R)a|b)` and `(a)(?(R1)b|c)` now transport `condition` through `recursion_condition` instead of falling back to bare `name`
- `1.1.10` carries forward the `1.1.6` accepted-tree span-integrity fix:
  - tagged payloads such as `(?{native:validate_word})` now preserve `code_content = "validate_word"` instead of dropping the first payload byte and transporting `"alidate_word"`
- `1.1.10` carries forward the `1.1.5` accepted-tree fix and tagged-syntax widening:
  - tagged payloads such as `(?{lua:return true})` now transport as `code_block_lang` containing `code_lang` and `code_content` instead of being shadowed by `code_block_plain`
  - `rhai` is now published alongside `lua`, `js`, and `javascript` as a structurally preserved tagged source-body form
  - `native` and `wasm` are now published as structurally preserved tagged payload forms, while runtime/reference validation remains downstream-owned
- `1.1.10` carries forward the `1.1.4` accepted-tree fix:
  - numeric angle forms such as `\g<1>` now transport as `backreference` containing `subroutine_ref` / `signed_digits` instead of `simple_escape("g")` plus literal `<`, `1`, `>`
- `1.1.10` carries forward the `1.1.3` accepted-tree and host-validation fixes:
  - braced octal escapes such as `\o{101}` now transport as `escape` containing `octal_escape` / `octal_digits` instead of `simple_escape` plus counted quantifier
  - brace-style numeric escapes are skipped atomically during post-parse validation, so they are no longer re-read as counted quantifiers
- `1.1.10` carries forward the `1.1.2` syntax unblock:
  - named recursion conditions such as `(?(R&word)a|b)` now parse and transport as `conditional` plus `recursion_condition`
- `1.1.10` also carries forward the `1.1.1` accepted-tree correctness fixes:
  - whole-pattern recursion `(?R)` now classifies as `subroutine_call` / `subroutine_target` instead of `inline_modifiers`
  - numeric backreferences such as `\1` now classify as `backreference` instead of generic `escape`
  - explicit conditional false branches such as `(?(1)a|b)` now preserve separate `yes_branch` and `no_branch` spans
  - trailing quantifiers now bind to the final literal atom instead of an entire preceding literal run, so `ab+` now transports as `a` plus `b+`, not `(ab)+`-style grouping
- `1.1.10` also carries forward the `1.1.0` published syntax coverage:
  - negated POSIX classes such as `[[:^alnum:]]`
  - braced named backreferences such as `\k{name}`
  - bare-name and signed numeric conditional references
  - named recursion conditions such as `R&name` inside conditionals
  - left-open counted quantifiers such as `{,4}`
- The generated regex host path in `1.1.10` also continues to enforce the compile-style validation contract added in `1.1.0`, so obvious compile-invalid forms no longer slip through as successful parses.
- The release is additionally backed by the maintained PCRE2 compile-oracle lane documented in `PGEN_USER_GUIDE.md`.

## Supporting Documents
- Public host API:
  - `rust/src/embedding_api.rs`
- Public API contract:
  - `rust/docs/EMBEDDING_API_CONTRACT.md`
- Published regex flavor and operator-facing guidance:
  - `PGEN_USER_GUIDE.md`
- Shared issue-reporting protocol:
  - `docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md`
- Canonical released-parser bug ledger:
  - `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`
- Family proof/status surfaces:
  - `docs/book/src/roadmap-and-live-status.md`
  - `docs/reference/PGEN_SOTA_IMPLEMENTATION_ROADMAP.md`

## Stable Integration Surface
- Grammar family:
  - `regex`
- Stable host profile:
  - `regex_default`
- Stable metadata calls:
  - `embedding_api_contract()`
  - `parser_embedding_api_contract()`
- Stable regex convenience parse entry points, in `pgen::families::regex::embed` since embedding API `2.0.0`:
  - `parse_regex_default(...)`
  - `parse_regex_default_with_limits(...)`
  - `parse_regex_default_result(...)`
  - `parse_regex_default_with_limits_result(...)`
- Stable regex convenience AST-dump entry points, in the same module:
  - `parse_regex_default_ast_dump(...)`
  - `parse_regex_default_ast_dump_with_limits(...)`
- Stable generic grammar parse entry points:
  - `parse_grammar_profile(...)`
  - `parse_grammar_profile_with_limits(...)`
  - `parse_grammar_profile_result(...)`
  - `parse_grammar_profile_with_limits_result(...)`
- Stable generic grammar AST-dump entry points:
  - `parse_grammar_profile_ast_dump(...)`
  - `parse_grammar_profile_ast_dump_with_limits(...)`
  - `parse_grammar_profile_ast_dump_result(...)`
  - `parse_grammar_profile_ast_dump_with_limits_result(...)`
- Stable named-string entry points for bindings and adapters:
  - `parse_grammar_profile_named(...)`
  - `parse_grammar_profile_named_with_limits(...)`
  - `parse_grammar_profile_named_with_limits_result(...)`
  - `parse_grammar_profile_ast_dump_named(...)`
  - `parse_grammar_profile_ast_dump_named_with_limits(...)`
  - `parse_grammar_profile_ast_dump_named_with_limits_result(...)`
- Stable regex contract metadata available through `parser_embedding_api_contract()`, under these names since embedding API
  `2.0.0` (the names before it: `rust/docs/EMBEDDING_API_CONTRACT.md`, "The regex fields before `2.0.0`"):
  - `generated_backends["regex"]`: `true` where the generated regex parser is compiled in; no entry where it is not
  - `family_contracts["regex"].integration_contract_version`
  - `family_contracts["regex"].parser_release_version`
  - `family_contracts["regex"].ast_dump_schema_version`
- Stable integration invariants:
  - `input_ownership_model=borrowed_str`
  - `parse_session_model=stateless_per_call`
    - this is a host-surface guarantee, not a claim that the generated parser implementation is internally stateless
    - the generated Rust parser remains stateful per parser instance during a call, carrying parse cursor, memoization, recursion-guard, and semantic-runtime state
    - downstream consumers should treat each public parse API call as an independent session and should not rely on cross-call parser state
  - `zero_copy_input_boundary=true`
  - deterministic by default

## Build / Availability Requirements
- Real downstream use should require the generated regex backend.
- Startup or build validation should inspect:
  - `parser_embedding_api_contract().generated_backends.get("regex") == Some(&true)`
- If building directly from a PGEN checkout, enable the generated parser surface rather than relying on bootstrap-only builds.
- If the generated backend is unavailable, the stable failure mode is:
  - `E_BACKEND_UNAVAILABLE`

## Generated Parser Build Recipe (for downstream consumers like RGX)

`generated/*` is intentionally NOT git-tracked (per the Repository Layout policy in `docs/book/src/developer-architecture.md`). A fresh PGEN clone does NOT have `generated/regex_parser.rs` on disk. Downstream consumers must regenerate the parser before linking against `--features generated_parsers`. The build recipe below is the maintained, owner-supported path.

### TL;DR — two commands cover everything RGX needs

| When | Command |
|---|---|
| **Normal build** (incremental, idempotent) | `make -C subs/pgen/rust SHELL=/bin/bash regex_parser_bootstrap` |
| **Fresh start** (wipe + rebuild from absolute zero) | `make -C subs/pgen/rust SHELL=/bin/bash regex_parser_fresh` |

**`regex_parser_bootstrap`** handles every state:

- Fresh checkout, no `generated/` files at all → seeds everything from `grammars/*.ebnf` and produces `generated/regex_parser.rs`.
- Warm tree, `generated/ebnf.rs` already present → skips the seed step and just runs the standard `regex_parser` chain.
- Pulling new PGEN commits → run again; Make's incremental dep graph rebuilds only what changed.

It is **idempotent** — safe to run unconditionally on every RGX build.

**`regex_parser_fresh`** is the nuclear option — it runs `clean-all` (drops the entire `generated/` directory and `cargo clean`s `rust/target/`) and then runs `regex_parser_bootstrap`. Use this when something has gotten weird and you want a guaranteed-fresh rebuild from absolute zero.

Subsequent sections explain prerequisites, internals, and recovery paths.

### Prerequisites

| Tool | Version | How to verify |
|---|---|---|
| Rust toolchain | `1.95` or newer (project MSRV) | `rustc --version` |
| `cargo` | (ships with rustup) | `cargo --version` |
| GNU `make` | any recent | `make --version` |
| `bash` | any recent | `bash --version` |

The Rust toolchain floor is documented in `README.md` and enforced via `Cargo.toml`'s `rust-version`.

### Fresh start (clean reset of the PGEN submodule under RGX)

If RGX needs to wipe any cached state in `subs/pgen/` and rebuild the regex parser from absolute scratch (e.g. PGEN's `generated/` ended up in a broken intermediate state, or a partial pull left stale artifacts on disk), the simplest path is the combined wipe-and-rebuild target:

```bash
make -C subs/pgen/rust SHELL=/bin/bash regex_parser_fresh
```

This is **`clean-all` + `regex_parser_bootstrap` in one go**:

1. Drops the entire `generated/` directory.
2. Runs `cargo clean` to drop everything under `rust/target/`.
3. Bootstraps `generated/ebnf.rs` from `grammars/ebnf.ebnf` via the Rust frontend.
4. Runs the full `regex_parser` chain end-to-end.

Result: `generated/regex_parser.rs` is fresh from absolute zero. Typical wall time on a modern laptop: 4–6 minutes (the cargo full rebuild is the long pole).

#### Lower-level alternatives

If you want to clean without immediately rebuilding (e.g. to inspect state, or to clean before a different build sequence):

```bash
# Option 1 — Makefile clean targets:
make -C subs/pgen/rust SHELL=/bin/bash clean       # generated/*.{pl,json,rs,placeholder} + `cargo clean`
make -C subs/pgen/rust SHELL=/bin/bash clean-all   # the above PLUS rm -rf generated/

# Option 2 — manual wipe (if Make targets misbehave or you want ironclad isolation):
rm -rf subs/pgen/generated/                         # all PGEN-generated artifacts
rm -rf subs/pgen/rust/target/                       # all Rust build artifacts

# Option 3 — also reset uncommitted local changes inside subs/pgen.
# WARNING: destructive. Only do this when nothing local is worth keeping.
git -C subs/pgen reset --hard HEAD
git -C subs/pgen clean -fdx generated/ rust/target/
```

After any of these manual cleans, run `make -C subs/pgen/rust SHELL=/bin/bash regex_parser_bootstrap` to repopulate `generated/`.

> **Submodule pinning reminder for RGX**: keep `subs/pgen` pinned to a specific PGEN commit on `main`. After a fresh start + rebuild, the resulting `generated/regex_parser.rs` is fully a function of (a) the pinned commit's PGEN sources and (b) the generated-parser feature flags. Any drift between RGX deployments points to one of those two inputs, not to a non-deterministic build.

### Standard regen (when `generated/ebnf.rs` is already on disk)

The Make dependency graph chains the entire downstream build. From the PGEN repo root (or RGX's `subs/pgen/` submodule path), one command:

```bash
make -C rust SHELL=/bin/bash regex_parser
```

This transitively pulls in the bootstrap-mode AST pipeline binary, the bootstrap-safe annotation parsers (`return_annotation_parser` and `semantic_annotation_parser`), the EBNF frontend binary, the internal grammar-to-parser conversion steps, and finally `generated/regex_parser.rs`. The Makefile encodes the dependency chain:

| Target | Depends on | Output |
|---|---|---|
| `regex_parser` | `$(REGEX_JSON) $(RUST_AST_PIPELINE)` | `generated/regex_parser.rs` |
| `$(RUST_AST_PIPELINE)` | `$(AST_PIPELINE_SOURCES) $(SEMANTIC_ANNOTATION_PARSER) $(RETURN_ANNOTATION_PARSER)` | `rust/target/debug/ast_pipeline` |
| `$(SEMANTIC_ANNOTATION_PARSER)` | `$(SEMANTIC_ANNOTATION_JSON) $(RUST_AST_PIPELINE_BOOTSTRAP)` | `generated/semantic_annotation_parser.rs` |
| `$(RETURN_ANNOTATION_PARSER)` | `$(RETURN_ANNOTATION_JSON) $(RUST_AST_PIPELINE_BOOTSTRAP)` | `generated/return_annotation_parser.rs` |
| `$(RUST_AST_PIPELINE_BOOTSTRAP)` | `$(AST_PIPELINE_SOURCES)` | `rust/target/debug/ast_pipeline_bootstrap` |
| `$(RUST_EBNF_FRONTEND_BIN)` | `$(AST_PIPELINE_SOURCES) generated/ebnf.rs rust/build.rs` | the EBNF-to-JSON binary |

After `make regex_parser` completes, `generated/regex_parser.rs` is on disk and ready for `--features generated_parsers` builds.

### Cold-zero-clone bootstrap (when `generated/ebnf.rs` does NOT yet exist)

A single make target — `regex_parser_bootstrap` — handles the full cold-clone build, including seeding `generated/ebnf.rs` if it isn't on disk. The target is **idempotent**; running it on a warm tree skips the seed step and just runs the standard `regex_parser` chain.

```bash
make -C rust SHELL=/bin/bash regex_parser_bootstrap
```

That's the recommended single command for downstream consumers. RGX should call this from its build script when bringing up a fresh `subs/pgen/`.

#### What the target does internally

The chicken-and-egg used to be: building `ast_pipeline` with `--features ebnf_dual_run` required `include!("generated/ebnf.rs")`, but that file is itself produced by `ast_pipeline`. The fix (landed alongside this contract version) splits the two: `build.rs` now sets a `has_generated_ebnf_parser` cfg flag only when `generated/ebnf.rs` exists, and the `include!()` site in `lib.rs` is gated on that cfg. The hand-written Rust EBNF frontend (`rust/src/ebnf_frontend.rs`) — whose main parsing path is hand-written and only uses the generated `EbnfParser` as an optional cross-check — is now also gated, so the cross-check is skipped when `generated/ebnf.rs` isn't built yet.

Result: `cargo build --features ebnf_dual_run --bin ast_pipeline` succeeds even with no `generated/` files. The Rust EBNF frontend produces `generated/ebnf.json` from `grammars/ebnf.ebnf`, and the same binary then converts JSON → `generated/ebnf.rs`. After that initial seed, the binary is rebuilt (now with the cross-check active) and the normal `regex_parser` chain runs to completion.

⛔ **There is no Perl fallback any more.** This paragraph used to say that `tools/ebnf_to_json.pl` was *retained but not recommended*; `LANG-CAPABILITY-AUDIT.10.6` retired that frontend and `.10.7` deleted the file. The known feature-coverage limitations that made it "not recommended" were measured and were worse than advertised — it was blind to 25 of the regex grammar's 276 rules, the whole modern `code_*` family. **The Rust EBNF frontend is the only supported path, and it needs no Perl at all.**

#### Manual decomposition (if you want to debug each step)

```bash
# Step A — build ast_pipeline. Compiles even with no generated/ebnf.rs
# because has_generated_ebnf_parser is unset; the EbnfParser cross-check
# inside ebnf_frontend.rs is cfg-gated and elided.
cargo build --manifest-path rust/Cargo.toml --features ebnf_dual_run --bin ast_pipeline

# Step B — Rust EBNF frontend: grammars/ebnf.ebnf -> generated/ebnf.json.
mkdir -p generated
rust/target/debug/ast_pipeline grammars/ebnf.ebnf --emit-raw-ast-json generated/ebnf.json

# Step C — JSON -> generated/ebnf.rs (BOOTSTRAP-MODE seed).
# --bootstrap-mode is REQUIRED here (PGEN-RGX-0090): the generated annotation
# backend does not exist yet at this point in a cold clone, so annotation
# parsing routes through the hand-rolled bootstrap surface BY DESIGN for the
# seed. Without the flag, the annotation-backend guard REFUSES with
# "Error: REFUSED: return annotation ... needs the generated annotation
# backend ..." and exits nonzero.
rust/target/debug/ast_pipeline \
    --generate-parser --bootstrap-mode --debug --eliminate-left-recursion \
    generated/ebnf.json -o generated/ebnf.rs

# Step D — rebuild ast_pipeline. Now has_generated_ebnf_parser is set;
# subsequent runs of the EBNF frontend cross-check the generated parser
# against the hand-written walk for verification.
cargo build --manifest-path rust/Cargo.toml --features ebnf_dual_run --bin ast_pipeline

# Step E — standard regex_parser chain.
make -C rust SHELL=/bin/bash regex_parser
```

A downstream consumer like RGX should typically:
- Call `make -C subs/pgen/rust SHELL=/bin/bash regex_parser_bootstrap` from its build script. Idempotent — safe to run on every build.
- Treat the seed step as a rare event tied to PGEN bootstrap-grammar changes; subsequent runs on a warm tree skip step A-C and just run step D-E.

### Downstream usage

```bash
# Build the embedding-API library + binaries that include the regex parser.
cargo build --manifest-path rust/Cargo.toml --features generated_parsers

# Probe the regex parser end-to-end.
echo -n 'a*' > /tmp/sample.txt
cargo run --manifest-path rust/Cargo.toml --features generated_parsers --bin parseability_probe -- \
    --parse regex /tmp/sample.txt --profile regex_default
cargo run --manifest-path rust/Cargo.toml --features generated_parsers --bin parseability_probe -- \
    --parse-dump-ast-pretty regex /tmp/sample.txt /tmp/sample_ast.json --profile regex_default
```

### Determinism check

Per slice 5's verification policy, the regen path is deterministic given the same input. To confirm a clean regen:

```bash
make -C rust SHELL=/bin/bash regex_parser \
    && shasum -a 256 generated/regex_parser.rs > /tmp/sha1
make -C rust SHELL=/bin/bash regex_parser \
    && shasum -a 256 generated/regex_parser.rs > /tmp/sha2
diff /tmp/sha1 /tmp/sha2   # must be empty
```

Two consecutive regens against the same PGEN checkout must produce byte-identical `generated/regex_parser.rs`. The SHA itself shifts whenever the grammar source or the PGEN pipeline source legitimately changes; the contract is determinism, not a fixed SHA.

### Pulling a new PGEN

When a downstream consumer pulls new PGEN commits, regenerate the parser to pick up any grammar/codegen changes:

```bash
git -C <pgen-submodule-path> pull --ff-only
make -C rust SHELL=/bin/bash regex_parser     # incremental: only rebuilds if inputs changed
```

If the changes touch the bootstrap chain (return_annotation, semantic_annotation grammars or any pipeline code those parsers depend on), redo steps 2-4 of the cold-checkout recipe above.

### What can go wrong

| Symptom | Cause | Fix |
|---|---|---|
| `cargo build --features generated_parsers` errors `file not found: generated/regex_parser.rs` | bootstrap target not run yet on a fresh clone | run `make -C rust SHELL=/bin/bash regex_parser_bootstrap` |
| `make regex_parser` errors at the EBNF-to-JSON step (`ast_pipeline: not found`) | the bin hasn't been built yet | use `make regex_parser_bootstrap` instead — it builds `ast_pipeline` first |
| `regex_parser_bootstrap` fails at the seed step with a Rust compile error mentioning `ebnf_generated_parser` or `EbnfParser` | likely an outdated PGEN checkout where the cfg gating wasn't yet in place | pull PGEN to a commit at or after the contract `1.1.35` cold-clone fix |
| Two consecutive `make regex_parser_bootstrap` produce different `generated/regex_parser.rs` SHAs | non-determinism bug — please file an issue | report; do NOT ship the unstable parser |
| Grammar parse error during the grammar-conversion step | a partially-synced or hand-edited PGEN checkout | restore the PGEN checkout to a clean state (`git -C subs/pgen checkout -- .`); rerun bootstrap |
| `make: *** No rule to make target ...` | called from the wrong directory | always use `make -C subs/pgen/rust ...` (or `cd subs/pgen && make -C rust ...`) |
| Build succeeds but `parser_embedding_api_contract().generated_backends` has no entry `regex` at runtime | RGX's own build wasn't rebuilt with `--features generated_parsers` after the bootstrap | rebuild RGX with the feature enabled |

### Removed: the typed-entry-point fast path

⛔ **This build variant no longer exists.** The `--enable-parser-hooks` regeneration mode and the
`parse_regex_typed()` entry points it emitted were REMOVED by direct director ruling
(`PARSER-NEUTRALITY.1`, 2026-07-20 — see the Maintenance Update above and
`docs/decisions/feedback_no_parser_hooks_full_neutrality.md`): the AST pipeline carries no
per-parser extension mechanism. There is one supported build, the one documented above, and one
supported entry point, `parse_regex()`. Consumers that were regenerating with the hook flag should
drop it; the default emit is the only emit.

## Stable Diagnostics Contract
- Stable diagnostic codes:
  - `E_BACKEND_UNAVAILABLE`
  - `E_PARSE_FAILURE`
  - `E_INPUT_TOO_LARGE`
  - `E_INVALID_LIMITS`
  - `E_INVALID_ARGUMENT`
  - `E_UNSUPPORTED_PROFILE`
- Parse diagnostics now expose a stable optional machine-localizable location object:
  - `location.byte_offset`
  - `location.line`
  - `location.column`
- The location object is emitted when the selected parser backend can localize the parse failure precisely.
- Regex parse failures through the generated regex backend are expected to populate this location object.

## Stable AST-Dump Schema Contract
- Regex AST-dump JSON is transport-stable and schema-stable at schema version `1`.
- Schema version `1` stabilizes the recursive node envelope and variant encoding:
  - top-level node object fields:
    - `rule_name`
    - `span`
    - `content`
  - `span` fields:
    - `start`
    - `end`
  - `content` is an externally tagged JSON object with exactly one active variant:
    - `Terminal`
    - `TransformedTerminal`
    - `Sequence`
    - `Alternative`
    - `Quantified`
- Representative shape:

```json
{
  "rule_name": "regex",
  "span": {
    "start": 0,
    "end": 3
  },
  "content": {
    "Sequence": [
      {
        "rule_name": "atom",
        "span": {
          "start": 0,
          "end": 1
        },
        "content": {
          "Terminal": "a"
        }
      }
    ]
  }
}
```

- This schema contract is about JSON shape, field names, and variant encoding.
- Integration contract `1.1.21` explicitly guarantees the POSIX-class-plus-literals character-class shape:
  - `[[:digit:]-   ]` transports `[:digit:]` through `posix_class` with `posix_name = "digit"`
  - the following `-` and ordinary spaces transport as separate `class_literal` items, not as a `class_range`
  - this is a contract clarification over the existing PCRE2 character-class grammar shape; parser release remains `1.1.19` and regex AST schema version stays `1`
- Integration contract `1.1.22` explicitly guarantees resource-depth resilience for two legal PCRE2 conformance shapes:
  - a deeply nested `80`-capture pattern followed by `\80`
  - a grammar-like recursive named-group interpolation pattern using nested `\g<...>` references
  - this is a host/code-generation resilience guarantee over parser release `1.1.20`; it does not introduce a new AST schema version
- Integration contract `1.1.23` explicitly guarantees the 2026-04-14 PCRE2 source-derived audit slice:
  - grammar additions include `\K`, one-digit and whitespace-braced hex/octal escapes, string callouts, `(*atomic:...)`, non-atomic lookarounds, scan-substring groups, script-run groups, strict modifier forms, and strict no-whitespace VERSION conditionals
  - compile-contract validation now covers numeric callout bounds, PCRE2 start-option and verb tables, non-ACCEPT verb quantification, `\K` lookaround restrictions, forbidden class escapes, POSIX class-name validation, scan-substring reference existence, unsupported default escapes, and `(?R1)` rejection
  - comma-only `{,}` is now a literal brace/comma/brace sequence, not a counted quantifier
- Integration contract `1.1.24` explicitly guarantees the short-property and quoted-class PCRE2 source slice:
  - `\pL` and `\PN` transport through `property_escape`, not through `simple_escape` fallback plus a literal property letter
  - supported short property letters are the PCRE2 one-letter general categories `C`, `L`, `M`, `N`, `P`, `S`, and `Z`, in either case
  - `[z\Qa-d]\E]` transports the quoted class region through `quoted_class_literal`, including the quoted `]` as class content
  - malformed short property escapes and empty quoted class regions that leave no substantive class item are rejected by the generated-host compile contract
- Integration contract `1.1.25` explicitly guarantees the bounded-lookbehind, Unicode-name, and orphan-class-`\E` PCRE2 source slice:
  - `(?<=a{1,3})b` and `(?<=a(*ACCEPT)b)c` are accepted, while unbounded forms such as `(?<=a+)b` remain rejected
  - `(?'ABáC'...)\g{ABáC}` transports the Unicode capture name through the generated regex backend, with PCRE2's non-empty, non-leading-digit, and `128`-byte name limit enforced by the generated-host compile contract
  - `^[\Eabc]` transports orphan class `\E` through `stray_class_end_quote` while keeping the substantive class atoms as literals
  - `^[a-\Ec]` permits zero-width class markers before the range right endpoint without treating `\E` as a substantive escaped endpoint
  - malformed `\k` named-reference spellings and overlong capture names are rejected by the generated-host compile contract
- Integration contract `1.1.26` explicitly guarantees the single-code-unit escape and conditional-callout assertion PCRE2 source slice:
  - `ab\Cde` transports `\C` as `single_byte_escape`, not `simple_escape`
  - `^(?(?C25)(?=abc)abcd|xyz)` transports the condition through `condition_callout_assertion`, preserving `condition_callout = "?C25)"`, `callout_arg = "25"`, and `condition_assertion = "?=abc"`
  - `^(?(?C$abc$)(?=abc)abcd|xyz)` uses the same conditional-callout assertion shape while preserving the dollar-delimited string callout payload through `callout_arg`, `callout_string`, and `callout_dollar_string`
  - compile-option-sensitive behavior for `\C`, such as PCRE2's `PCRE2_NEVER_BACKSLASH_C` mode or UTF lookbehind restrictions, remains outside the stable `regex_default` syntax contract unless PGEN publishes a profile option for it
- Integration contract `1.1.27` explicitly guarantees the PCRE2 POSIX word-boundary alias and DEFINE-in-lookbehind source slice:
  - `[[:<:]]red[[:>:]]` transports `[[:<:]]` and `[[:>:]]` through exact `posix_word_boundary_alias` atoms
  - `[a[:<:]]` remains rejected because PCRE2 recognizes only the exact standalone alias sequences, not `<` or `>` as general `posix_name` values
  - `(?<=X(?(DEFINE)(.*))Y).` is accepted because `(?(DEFINE)...)` is declarative and zero-width for lookbehind-length validation
  - unbounded quantifiers in ordinary lookbehind bodies remain rejected by the generated-host compile contract
- Integration contract `1.1.28` explicitly guarantees the PCRE2 UTF-alias and scan-substring forward-reference source slice:
  - `(*UTF8)\x{1234}` is accepted as a UTF start-option alias rather than rejected as an unknown verb/start option
  - `(*scs:(1)a)(a)|x` is accepted because absolute scan-substring references are checked against the full pattern capture count, not only captures declared before the scan-substring group
  - `(*scs:(<GOOD_NAME>)a)(?<GOOD_NAME>a)` is accepted because named scan-substring references are checked against the full pattern name inventory
  - forward relative scan-substring references such as `+1` and `+2` are accepted when they resolve into the full capture inventory; negative relative references still require an already-available prior capture
- Integration contract `1.1.29` explicitly guarantees the PCRE2 class-quote and quoted-literal source slice:
  - `a[\NB]c` is rejected because plain `\N` is not a legal escape inside a character class
  - `^[\Qa\E-\Qz\E]+` transports the class body as one `class_range` with two `quoted_class_range_atom` endpoints
  - `[\d-x]` and `[\pL-x]` are rejected because shorthand and property escapes are not literal character range endpoints
  - `\Qabc\$xyz\E` transports as one `quoted_literal`, preserving the body backslash-dollar through `quoted_literal_escaped_char` rather than `simple_escape`
- Integration contract `1.1.30` explicitly guarantees the wide braced-hex class-range endpoint source slice:
  - `[z-\x{100}]` is accepted because the generated-host compile contract compares `z` against decoded codepoint `0x100`, not against the byte value for `x`
  - `[\x{100}-z]` remains rejected as a descending range
  - malformed braced class escapes remain literal transport for the PCRE2 `bad_escape_is_literal` oracle lane rather than becoming invented numeric-decoder failures
- Integration contract `1.1.31` explicitly guarantees the bare-octal class-range endpoint source slice:
  - `[\000-\037]`, `[\010-\037]`, and `[a-\377]` are accepted because bare `\NNN` endpoints are consumed atomically and compared by decoded octal codepoint
  - `[\001-\x1f]` and `[\001-\x{1f}]` are accepted because bare-octal endpoints compare correctly against single-byte and braced hex endpoints
  - `[\x1f-\0]` is rejected as a descending range because decoded endpoints are `31..0`
- Integration contract `1.1.20` explicitly guarantees PCRE2 braced `\k{...}` named backreferences with optional space/tab padding:
  - `(?'name'ab)\k{ name }(?P=name)` transports the padded named backreference as `backreference` -> `braced_name_ref`
  - the named payload transports under `name = "name"` while the enclosing `braced_name_ref` rule text remains `{ name }`
  - the contract slice is shape-based for the PCRE2 brace-delimited name-reference family, not a literal special case for `name`
- Integration contract `1.1.19` explicitly guarantees PCRE2 braced `\g{...}` numeric backreferences with optional space/tab padding:
  - `(A)(\g{ -2 }B)` transports the reference as `backreference` -> `subroutine_ref` -> `braced_subroutine_ref` -> `signed_digits`
  - the signed numeric payload transports as `signed_digits = "-2"` while the enclosing `subroutine_ref` rule text remains `{ -2 }`
  - `\g{...}` with brace delimiters remains a backreference form; `\g<...>` and `\g'...'` remain Oniguruma-style subroutine-reference forms
  - this contract slice is shape-based for the PCRE2 braced numeric reference family, not a literal special case for `-2`
- Integration contract `1.1.18` explicitly guarantees PCRE2 atomic alpha-lookaround assertion aliases in conditional assertion position:
  - `(?(*pla:foo).{6}|a..)` transports the condition as `condition_assertion` -> `alpha_condition_assertion` -> `atomic_alpha_lookaround_name`, with `atomic_alpha_lookaround_name = "pla"`
  - the modeled family includes `pla` / `positive_lookahead`, `nla` / `negative_lookahead`, `plb` / `positive_lookbehind`, and `nlb` / `negative_lookbehind`
  - non-atomic lookaround and script-run alpha assertion aliases are not part of this `regex_default` contract slice yet
- Integration contract `1.1.17` explicitly guarantees the default PCRE2 backtracking-control directive payload shape, including MARK/PRUNE/SKIP/THEN:
  - directive payload characters are any characters except the verb-closing `)` under the stable `regex_default` profile
  - `(*MARK:m'm)(*PRUNE:p"p)(*SKIP:s(s)` transports the three payloads as `directive_payload_simple` values `m'm`, `p"p`, and `s(s`
  - `(*THEN:m(m)(?&y)(?(DEFINE)(?<y>b))` transports the leading directive as `directive_name = "THEN"` and `directive_payload_simple = "m(m"`
  - MARK shorthand still uses `(*:NAME)`; named backtracking-control verbs use `(*VERB:NAME)` and transport the name through `directive_payload_suffix`
  - `PCRE2_ALT_VERBNAMES` escape-processing semantics are not modeled by `regex_default`
  - this contract slice is intentionally shape-based: the listed payload samples are witnesses for the non-`)` rule, not the complete accepted payload set
- Integration contract `1.1.16` explicitly guarantees PCRE2 MARK shorthand directive payloads with literal `(`:
  - `(*:m(m)(?&y)(?(DEFINE)(?<y>b))` transports the leading directive as `directive_verb` with `directive_mark_shorthand` payload `m(m`
  - `(*PRUNE:m(m)(?&y)(?(DEFINE)(?<y>b))` transports the leading directive as `directive_verb` with `directive_name = "PRUNE"` and `directive_payload_simple = "m(m"`
  - downstream consumers should treat literal `(` as payload text inside directive verbs until the verb-closing `)` is reached
- Integration contract `1.1.15` explicitly guarantees PCRE2 quoted literals as first-class `quoted_literal` atoms:
  - `abc\Q(*+|\Eabc` transports the quoted section through `quoted_literal` with rule text `\Q(*+|\E`
  - downstream consumers should treat `quoted_literal` as an atom-level payload sibling of `literal` and `escape`
- Integration contract `1.1.14` explicitly guarantees that valid POSIX character classes inside character classes remain transported as `class_item` -> `posix_class` rather than being degraded to literal text:
  - `[[:space:]]+` transports the POSIX class through `posix_class` with `posix_name = "space"`
  - `[[:blank:]]+` transports the POSIX class through `posix_class` with `posix_name = "blank"`
  - `^[:a[:digit:]]+` transports the leading `:` and `a` as `class_literal` items and the embedded POSIX class through `posix_class` with `posix_name = "digit"`
  - `^[:a[:digit:]:b]+` transports the surrounding `:`, `a`, `:`, and `b` as `class_literal` items while preserving the embedded `digit` POSIX class through `posix_class`
  - `[[:digit:]-]+` transports `[:digit:]` through `posix_class` with `posix_name = "digit"` and the trailing `-` as a separate `class_literal`
  - `[[:digit:]-   ]` extends the same guarantee to the PCRE2 class item shape where the trailing `-` and ordinary spaces are separate `class_literal` items rather than a `class_range`
  - downstream consumers should treat `posix_class` as a first-class `class_item` variant alongside `class_range`, `class_literal`, and `class_escape`
- Contract `1.1.31` publishes parser release `1.1.29` bare-octal class-range endpoint ordering by decoded octal codepoint value, carries forward parser release `1.1.28` braced-hex class-range endpoint ordering, parser release `1.1.27` PCRE2 character-class quoted range endpoints, literal backslash preservation inside `\Q...\E`, plain-class-`\N` rejection, and nonliteral class-range endpoint rejection, parser release `1.1.26` PCRE2 UTF width start-option aliases and scan-substring forward-reference validation, parser release `1.1.25` PCRE2 POSIX word-boundary aliases and DEFINE-in-lookbehind length handling, parser release `1.1.24` PCRE2 single-code-unit `\C` transport and callout-prefixed conditional assertion support, parser release `1.1.23` PCRE2 bounded-lookbehind, Unicode-name, and orphan-class-`\E` support, parser release `1.1.22` PCRE2 short-property and quoted-class literal support, parser release `1.1.21` PCRE2 source-derived syntax and compile-contract alignment, and parser release `1.1.20` resource-depth resilience for legal deep PCRE2 conformance inputs, contract `1.1.21` for the `[[:digit:]-   ]` POSIX-class-plus-literals AST shape, parser release `1.1.19` PCRE2-compatible braced `\k{...}` named backreference whitespace handling, parser release `1.1.18` braced `\g{...}` numeric backreference whitespace handling, parser release `1.1.17` atomic alpha-lookaround assertion aliases, parser release `1.1.16` generalized directive payload transport to the default non-`)` verb-name shape, parser release `1.1.15` literal-`(` directive payload support, parser release `1.1.14` PCRE2-compatible `\Q...\E` quoted literal transport, parser release `1.1.13` PCRE2-compatible fallback for malformed POSIX-class opener text inside character classes, control-escape validator hardening, malformed counted-quantifier literal spellings, returned-capture subroutine syntax, Unicode literal support, and deeper nested-group headroom, all while keeping this JSON schema version stable:
  - `[\000-\037]` and `[a-\377]` now pass the generated-host compile contract because bare-octal endpoints are decoded before range-order comparison
  - `[\x1f-\0]` is now rejected by the generated-host compile contract as a descending range
  - `[z-\x{100}]` now passes the generated-host compile contract because braced hex endpoints are decoded before range-order comparison
  - `[\x{100}-z]` remains rejected by the generated-host compile contract as a descending range
  - `a[\NB]c` is now rejected by the generated-host compile contract because plain `\N` is not legal inside a PCRE2 character class
  - `^[\Qa\E-\Qz\E]+` now transports the class body as `class_range` with `quoted_class_range_atom` endpoints
  - `[\d-x]` and `[\pL-x]` are now rejected because shorthand/property escapes are not literal class-range endpoints
  - `\Qabc\$xyz\E` now transports as one `quoted_literal` preserving `\$` as literal quoted content
  - `(*UTF8)\x{1234}` now passes the generated-host PCRE2 start-option validator as a UTF width alias
  - `(*scs:(1)a)(a)|x` now passes scan-substring capture-list validation even though capture group `1` appears later in the pattern
  - `(*scs:(<GOOD_NAME>)a)(?<GOOD_NAME>a)` now passes named scan-substring capture-list validation against a later named group
  - `[[:<:]]red[[:>:]]` now transports PCRE2 word-boundary aliases as exact `posix_word_boundary_alias` atoms
  - `(?<=X(?(DEFINE)(.*))Y).` now passes the generated-host lookbehind compile contract because `DEFINE` conditionals are declarative and zero-width for length analysis
  - `ab\Cde` now transports `\C` as `single_byte_escape`
  - `^(?(?C25)(?=abc)abcd|xyz)` now transports the condition through `condition_callout_assertion`
  - `^(?(?C$abc$)(?=abc)abcd|xyz)` now preserves the same conditional-callout assertion shape with a string callout payload
  - `(?<=a{1,3})b` and `(?<=a(*ACCEPT)b)c` now pass the generated-host compile contract
  - `(?<=a+)b`, `(?<=a*)b`, and `(?<=a{2,})b` remain rejected as unbounded variable-length lookbehind
  - `(?'ABáC'...)\g{ABáC}` now transports through the Unicode-name path instead of failing at the first non-ASCII name byte
  - `^[\Eabc]` now treats orphan class `\E` as a zero-width `stray_class_end_quote`
  - `^[a-\Ec]` now skips the zero-width `\E` marker before the range right endpoint
  - malformed `\k`, empty `\k{}`, names beginning with digits, and names longer than PCRE2's `128`-byte limit are rejected by the generated-host compile contract
  - `\pL` now transports as `property_escape` with `short_prop_letter`, not as `simple_escape("p")` plus literal `L`
  - `[z\Qa-d]\E]` now transports the class quote as `quoted_class_literal`
  - the `PGEN-RGX-0054` pattern with `80` nested capturing groups plus `\80` now parses without host stack abort or generated recursion-guard rejection
  - the `PGEN-RGX-0055` recursive named-group interpolation pattern now parses without host stack abort
  - `(?'name'ab)\k{ name }(?P=name)` now transports the padded named backreference as `backreference` -> `braced_name_ref`, not `simple_escape("k")` plus literal `{ name }`
  - `(A)(\g{ -2 }B)` now transports the padded relative reference as `backreference` -> `subroutine_ref` -> `braced_subroutine_ref` -> `signed_digits`, not `simple_escape("g")` plus literal `{ -2 }`
  - `(?(*pla:foo).{6}|a..)` now parses the leading conditional alpha-lookahead assertion condition instead of rejecting at byte `0`
  - `(*:m(m)(?&y)(?(DEFINE)(?<y>b))` now parses the leading `(*:m(m)` directive before the following subroutine call and `DEFINE` conditional instead of rejecting at byte `0`
  - `(*PRUNE:m(m)(?&y)(?(DEFINE)(?<y>b))` now parses the leading `(*PRUNE:m(m)` directive through the same payload-character widening
  - `abc\Q(*+|\Eabc` now transports the quoted metacharacter segment through `quoted_literal` instead of treating `(` as active group syntax
  - `([[:]+)` now treats the inner `[` and `:` as ordinary character-class literals once the stricter POSIX-class form fails
  - `([[=]+)` now likewise treats the inner `[` and `=` as ordinary character-class literals
  - `([[.]+)` now likewise treats the inner `[` and `.` as ordinary character-class literals
  - `[[,abc,]+]` now treats the inner `[` and comma-separated payload as ordinary character-class literals, then parses the trailing `]` as a literal atom after the class quantifier
  - `[[:abcd:xyz]]` now treats the malformed POSIX-class body as ordinary class literals, then parses the trailing `]` as a literal atom after the class
  - `^\ca\cA\c[;\c:` now treats `\c[` as a complete control escape instead of re-reading `[` as an unterminated character class opener
  - `a{1,2,3}b` now transports the malformed counted-quantifier body as literal text instead of rejecting after `a`
  - `X{`, `X{A`, `X{1234`, and `X{1,` now preserve the unterminated brace spellings as literals
  - `X{12ABC}`, `X{,9`, and `X{,9]` now preserve malformed alphanumeric/left-open brace forms as literals
  - `a{(?#XYZ),2}` now preserves the surrounding brace/comma/digit text while still transporting `(?#XYZ)` through `comment_group`
  - `(?(VERSION>=10.0)cat|dog)` now transports the condition as `version_condition` with `version_operator = ">="` and `version_number = "10.0"`
  - `(?(VERSION=10)cat|dog)` now transports as a strict PCRE2 `version_condition`, while whitespace-bearing forms such as `(?(VERSION >= 10)cat|dog)` are rejected by the generated-host contract
  - `a{,}b` now transports `{`, `,`, and `}` as literal text rather than a `counted_quantifier`
  - `(?C"alpha""beta")` and `(?C{left}}right})` now transport as string callouts with doubled-delimiter payload escaping
  - `(?*foo)`, `(*napla:foo)`, `(*atomic:foo)`, `(*sr:foo)`, and `(.)(*scs:(1)foo)` now parse through the corresponding PCRE2 group families
  - `(?R1)` is rejected; use `(?R)` for whole-pattern recursion or `(?R(1))` for returned-capture whole-pattern recursion
  - `(?1(1))` now transports as `subroutine_call` containing `returned_capture_subroutine`, `subroutine_target`, `returned_capture_group_list`, and `returned_capture_group`
  - `(?&callee(+1,<cap>,'alt'))` now preserves mixed numeric and named returned-capture grouplist entries without falling back to `inline_modifiers`
  - `🎉` now transports as a single `literal` node spanning the full UTF-8 codepoint
  - `café` now transports as four `literal` nodes, preserving `é` as the final multibyte atom
  - nested capturing groups remain accepted at least through `50` levels
  - `(?(R)a|b)` now transports `condition` through `recursion_condition`
  - `(a)(?(R1)b|c)` now transports `condition` through `recursion_condition` instead of `name`
  - `(?{native:validate_word})` now preserves `code_content = "validate_word"` instead of starting one byte late
  - `(?{lua:return true})` now transports as `code_block_lang` plus `code_lang`, not `code_block_plain`
  - `(?{rhai:...})`, `(?{native:...})`, and `(?{wasm:...})` are now accepted through the same tagged code-block structure
  - `\g<1>` now transports as outer `backreference` plus inner `subroutine_ref` / `signed_digits`, not `simple_escape("g")` plus literal `<`, `1`, `>`
  - `\o{101}` now transports as outer `escape` plus inner `octal_escape` / `octal_digits`, not `simple_escape` plus counted `quantifier`
  - `(?R)` now transports as `subroutine_call`
  - `\1` now transports as `backreference`
  - `(?(1)a|b)` now transports with separate `yes_branch` / `no_branch`
  - `(?(R&word)a|b)` now parses and transports `R&word` as `recursion_condition` while preserving nested `name = "word"`
  - `ab+` now transports with final-atom quantifier binding
  - brace-style numeric escapes no longer trip counted-quantifier validation during post-parse compile checks
- Downstream consumers that interpret specific `rule_name` values should pin to a parser release version and rerun their own AST compatibility suite on upgrade.
- This document does not promise stable internal Rust AST node types.

## Current External Hardening Baseline
- The maintained PCRE2 compile-oracle lane is now part of the downstream trust story for the regex release.
- Current tracked baseline:
  - `cases_executed=2195`
  - `expected_parse_ok_total=1613`
  - `expected_parse_fail_total=582`
  - `parse_expectation_match_total=1843`
  - `parse_expectation_mismatch_total=352`
  - `false_accept_total=307`
  - `false_reject_total=45`
- This does not reopen the closed `regex` family row by itself, but it is the main maintained future hardening lane for downstream trust widening.

## Published Regex Flavor Summary
- The currently published regex parser accepts:
  - empty regex
  - raw regex bodies, not host-language delimiter wrappers
  - alternation and concatenation
  - whole-pattern recursion `(?R)`
  - returned-capture subroutine calls such as `(?1(1))` and `(?&name(+1,<cap>))`
  - capturing, noncapturing, named, and atomic groups
  - lookahead and lookbehind assertions
  - bounded variable-length lookbehind such as `(?<=a{1,3})b`
  - PCRE2 control verbs inside lookbehind such as `(?<=a(*ACCEPT)b)c`
  - greedy, lazy, and possessive quantifiers
  - counted quantifier forms such as `{3}`, `{2,}`, `{2,4}`, and `{,4}`
  - comma-only `{,}` as literal text rather than a counted quantifier
  - final-atom quantifier binding for literal runs, so `ab+` means literal `a` followed by quantified `b`
  - char classes, negated char classes, ranges, quoted class literals, orphan class `\E` as a zero-width marker, and POSIX classes
  - negated POSIX classes such as `[[:^alnum:]]`
  - PCRE2 POSIX word-boundary aliases `[[:<:]]` and `[[:>:]]`
  - anchors including `^`, `$`, `\A`, `\Z`, `\z`, `\b`, `\B`, and `\G`
  - PCRE2 single-code-unit escape `\C`, transported as `single_byte_escape`
  - Unicode property escapes including braced forms such as `\p{L}` and short forms such as `\pL`
  - backreferences including `\1`, `\k<name>`, `\k'name'`, and `\k{name}`, with numeric forms preserved as backreference constructs rather than generic escapes
  - Unicode capture names and named references such as `(?'ABáC'...)\g{ABáC}`, under PCRE2's non-empty, non-leading-digit, and `128`-byte name contract
  - subroutine-reference forms such as `\g{1}` and `\g<1>`, with numeric angle form preserved as `backreference` plus `subroutine_ref`
  - parenthesized returned-capture subroutine forms that preserve a comma-separated return grouplist
  - inline modifiers and scoped modifiers
  - conditional regex forms whose condition may be:
    - a lookaround assertion
    - a PCRE2 VERSION comparison such as `VERSION>=10.0` or `VERSION=10`
    - a bare name
    - an explicit name reference
    - digits
    - signed digits
    - a recursion condition such as `R`, `R1`, or `R&name`
    - a callout-prefixed assertion such as `?C25)(?=abc` inside `^(?(?C25)(?=abc)abcd|xyz)`
    - a `DEFINE` declaration such as `(?(DEFINE)(?<name>...))`
  - explicit conditional false-branch transport, so `(?(1)a|b)` preserves distinct `yes_branch` and `no_branch` spans
  - named recursion conditions such as `(?<word>a)(?(R&word)b|c)` (the group the condition names must exist)
  - embedded code-block syntax such as `(?{...})` and language-tagged variants
- Embedded code-block parser-layer contract:
  - plain `(?{...})` is preserved as opaque generic payload
  - `lua`, `js`, `javascript`, and `rhai` payloads are preserved as opaque source-body payloads
  - `native` and `wasm` payloads are preserved as tagged opaque/reference-style payloads
  - parser-layer structural handling currently guarantees:
    - balanced braces
    - single-quoted strings
    - double-quoted strings
    - escaped characters
- Generated-host compile-contract safeguards:
  - the generated regex host path additionally rejects several obvious compile-invalid forms even if the raw grammar shape parsed successfully
  - currently enforced rejections include:
    - unsupported `\i`
    - counted quantifier minimum/maximum inversions such as `{5,4}`
    - counted quantifier bounds above `65535`
    - forbidden character-class escapes such as `[\B]`, `[\R]`, and `[\X]`
    - descending character-class ranges such as `[z-a]`
    - quantified anchors such as `^+`
    - unbounded variable-length lookbehind such as `(?<=a+)b`
    - `\K` inside lookarounds
    - numeric callouts above `255`
    - invalid PCRE2 verb/start-option spellings and quantified non-ACCEPT verbs
    - malformed short Unicode property escapes such as `\pA`
    - empty quoted class regions when they leave no substantive class atom or form an invalid range endpoint
  - malformed named-reference escapes such as bare `\k`, empty `\k{}`, names beginning with digits, and overlong capture names
  - scan-substring references to captures that do not exist in the whole pattern, while PCRE2-compatible forward absolute, named, and positive-relative references remain accepted
- Character-class AST adapter contract:
  - `class_item` variants currently include `class_range`, `class_literal`, `class_escape`, `quoted_class_literal`, `stray_class_end_quote`, and `posix_class`
  - `stray_class_end_quote` is a zero-width PCRE2 scanner marker for orphan `\E`; downstream adapters should not treat it as a literal `E` atom
  - `posix_class` carries standard POSIX class spellings through `posix_name`, including names such as `space`, `blank`, `digit`, `alnum`, and `xdigit`
  - PCRE2's word-boundary compatibility aliases are not general POSIX names; exact `[[:<:]]` and `[[:>:]]` sequences transport through `posix_word_boundary_alias`
  - valid POSIX classes are intentionally not flattened into literal text, because downstream engines need to preserve their range semantics
- The current detailed flavor description and measured operational baseline live in `PGEN_USER_GUIDE.md`.
- Representative accepted examples for the current published flavor include:
  - `ab+`
  - `\pL`
  - `[z\Qa-d]\E]`
  - `^[\Eabc]`
  - `^[a-\Ec]`
  - `(?<=a{1,3})b`
  - `(?<=a(*ACCEPT)b)c`
  - `[[:<:]]red[[:>:]]`
  - `(?<=X(?(DEFINE)(.*))Y).`
  - `(?'ABáC'...)\g{ABáC}`
  - `\o{101}`
  - `\g<1>`
  - `(?1(1))`
  - `(?&callee(+1,<cap>,'alt'))`
  - `(?(VERSION>=10.0)cat|dog)`
  - `(?(VERSION=10)cat|dog)`
  - `(?{lua:return true})`
  - `(?{rhai:let x = 1;})`
  - `(?{native:callback_name})`
  - `(?{wasm:module:function})`
  - `(?R)`
  - `(a)\1`
  - `(?(1)a|b)`
  - `(?<A>foo)-\k{A}`
- The current parser contract does not promise:
  - slash-delimited host literal parsing such as `/pattern/flags` as a dedicated wrapper syntax
  - arbitrary valid Lua, JavaScript, or Rhai source acceptance beyond the structural forms listed above
  - JavaScript comment/template-literal shielding or Lua long-bracket shielding as part of the current published parser contract
  - parser-owned validation of `native` / `wasm` reference payload formats
  - runtime execution semantics for embedded code blocks
  - semantic equivalence with every regex engine on earth
  - a stable typed Rust AST API beyond the JSON schema described above

## Downstream Integration Checklist
1. Depend on the stable host module `pgen::embedding_api`, and on `pgen::families::regex::embed` for the regex convenience calls.
2. Use profile `regex_default`.
3. Check `parser_embedding_api_contract().generated_backends.get("regex") == Some(&true)` at startup or build validation time.
4. Record both:
   - `parser_embedding_api_contract().family_contracts["regex"].parser_release_version`
   - `parser_embedding_api_contract().family_contracts["regex"].integration_contract_version`
   - and copy those exact values into bug reports instead of inferring them from memory or stale docs
5. Use `parse_regex_default_result(...)` for accept/reject + diagnostics flows.
6. Use `parse_regex_default_ast_dump(...)` only if JSON AST transport is genuinely needed.
7. Treat `E_BACKEND_UNAVAILABLE`, `E_PARSE_FAILURE`, and `E_INPUT_TOO_LARGE` as first-class expected error modes.
8. Keep a downstream-owned regex acceptance/rejection corpus and run it alongside PGEN's own gate stack.
9. When reporting a bug, follow the quick path below and the full protocol in `docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md`.
10. Once a real bug is confirmed, expect it to be tracked under the regex family/profile in `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` until the fix is released.

## Issue Reporting Quick Path
- Every actionable regex parser bug report should include:
  - PGEN commit ID or released crate version
  - regex parser release version
  - regex integration contract version
  - parser family/profile:
    - `regex`
    - `regex_default`
  - exact failing input file
  - expected vs actual behavior
  - pretty-printed `parser_embedding_api_contract()` JSON
  - pretty-printed parse outcome JSON
  - pretty-printed AST dump JSON when the parse succeeds but the structure is wrong
- If the downstream project can run a PGEN checkout, also capture parser trace artifacts:

```bash
export PGEN_TRACE_VERBOSITY=debug

cargo run --manifest-path rust/Cargo.toml --features generated_parsers --bin parseability_probe -- \
  --parse regex repro_input.txt \
  --profile regex_default \
  --trace \
  --trace-log-file pgen_trace.log

cargo run --manifest-path rust/Cargo.toml --features generated_parsers --bin parseability_probe -- \
  --parse-dump-ast-pretty regex repro_input.txt pgen_ast_dump.json \
  --profile regex_default \
  --trace \
  --trace-log-file pgen_trace.log
```

- If the downstream project only has the Rust embedding API, capture:
  - `parser_embedding_api_contract()`
  - `parse_regex_default(...)` or `parse_regex_default_result(...)`
  - `parse_regex_default_ast_dump(...)` when AST structure is relevant
- For version fields, copy directly from:
  - `parser_embedding_api_contract().family_contracts["regex"].parser_release_version`
  - `parser_embedding_api_contract().family_contracts["regex"].integration_contract_version`
- For a broader description of what the published regex parser is expected to accept, consult the regex-flavor section in `PGEN_USER_GUIDE.md`.
- Full reporting procedure:
  - `docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md`

## Minimal Rust Example

Compiled and run by the family's tests (`rust/src/families/regex/book_calls.rs`), which hold this block to the code
they run.

```rust
use pgen::embedding_api::parser_embedding_api_contract;
use pgen::families::regex::embed::parse_regex_default_result;

/// Once, at startup or in a build check: is the regex parser in this binary, and which release is it?
fn regex_parser_identity() -> Result<(String, String), String> {
    let contract = parser_embedding_api_contract();
    // a family that is not compiled in has no entry in either map
    if contract.generated_backends.get("regex") != Some(&true) {
        return Err("PGEN was built without the generated regex parser".to_string());
    }
    let regex = contract
        .family_contracts
        .get("regex")
        .ok_or("the regex family publishes no contract")?;
    Ok((
        regex.parser_release_version.clone(),
        regex.integration_contract_version.clone(),
    ))
}

/// A refusal carries a stable `code` and, where the parser knows it, the place in the pattern.
fn accepts(pattern: &str) -> bool {
    match parse_regex_default_result(pattern) {
        Ok(()) => true,
        Err(diagnostic) => {
            eprintln!(
                "{} at {:?}: {}",
                diagnostic.code, diagnostic.location, diagnostic.message
            );
            false
        }
    }
}
```

## Validation / Release Gates
- Public host API stability:
  - `make -C rust embedding_api_gate`
  - `make -C rust regex_parser_integration_contract_gate`
- Embedded code-block structural contract:
  - `make -C rust regex_embedded_code_block_contract_gate`
- External corpus hardening:
  - `make -C rust regex_pcre2_textsafe_corpus_gate`
  - `make -C rust regex_pcre2_compile_oracle_gate`
- Family proof/closure:
  - `make -C rust regex_parser_family_status_gate`
  - `make -C rust regex_parser_family_status_contract_gate`
  - `make -C rust regex_combined_telemetry_contract_gate`

## What This Does Not Promise
- It does not promise stable internal generated parser types.
- It does not promise runtime execution semantics for embedded code blocks such as `(?{...})`.
- It does not promise arbitrary valid Lua/JavaScript/Rhai payload acceptance beyond the explicitly published structural forms.
- It does not promise parser-owned validation of `native` / `wasm` reference payload formats.
- It does not promise every regex dialect already supported elsewhere in the ecosystem.
- It does not promise that downstream consumers can ignore parser release versioning when depending on AST details.
