# Agreement with PCRE2: the Grammar Alone Decides

> **Consumer takeaway up front.** `accepted = what the grammar accepts`, under both profiles, since regex release `1.1.121`.
> Every refusal carries the same error code, `E_PARSE_FAILURE`. Match on the code, never on the message.

## What decides

The regex parser is generated from `grammars/regex.ebnf`, and nothing else judges a pattern. `pcre2`, the default profile, refuses
what PCRE2 refuses. `relaxed` keeps texts that older releases accepted and constructs of other dialects.

**Until release `1.1.120` a second layer stood behind the parser.** After the parse, a checker written in Rust
(`regex_compile_validation.rs`, the *compile-contract validator*) read the pattern's bytes again and refused what PCRE2 refuses and
the grammar did not yet express. A rule outside the grammar is invisible to everything that is derived from the grammar: the sample
generator wrote patterns that the parser then refused. So each check moved into the grammar, one release at a time. Release `1.1.119`
took the last one of the default profile. Release `1.1.121` removed the file.

**What its removal changes: three forms, under `relaxed` alone.** (Ledger `REGEX-0173`.) They are accepted now:

| Form | Example | Why `relaxed` takes it |
| --- | --- | --- |
| A scan-substring list that names by number a group that does not exist | `(a)(*scs:(2)a)`, `(*scs:(+0)a)`, `(*scs:(-2)a)` | `relaxed` accepts such a number everywhere else: `(?9)`, `\g{9}`, `(?(9)a\|b)` |
| A braced hex or octal escape in a class whose value does not fit 32 bits | `[\x{100000000}]`, `[\o{40000000000}]` | `relaxed` accepts the same escape outside a class |
| A bare `\o` at the end of a class range | `[a-\o]`, `[\o-z]` | `\o` is the letter `o` under `relaxed`, in a class and outside |

All three stood in the Rust file or in the engine, and no line of the grammar said why `relaxed` refused them there and accepted them elsewhere. Under
the default profile they are refused, as PCRE2 refuses them. No verdict and no tree of the default profile moves.

A gate (`scripts/check_ebnf_source_of_truth.sh`, in the pre-commit hook and in CI) refuses a new checker of this kind for any parser.

## The current conformance snapshot

The oracle gate (`regex_pcre2_compile_oracle_gate`, `pcre2test` 10.47) executes a frozen
2309-cell corpus: the patterns of PCRE2's own `testdata/testinput2`, each with PCRE2's compile
verdict on the pattern text **under PCRE2's default options**, the syntax the default profile
reads. The gate asserts the case counts exactly, holds the match/mismatch split to the measured
values (a gain passes, a loss stops it), and holds every mismatch by case against a tracked
table. The real tuple (cells / oracle **matches** / **false-accepts** / **false-rejects**;
mismatches = false-accepts + false-rejects) has evolved `2189/1858/285/46` → `2189/1867/274/48` →
`2189/1871/270/48` → `2189/1879/262/48` → `2256/2053/153/50` → `2309/2143/162/4` →
`2309/2147/161/1` → `2309/2170/139/0` → `2309/2173/136/0` → `2309/2196/113/0` → `2309/2217/92/0` → `2309/2254/55/0` (release `1.1.114`, 2026-12-02) → `2309/2253/56/0` (release `1.1.117`, 2026-12-14: one cell opened, line 4615, a relative call of a group that does not exist, which earlier releases refused for a wrong reason) → `2309/2277/32/0` (release `1.1.118`, 2026-12-15: 24 cells closed, a reference by number to a group that does not exist) → `2309/2285/24/0` (release `1.1.119`, 2026-12-15: 8 cells closed, the number of a group as PCRE2 counts it, and the scope of the option `J`) → **`2309/2308/1/0`** (current since release `1.1.121`, 2026-12-17: 23 cells closed, 18 of them lookbehinds whose length is measured over the finished tree; the one left is an embedded code block, a feature of this grammar).

The steps to `2256/…` and to `2309/2143/…` changed the oracle, not the parser (`REGEX-PCRE2-FIDELITY`
`ROUTED-IN-5`); one build of release `1.1.107` reads those three tuples, each on its oracle. The
last seven steps are the parser's: release `1.1.108` closed four cells (a POSIX token's boundary, `[:x:]`
where a class would open, the invisible items of a condition), release `1.1.109` closed 23 (the
extended class `(?[…])` read as PCRE2's expression, and a nested class that begins with `]`), and release
`1.1.110` closed 3 (that class nests no deeper than PCRE2's 15 levels), release `1.1.111` closed 23 (the syntax
of a group number, a name in a condition, and `\g` as no escape of its own), release `1.1.112` closed 21 (the escapes
PCRE2 refuses and a `-` after `(?^`), and release `1.1.114` closed 37 (two groups of one name).

### All thirty of PCRE2's test inputs

Since 2026-12-17 the same gate also asks every pattern of PCRE2's thirty test inputs (`REGEX-PCRE2-FIDELITY` `ROUTED-IN-6`): 9,339 patterns, of which 9,310
are UTF-8 text and are cells. The text is asked alone, and PCRE2 gives two verdicts on it, without UTF and with UTF. The parser reads no mode, so one
compile is enough to oblige it:

| What PCRE2's 8-bit library says | Cells | The parser has to | Release `1.1.121` |
|---|---|---|---|
| both modes compile the text | 7,858 | accept it | accepts all |
| one mode compiles it, the other refuses | 662 | accept it | accepts all |
| both refuse it | 790 | refuse it, or have a row in the table | refuses 723, 67 rows |

Of the 67 rows, 66 compile in PCRE2's 16-bit or 32-bit library, asked of each, and one is the embedded code block, a feature of this grammar. Two
examples: `\x{110000}` is above Unicode's last code point and is a value of the 32-bit library; `(*UTF16)a` is a start item of the 16-bit library.
There is no table for the other direction: the first text that a mode compiles and the parser refuses stops the gate. `relaxed` refuses nothing that the
default profile accepts and accepts 237 more.

This is the check that found a fault of `1.1.121` before its release: `[\x{100}-\x{400}…\p{bidiLRI}]` in `testinput5`, a bidirectional class written as
one word, which the candidate refused.

Run it: `make -C rust regex_pcre2_compile_oracle_gate` prints one line per input in its log `thirty_inputs_by_case` and the total
`REGEX-THIRTY-INPUTS: OK …`.

### Patterns that nobody wrote

PCRE2's inputs show what PCRE2's authors thought of. `regex_corpus_bundle/scripts/pcre2_random_patterns.py` makes the others: it edits a pattern of the thirty inputs at random (a token
deleted, doubled, swapped, two patterns joined), or puts one to seven pieces of the syntax side by side. The same seed gives the same texts. Each text is asked of PCRE2 without UTF and
with UTF; where the 8-bit library and the parser differ, the 16-bit and 32-bit libraries are asked too.

```text
$ python3 regex_corpus_bundle/scripts/pcre2_random_patterns.py compare --kind short --seed 101 --count 100000 \
    --probe rust/target/debug/regex_corpus_probe --pcre2test PATH_TO_10.47 --wide PATH_TO_10.50
REGEX-RANDOM-PATTERNS: OK kind=short seed=101 texts=100000 compiles=23329 agrees=100000 bytes=0 wide=0 code=0 size=0 no_digit=0 no_verdict=0 faults=0
```

The last line is the answer: `OK` with no fault, `FAIL` with the number of faults, the shortest printed above it. Five kinds of difference are decided and counted beside the faults:
a text only the byte reading of the 8-bit library compiles, a text another width compiles, the embedded code block, a pattern whose compiled code is too large for every library (error 120, a limit of
how the library was built), and `\N{U+ }`, a code point with no digit, which PCRE2 compiles by mistake.

It found seven faults before the release of `1.1.121` that none of PCRE2's 9,339 patterns shows, among them `[[:digit:]-\d]`, which the parser had refused up to `1.1.116` and accepted
since `1.1.117` (ledger `REGEX-0175` to `REGEX-0181`).

**`--kind narrow` puts the pieces of one construct side by side**, sixteen constructs in turn: character classes, extended classes, quotes, groups, lookbehinds, verbs, quantifiers, code
points, properties, option settings, callouts, names, conditions, lists of captures. A wide alphabet rarely writes three pieces of one construct in a row, and that is where the rules of a
construct meet. 800,000 texts of the two other kinds passed over `[^-z-a]`, which was read a second time with the `^` as a member; 20,000 of the narrow kind showed it, and two more
(ledger `REGEX-0184` to `REGEX-0186`). `--kind paired` adds the pieces of a second construct, and showed a comment in front of a condition's assertion, `(?(?#c)(?=a)b)`, refused (`REGEX-0187`).
The last run before the release, 1,600,000 texts, showed one more: a group name with a letter outside ASCII needs UTF mode, where `\x{110000}` is an error, so `(?<nä>\x{110000})` compiles nowhere (a third form of `REGEX-0181`). No gate runs it, because it needs two installed programs; it is run before each release of this parser.

### Is the tree right? PCRE2's compiled code answers

The checks above ask for a verdict, and a tree can be wrong while the verdict is right. `regex_corpus_bundle/scripts/pcre2_tree_round_trip.py` asks about the tree. It writes the tree back as
a pattern that leaves nothing to a reader: each literal as a code point, each quantifier as `{m,n}`, no quote, no comment, no ignored white space. PCRE2 compiles the text and that pattern, and
`pcre2test` prints the code of both. If the tree says what the text says, the code is the same.

| Text | Written from its tree | PCRE2's code |
|---|---|---|
| `(?x) a \Qb c\E # note` | `(?x)ab\x{20}c` | the same: the tree is right |
| `[]a\-z]{2}` | `[]a\x{2d}z]{2,2}` | the same |
| `\Q.\E+` in release `1.1.120` | `.{1,}` | **other code**: "any character" for a full stop |

The last row is the ledger's `REGEX-0183`: every release measured, `1.1.113` to `1.1.120`, returned the tree of `.+` there, and no verdict could show it. Release `1.1.121` returns the tree of `\.+`.

```text
$ python3 regex_corpus_bundle/scripts/pcre2_tree_round_trip.py compare --kind inputs \
    --probe rust/target/debug/parseability_probe --pcre2test PATH_TO_10.47 --wide PATH_TO_10.50
REGEX-TREE-ROUND-TRIP: OK kind=inputs profile=pcre2 texts=5395 trees=4780 same=4779 refused=0 kept=0 code=1 large=0 faults=0
```

`trees` is how many of the texts the parser accepts. `refused` are texts that only `relaxed` accepts, so PCRE2 has no code for them; `code` is the embedded code block; `large` are patterns too large for PCRE2's 8-bit library; `kept` are the two
escapes that `relaxed` reads as older releases did. What the method cannot see is what PCRE2 does not compile: the spelling of a `kind`, the spans.

> **How this was read before the gate held it.** PCRE2 10.47 ships 30 input files for its own test
> program (`testinput1` to `testinput29` and `testinputheap`) with 46 files of expected output. The 2,309 cells
> above come from `testinput2` alone. On 2026-12-08 RGX asked that the oracle read all 30, case by case, with
> nothing left out silently (task leaf `REGEX-PCRE2-FIDELITY` `ROUTED-IN-6`). A first inventory with the
> oracle's own reader finds 9,336 patterns in the 30 inputs: by the expected outputs 8,656 compile, 632 fail,
> and 48 are lines the test program itself refuses. A first comparison of release `1.1.116` was run on
> 2026-12-08 on the 9,307 patterns that are UTF-8 text, each pattern alone, against the pinned `pcre2test`
> asked twice, with no modifier and with `utf`. The parser's verdict is the verdict of both on 8,506. It
> accepts 662 that one of the two modes refuses: the parser reads no mode, and these are no defects. It
> accepts 137 that both refuse: 55 are the oracle's known rows, 66 compile in PCRE2's 16-bit or 32-bit
> library and are kept by rule, 16 are defects (4 of `REGEX-0129`'s open part, 3 of `REGEX-0151`, 5 of
> `REGEX-0152`, 3 references to a group that does not exist, 1 lookbehind whose length is not judged). It
> refuses 2 that both compile (`REGEX-0150`, and a fourth form of `REGEX-0142`). This is a first reading by
> a scratch tool: no gate holds it, the trees are not compared, and the options a test gives its pattern
> from outside are not asked. An older gate parses a text-safe part of all the
> inputs and reports how many the parser accepts; it holds no PCRE2 verdict and is no measure of conformance.
>
> **Corrected and extended on 2026-12-15.** The first inventory missed three patterns and misread 25 reference
> verdicts. Its reader was written for `testinput2`, and three forms of the other inputs were unknown to it. A
> pattern compiled with the modifier `push` takes no subject line, so another pattern may stand directly under
> it. Four lines that begin with `**` are warnings, after which the test program still compiles. Under the
> POSIX interface a failure is printed `Failed: POSIX code N`. None of the three occurs in `testinput2`, so
> the oracle's 2,309 cells are untouched. Read correctly, the 30 inputs hold 9,339 patterns: 8,660 compile,
> 648 fail, and 31 are lines the test program refuses. A plain search of the 46 expected outputs finds 703
> failure lines, which is the reader's count. The pinned `pcre2test`, run as PCRE2's own test script runs it,
> writes the expected output byte for byte for 22 of the 30 inputs; the 8 others need a 16-bit or 32-bit
> library, the JIT, a build without `\C`, or EBCDIC, and one tests the environment. The comparison was
> repeated on release `1.1.117`, where 9,310 patterns are text: the parser's verdict is the verdict of both
> 8-bit modes on 8,510; it accepts 662 that one mode refuses and 138 that both refuse (the 137 above and one
> row the release added to the oracle's table); it refuses none that both compile. Under a pattern's own
> modifiers and file-level commands, 394 of those patterns have another verdict than the parser's, and each is
> decided by an option the parser does not read or by the file's configuration, or is one of the 138. This is
> still a scratch reading: no gate holds it yet.
>
> **Asked as written, the same day.** A test gives its pattern options from outside the text. Where PCRE2 can
> state such an option at the start of a pattern (`(?i)`, `(?x)`, `(?J)`, `(*UTF)`, `(*UCP)`, a newline
> convention and others), the option was written into the text and the new text asked of PCRE2 and of the
> parser: 4,686 patterns of the thirty inputs. The parser refuses none that PCRE2 compiles. It agrees with
> both 8-bit modes on 4,597, accepts 50 that one mode refuses and 39 that both refuse. Of the 39, 13 compile
> in a 16-bit or 32-bit library, 10 are rows already recorded for their text alone, and 16 are new: they
> opened the entries `REGEX-0161` (*Still open*, below) and `REGEX-0162` (released in `1.1.118`, below). 810 patterns carry an option that
> has no form inside a pattern and are not asked this way.

- **The reader.** The oracle's reader took a pattern only on a line that begins with `/` and
  closes on that line, so it found 2,239 of the file's 2,311 patterns: `pcre2test` also takes
  fourteen other delimiters and lets a pattern run over several lines. It also took any `Failed:`
  line before the next such line for a compile error, where `pcre2test` prints the same word for
  a match-time or a substitution error (a negative code, or `in replacement`): 110 patterns that
  compiled were recorded as refused.
- **The question.** PCRE2's expected output holds each pattern's verdict under the modifiers the
  test gives it, and 1,617 of the patterns carry some: `dupnames`, `alt_extended_class`,
  `allow_empty_class` and others change the syntax PCRE2 reads. Each cell now asks the verdict
  under PCRE2's default options. Where the pattern has no modifier, or reads the same without
  them, that is the expected output's verdict (2,153 cells). Where it does not (156), it is the
  verdict of an *adopted record*: a table written once by a deliberate command, from a `pcre2test`
  that first reproduces the expected output on all 2,311 patterns, and which no gate writes. It is
  the pinned release's own measurement: adopted under a `pcre2test` 10.47 built from the release's
  source; the host's 10.48 gives the same 156 rows. The 2
  patterns that are not UTF-8 are declined and counted.

No false-reject is left: the parser accepts every pattern of the oracle that PCRE2 compiles. The 55
false-accepts are compile errors of PCRE2 that the parser accepts, each with a row in the table:
references and names 36 (29 of them a numbered reference to a group that does not exist, 4 two groups of
one name where the scope of `J` or a group's number decides), lookbehind length 18, other syntax 1. Each is to be refused as PCRE2 refuses it, in released slices; the
`relaxed` profile keeps the old verdict for a consumer that needs time, and the gate holds that:
every cell a release narrowed is listed in a second tracked table and must stay accepted under
`relaxed`, which must also refuse nothing the default profile accepts. The per-release notes
further down this chapter cite the tuple **at their own era**: that is historical accuracy, not
drift; only the value in this section is maintained as current
(`REGEX-PCRE2-FIDELITY.DOCSYNC.1`, 2026-07-17).

## Where the last checks went

The order of a class range and the length of a lookbehind are rules of the grammar since release `1.1.117` (ledgers `REGEX-0137`,
`REGEX-0141`, `REGEX-0142`, `REGEX-0147`, `REGEX-0149`, `REGEX-0156`, and `REGEX-0153` in part). The grammar knows what the checker could
not know: the options in force at each position, the profile, the items of a quote, and the number of each group. The capture list of
a scan-substring group, `(*scs:(+1)a)`, is judged by the grammar since `1.1.119` (`ENGINE-UNIVERSAL-SERVICES.135`, leaf
`REGEX-PCRE2-FIDELITY.4.7.c`).

A text that `relaxed` refuses is read once more as the default profile reads it, so `relaxed` refuses nothing that the default profile
accepts.

**What the checker got wrong until `1.1.118`** (ledger `REGEX-0164`). It counted the parentheses of a branch reset one after the
other, where PCRE2 starts each alternative again. So `(?|(a)(b)|(*scs:(+1)x))` was refused under both profiles, and PCRE2 compiles it:
in the second alternative the next group is number 1. Both profiles accept it since `1.1.119`. And under the option `x` it counted a
parenthesis that stands in a `#` comment (ledger `REGEX-0153`).

> **Everything below this line that speaks of the validator is history.** It describes releases `1.1.95` to `1.1.117` as they were.
> A consumer of `1.1.122` needs *The current conformance snapshot* above and the list of closed and open entries further down.

## The check families as of release `1.1.106`

As of regex release `1.1.106`, the validator dispatches these families (each row is a
`find_*` check in `regex_compile_validation.rs`, and each maps to the
`REGEX-PCRE2-FIDELITY` leaf that will migrate it into the grammar):

| Family (what it rejects) | Example load-bearing inputs | Migration leaf |
|---|---|---|
| Character-class **RANGE** validity — nonliteral endpoints + descending ranges (**nonliteral shorthand/property endpoints — `.4.5.b`; descending literal ranges with a DECODABLE non-whitespace endpoint — `.4.5.c`; POSIX-class endpoints — `.4.5.d`; collating/equivalence bracket-token endpoints — `.4.12` — now ALL grammar-owned**; only quoted/`\u{}`/bare-whitespace-endpoint descending stays validator-owned) | `[\Q..\E-a]`/`[a- ]` (deferred blocked-descending endpoints) | blocked descending |

> **`1.1.95` (REGEX-0105, `.4.5.a`) — a range-validity *correctness fix*, not a migration.** A range whose
> right endpoint began with `[` (or `||`) inside a NORMAL class — `[a-[b]]`, `[x-[:alpha:]]`, `[~-||]`,
> `[\d-[z]]` — was **accepts-invalid**: the validator's `scan_char_class` gated range detection on a guard
> (`dash_starts_alt_extended_class_operator`) meant for the ALTERNATE extended-class syntax `(?[...])`, but
> `scan_char_class` only ever runs on normal classes, so the guard was mis-scoped and skipped the check. The
> guard was removed and the range right-endpoint reader now classifies a `[:..:]`/`[...]`/`[=..=]` bracket
> token NON-LITERAL. The class-range family **stays validator-owned** (the grammar migration is the deferred
> `.4.5.b`/`.4.5.c`); this release just makes the existing check correct. A **separate** newly-found divergence
> — STANDALONE collating `[[.a.]]` / equivalence `[[=a=]]` members (PCRE2 err 113, PGEN accepts) — is tracked
> as `.4.12` and NOT addressed here.
>
> **`1.1.96` (REGEX-0106, `.4.5.a.1`) — a SECOND range-validity *correctness fix*.** The vertical-whitespace
> shorthands `\v` / `\V` were treated as LITERAL range endpoints, so `[\v-x]`, `[\V-x]`, `[a-\v]` were
> **accepts-invalid** (PCRE2 err 150). Root cause, two halves: the validator's `is_nonliteral_class_escape`
> omitted `v` / `V` from the nonliteral set (so they decoded to literal `118` / `86`), and the grammar's
> `class_range_literal_escape_letter_strict` listed `v` / `V` (so they formed a range endpoint, and the
> generator could emit `\v`-ranges). The fix makes `\v` / `\V` byte-identical to their already-correct
> horizontal analogs `\h` / `\H`: dropped from the grammar range-letter set (members via `class_simple_escape`
> untouched; duality-safe) and added to `is_nonliteral_class_escape` (err-150 reject). Members `[\v]` / `[\V]`
> and hex/octal endpoints of the same code point (`[\x0b-\x0c]`) stay valid. The class-range family **stays
> validator-owned** pending `.4.5.b`/`.4.5.c`. Oracle byte-identical (`2189/1867/274/48` — corpus-invisible,
> proven by the direct `pcre2test` sweep + the unit pin).
>
> **`1.1.97` (REGEX-0107, `.4.5.b`) — a behavior-NEUTRAL validator→grammar migration (NOT a correctness
> fix).** The nonliteral-shorthand/property half of the range family is now GRAMMAR-owned: a class range
> whose LEFT or RIGHT endpoint is a shorthand (`\d \D \h \H \s \S \v \V \w \W`) or property (`\p…` / `\P…`)
> escape — `[\d-x]`, `[a-\d]`, `[\p{Lu}-x]`, `[a-\p{Lu}]` — is rejected by a new zero-width negative
> lookahead `!invalid_class_range` on the three class-item positions. The GRAMMAR previously ACCEPTED these
> (splitting `[\d-x]` into members `\d`, `-`, `x`, because `class_atom` excludes the shorthand/property
> escapes) and only THIS validator rejected them; the reject is now encoded in the EBNF. Because the
> validator still ALSO rejects them (this row's check is NOT yet deleted — the deletion waits until the whole
> family is grammar-owned, `.4.5.c` + the `-[`/`\v\V` cases), the released verdict is unchanged; the
> migration is observable only at the grammar layer (the certified interpreter). The literal-dash carve-outs
> (`[a-]`, `[-a]`, `[\d-]`, `[\d\-x]`, `[\da-z]`, `[-\d]`) and valid ranges/members stay ACCEPT. Cert 239→245
> (+3 witnessed `*_core` rules, +3 lookahead-only PROOF rules), oracle byte-identical, duality unchanged.
>
> **`1.1.98` (REGEX-0108, `.4.5.c`) — a behavior-NEUTRAL validator→grammar migration (the descending-literal
> sibling of REGEX-0107).** A class range of two LITERAL endpoints whose left code point exceeds the right —
> `[z-a]`, `[9-0]`, `[\x39-\x30]`, `[\x{100}-a]` (PCRE2 err 108) — is now rejected at the GRAMMAR layer by a
> THIRD `!invalid_class_range` alternative `descending_class_range`, gated by the new `value_compare_codepoint`
> `@predicate` (RULE-SPAN-VALUE-CONSTRAINT.3): it decodes each RAW endpoint spelling (bare non-whitespace
> literal + `\xHH`/`\x{}`/`\NNN`/`\o{}`/`\cX`/named escapes) to its Unicode code point and matches when left >
> right. The braced `[\x{100}-a]` is the code-point discriminator — a textual compare (`\`=92 < `a`=97) would
> wrongly ACCEPT; only decoding (256 > 97) rejects. Endpoints that cannot be reliably decoded stay
> validator-owned: `\Q..\E`/`\u{}` (decode `None`) and a BARE WHITESPACE endpoint (whose raw `$text` reaches
> the predicate EMPTY — a latent pipeline finding recorded in the decisions log), so ascending whitespace
> ranges (`[ -!]`, `[ --]`, `[\t-a]`) keep ACCEPTing. Because the validator still ALSO rejects descending
> ranges (this row's check is NOT yet deleted — the deletion waits for `.4.5.d`), the released verdict is
> unchanged; observable only at the grammar layer. Cert 245→249 (+4 lookahead-only PROOF rules), oracle
> byte-identical `2189/1867/274/48` (an in-slice bare-whitespace over-block regression `48→50` was
> root-caused + fixed before release), duality unchanged.
>
> **`1.1.99` (REGEX-0109, `.4.5.d`) — MOSTLY a behavior-NEUTRAL validator→grammar migration, PLUS a
> PCRE2-convergent correctness fix for one subset (the POSIX-endpoint sibling of REGEX-0107/0108).** A class
> range whose LEFT or RIGHT endpoint is a valid POSIX class (`[:name:]`) — `[[:alpha:]-z]` (POSIX left),
> `[!-[:alpha:]]` (POSIX right, ascending) — is PCRE2 err 150 and is now rejected at the GRAMMAR layer by two
> new `!invalid_class_range` alternatives (`posix_class - class_atom` / `class_atom - posix_class`) that
> reference the EXISTING positively-reachable `posix_class` rule. The GRAMMAR previously ACCEPTED these (reading
> the bracket's `[` as a `class_safe_special` literal `0x5B`). Because `posix_class` is already positively
> entered, NO new rule is added and cert `total` is unchanged (249) — unlike `.4.5.b`/`.4.5.c`. The
> `class_atom`-after-`-` requirement keeps the trailing-dash carve-out valid (`[[:alpha:]-]` and the zero-width
> `[[:alpha:]-\Q\E]` ACCEPT — PCRE2-verified). **This row's check has an accepts-invalid HOLE the migration
> exposed:** `dash_is_trailing_literal` (used by both `scan_char_class` range branches) skips whitespace/`\Q\E`
> zero-width after the dash and returns "trailing literal dash" even when the range's LEFT endpoint is a
> NonLiteral POSIX class — so the validator ACCEPTED `[[:digit:]-   ]` (dash + only whitespace before `]`) where
> PCRE2 rejects err 150. The grammar migration flips that subset **ACCEPT→REJECT** at `--parse`
> (PCRE2-convergent; one contract success sample moved to failure, counts 92/26). For every other posix-endpoint
> case the validator already rejected, so those stay behavior-neutral. When this range-check is eventually
> deleted (once the blocked-descending endpoints land — collating/equivalence is now grammar-owned by `.4.12`),
> the `dash_is_trailing_literal` whitespace-skip hole must be resolved validator-side too, or fully subsumed by
> the grammar (the grammar already handles it correctly). Only VALID-POSIX-name endpoints migrate here; the
> collating (`[.a.]`) / equivalence (`[=a=]`) endpoints are handled by the `.4.12` `class_bracket_token`
> recognizer (below). Cert 249 UNCHANGED, ast_shape 225 UNCHANGED (no new `->` shape), oracle byte-identical
> `2189/1867/274/48` (flip cells corpus-invisible), duality unchanged.
>
> **`1.1.100` (REGEX-0110, `.4.12`) — a genuine accepts-invalid CORRECTION (not a migration): the
> collating/equivalence bracket-tokens.** A POSIX collating-element `[.….]` or equivalence-class `[=…=]`
> bracket-token in a class is PCRE2 err 113 (standalone / member / range-LEFT) or err 150 (range-RIGHT). This
> row's validator NEVER recognised a standalone/member/range collating or equivalence token — and neither did
> the grammar — so the released parser ACCEPTED all of them (`class_literal` reads the token's `[` as a literal
> `0x5B`): a single-source-of-truth DOUBLE hole. `.4.12` adds a lookahead-only `class_bracket_token` recognizer
> (`"[" class_bracket_token_tail`) and blocks the shape at the member position (`!class_bracket_token` on
> `class_member_literal`/`_nocaret`), the class-OPEN position (`!class_bracket_token_tail` on `char_class`'s
> no-caret alternative — the opening `[` itself forms the opener, `[.a.]` err 113), and the range-RIGHT position
> (a `class_atom - class_bracket_token` `invalid_class_range` alternative for an ascending `[!-[.a.]]`). The
> content scan is escape-aware and stops at an unescaped `]` (`[.].]` ACCEPT, `[.\].]` REJECT). Behavior-CHANGING
> at `--parse` (accepts-invalid → PCRE2-convergent reject); corpus-invisible + contract-sample-invisible (counts
> UNCHANGED 92/26). Cert 249→251 (+2 lookahead-only PROOF rules), ast_shape 18/18 (3 inventory entries
> re-baselined `$2`→`$3`; accepted-AST byte-identical), oracle byte-identical `2189/1867/274/48`, duality
> unchanged. This does NOT delete the range-check — the blocked-descending endpoints still keep it wired.
| Scan-substring **NUMERIC** capture inventory — `(*scs:(N))`/`(*scs:(±N))` must reference an available capture; a RELATIVE reference of value zero (`(*scs:(+0))`/`(*scs:(-0))`) is rejected (`.4.7.b`, ledger `REGEX-0113` — PCRE2 err 126; the NAMED half migrated out in `.4.7.a`) | `(*scs:(1)a)`@0-groups, `(*scs:(0)…)`, `()(*scs:(+0)a)` | `.4.7.c` (grammar migration BLOCKED — witnessing wall) |
| **Unbounded quantified lookbehind** — a variable-length lookbehind body must be bounded | `(?<=a+)b`, `(?<=a{2,})b` | `.4.9` |

Already migrated **out** of the validator (now grammar-owned, listed here for the audit
trail): the six PCRE2-unsupported escape letters `\i \F \l \L \u \U` (`.3.1`), verb/
start-option NAME + argument shapes (`.3.2`/`.3.14`), quantified anchors (`.3.13`),
the class-open visibility model (`.3.15`), the counted-quantifier VALUE bound + brace
tokenization (`.3.18`), the numeric-callout range (`.3.16`), bare `\p`/`\P` property
escapes (`.4.1`), POSIX character-class **NAME** validity (`.4.6`), the
**escape-in-class** rejects `\A \B \C \G \K \N`(unbraced)`\R \X \Z \z` (`.4.4`), and
`\k`/group **NAME** validity — the `\k` shape + charset + length ≤ 128 code-points
(`.4.2`; `find_invalid_named_escape_or_group_name` + its 5 exclusive helpers +
`PCRE2_MAX_NAME_SIZE` DELETED), and the counted-quantifier **min > max** order (err 104)
— the first consumer of the general RULE-SPAN `value_compare` `@predicate` primitive, on
the new `counted_quantifier_range` rule (`.4.3`; `find_invalid_counted_quantifier` +
`validate_counted_quantifier_body` DELETED), the collating-element / equivalence-class
bracket-tokens `[.a.]`/`[=a=]` (`.4.12`; a genuine accepts-invalid correction via the
lookahead-only `class_bracket_token` recognizer), and **`\K` inside a lookaround** body
(`.4.10`; `find_invalid_keep_out_escape_in_lookaround` + its 4 exclusive helpers DELETED —
each lookaround opens a `lookaround` scope and the extracted `keep_out` rule carries
`@predicate not_in_scope_kind(lookaround)`, the first consumer of the scope-ancestry
predicate primitive `SCOPE-CONTEXT-PREDICATE.1`; behavior-neutral, the deleted validator
rejected exactly the same set), and the **start-option POSITION** rule — a recognized
`(*UTF)`-class start option is valid only as a contiguous run at the very start of the whole
pattern, never after any construct / in a later alternative / nested (`a(*CR)b`, `(a)(*CRLF)`,
`((*CRLF)a)`, `(*CRLF)a|(*LF)b` all err 160) — migrated PURELY STRUCTURALLY (`.4.8`, grammar
design A″: `find_invalid_verb_construct` + `is_start_option_position` DELETED). Start options
now derive ONLY off the distinguished `entry_concatenation` (the top-level-first-alternative
concatenation off the `entry_alternation` chain); every later alternative and every nested
pattern uses the shared `alternative`/`concatenation`, which have no start-option branch — so a
mis-positioned start option has no derivation and fails to parse, with NO semantic
fact/predicate (zero hot-path cost) and NO generator-side steering (the stimuli generator cannot
emit one either — the duality is closed by construction). Behavior-neutral; byte-identical AST
on every accepted pattern. A related divergence with no validator check at all — the
named-reference *unknown-name* inventory (`\k<zzz>`… @undefined) — is tracked as `.4.11`
(ledger `REGEX-0098`), and the **NAMED scan-substring** reference inventory — a
`(*scs:(<name>))`/`(*scs:('name'))` must reference a capture name defined somewhere in the
pattern (forward references legal) — is now grammar-owned too (`.4.7.a`; the **second consumer**
of the `phase: final` whole-input deferred-obligation primitive after `.4.11`: a
`has_fact(regex_defined_capture_name, $name) phase: final` gate on `scs_capture_name`, reshaped
`-> { name: $1 }` so `$name` resolves; behavior-neutral, the validator's NAMED branch +
`CaptureInventory.names` DELETED). The NUMERIC scan-substring inventory stays validator-owned:
`.4.7.b` (ledger `REGEX-0113`) fixed the one real accepts-invalid in it — a RELATIVE reference of
value zero (`(*scs:(+0))`/`(*scs:(-0))`, PCRE2 err 126) was ACCEPTED (it resolved `+0`→prior_count,
`-0`→prior_count+1) and now REJECTS via a single value guard. The full grammar migration of the
numeric refs is DEFERRED to `.4.7.c` (a WITNESSING WALL: sound scan-substring generation is
absolute-only, so a sign-split regresses `fully_certified` or `spf` — see
`docs/decisions/project_scs_numeric_migration_witnessing_wall.md`; forward `+N` also needs a new
forward/suffix-count primitive).

## Which layer rejected my pattern?

There is one layer. A refusal comes from the grammar, and its `location` is where the parse could go no further, or the place of the
question that was answered no. Until `1.1.120` a message that spoke of a class or of a capture list came from the checker in Rust.

## One reader of a pattern's items (release `1.1.116`)

> **Since release `1.1.117`** this reader serves the capture-list check and the width check alone. It
> steps over a class to its closing bracket and gives no verdict on the class. The paragraphs below
> describe release `1.1.116`, when it also served the class check and the lookbehind check.

The validator judges three things on the pattern's bytes, after the parse: the order of a class
range, the groups a scan-substring list names, the length of a lookbehind. Through release `1.1.115`
each check walked the bytes with its own list of what to step over, and no list was whole (ledger
`REGEX-0138`, `REGEX-0139`, `REGEX-0142`, found on 2026-12-06 and 2026-12-07). Since release
`1.1.116` one reader hands every check the pattern's **items**:

| Item | What it is | What a check does with it |
|---|---|---|
| a byte | a literal, a metacharacter, a parenthesis | reads it as pattern |
| an escape | a backslash with its argument, or `\Q…\E` with its text | steps over it |
| text that is no pattern | a comment `(?#…)`, a verb or a start option with its name, a callout with its string, the assertions `[[:<:]]` and `[[:>:]]` | steps over it: a bracket or a parenthesis in it opens nothing |
| a class | from `[` to its `]`, a class that begins with `]` included | the order of its ranges is judged by the reader, on the way |
| extended-class syntax | the opening `(?[`, an operator, a blank, a grouping parenthesis, the closing `])` | steps over it: a parenthesis here opens no group |

**The profile.** The registry hands the validator the profile the parse ran under, and the validator
reads a class nested in an extended class as that profile's grammar read it. Under the default
profile, as in PCRE2, an unescaped space and tab mean nothing there: `(?[[a- z]])` holds the range
from `a` to `z`. Under `relaxed`, which reads an extended class as the free run of release `1.1.108`,
the blank is a member: `(?[[z - a]])` holds `z`, a range from a space to a space, and `a`, and is
accepted where PCRE2 answers its error 108. `relaxed` refuses nothing the default profile accepts:
when its own reading of a pattern's classes refuses, the pattern is read once more as the default
profile reads it. One reading serves the whole pattern, so `(?[ [a- z] & [z - b] ])` is refused under
both.

What the release accepts, each read through the generated parser and compiled by `pcre2test` 10.47:

| Ledger | Refused through `1.1.115`, accepted now |
|---|---|
| `REGEX-0138` (RGX's `PGEN-RGX-0094`) | a blank after the hyphen of a range in a nested class: `(?[[a- z]])`, and the same with a tab |
| `REGEX-0139` | a bracket or a parenthesis in text that is no pattern, and a class that begins with `]`: `(?#[z-a])b`, `(*MARK:[z-a])b`, `(?C"[z-a]")b`, `(?#[)b`, `[](?<=a*)]b` |
| `REGEX-0142`, in part | in a lookbehind, a possessive mark after a bounded quantifier and a nested lookahead: `(?<=a?+)b`, `(?<=a{1,3}+)b`, `(?<=a(?=b*))c` |

What it refuses, as PCRE2 refuses it:

- a scan-substring list that names a group the pattern does not have, where the old walks counted a
  parenthesis that opens no group: `(?C"(")(*scs:(1)a)`, `[]()](*scs:(1)a)`,
  `(?[ ( [a] ) ])(*scs:(1)a)` (PCRE2's error 115; accepted through `1.1.115`; both profiles);
- a class range out of order whose end is a backslash and a space, in the two places where `1.1.115`
  alone accepted it: after an escaped parenthesis and a question mark, `\(?[a-\ ]` (both profiles),
  and in a nested class with a blank before the hyphen, `(?[[a - \ ]])` (the default profile;
  `relaxed` accepts it by its own reading).

Closed in release `1.1.117` (each stood here as open):

- `REGEX-0142`: in a lookbehind, a quantifier after a nested lookahead (`(?<=(?=.)*a)b`,
  `(?<=(?!.)+a)b`), the sign of a relative call (`(?<=(?+1)a)(b)`, `(?<=\g<+1>a)(b)`), braces that
  hold no quantifier (`(?<=a{,})b`, `(?<=a{x,})b`) and a scan-substring group
  (`(?<=(*scs:(1)a*))(b)`) are read as PCRE2 reads them. A call of a group that does not exist,
  `(?<=(?+2)a)(b)`, is accepted in the relative spelling as it always was in the absolute one, until
  the release that counts group references.
- `REGEX-0153`, first part: under the option `x`, a quantifier character in a `#` comment inside a
  lookbehind, `(?x)(?<=a #*⏎)b` (`⏎` is a newline), and a mark written after a blank,
  `(?x)(?<= a ? + )b`, are read as PCRE2 reads them.
- `REGEX-0154`: a lookbehind with no bound that stands inside a `DEFINE` group inside a lookbehind,
  `(?<=(?(DEFINE)(?<=a*))b)c`, is accepted again under both profiles, as PCRE2 compiles it and as
  releases `1.1.113` to `1.1.115` accepted it. The refusal of `1.1.116`, which this page kept on
  2026-12-08, is withdrawn: the default profile's rule is PCRE2's verdict, and RGX's pin accepts
  these patterns.
- `REGEX-0137`: a range out of order whose end is a blank written bare, `[!- ]`, is refused under
  the default profile (the page on [character classes](rules-char-class.md)).

Closed in release `1.1.118` (each stood here as open):

- `REGEX-0143`: an unbounded quantifier is refused under the default profile in the seven other
  spellings of a lookbehind too, `(*plb:a*)b`, `(*nlb:a+)b`, `(*positive_lookbehind:a*)b`,
  `(*negative_lookbehind:a{2,})b`, `(*naplb:a*)b`, `(*non_atomic_positive_lookbehind:a+)b`,
  `(?<*a*)b`, and in the conditional's assertion, `(?(*plb:a*)b)`. A `DEFINE` group in the length of
  one is skipped, as PCRE2 skips it: `(*plb:(?(DEFINE)(?<=a*))b)c` is accepted. `relaxed` keeps each
  form it accepted.
- `REGEX-0129`: `\x{…}` and `\o{…}` with a value wider than 32 bits are refused under the default
  profile outside a class too.
- `REGEX-0162`: in a pattern whose own text states UTF, with `(*UTF)` or one of its three other
  spellings, `\x{…}` and `\o{…}` are refused above U+10FFFF and in the surrogate range:
  `(*UTF)\x{110000}`, `(*UTF)[\x{d800}]`. Without the option in the text the parser keeps such a
  value on purpose, because a 16-bit or 32-bit library compiles it; a caller that sets UTF mode from
  outside the pattern checks the value itself.

Closed in release `1.1.119` (each stood here as open):

- `REGEX-0163`: a reference by number is judged against the numbers PCRE2 gives. `(?+1)` with no
  group after it, `(?|(a)|(b))\2` and `(?n)(a)\1` are refused under the default profile. One form is
  left, below.
- `REGEX-0153`, second part: `(?x)(*scs:(+1)a) # (x)` is refused under the default profile.
- `REGEX-0125`: a two-digit `\N` after a branch reset or under the option `n` is an octal escape where
  PCRE2 numbers fewer than N groups, under both profiles (a tree that changes; [Atom](rules-atom.md)).
- `REGEX-0164`: a capture list inside a branch reset, `(?|(a)(b)|(*scs:(+1)x))`, is accepted.
- `REGEX-0165`: the option `J` ends with its group and with `(?-J)`.

Closed in release `1.1.121` (each stood here as open):

- `REGEX-0163`, its last form: the recursion test of a group that does not exist, `(?(R1)a)`, is refused
  under the default profile. `R1` is a group's name where the pattern has such a group, before or after it
  (`REGEX-0133`).
- `REGEX-0161`: the longest text of a lookbehind is measured when the parse is done, through every call
  and reference in it. PCRE2 allows a back reference in a lookbehind only when the pattern uses no `(?|`
  anywhere, when a name that it uses belongs to one group alone, and when that group matches a text of
  limited length: `(a)(?<=\1)(?|b)z`, `(?J)(?<A>a)(?<A>b)(?<=\k<A>)z` and `(a+)(?<=\1)z` are refused
  (error 125), and `(a{2,3})(?<=\1)z` is accepted. A lookbehind of variable length reaches back at most 255
  characters and a fixed one 65,535 (errors 200 and 187).

The grammar says this with one directive at its entry rule, `@tree_measure`, which gives the length of each
kind of node; the engine measures. The platform book's page on directives has it with an example.
Since release `1.1.121` there is a second table, the first with one more row, which the start options `(*UTF8)` and
`(*UTF16)` ask: there `\C` has no length (error 136, ledger `REGEX-0182`).

**Release `1.1.117`: two of the three checks left this validator** (decided on 2026-12-08). The
validator reads a pattern's bytes and knows no option. The grammar knows which of `x` and `xx` is in
force at each position, so the length of a lookbehind and the reading of a class are written there.
The validator keeps the capture list of a scan-substring group until the grammar counts groups, and
one refusal of its former class check, the escape wider than 32 bits. One thing changed under
`relaxed` alone: a text `(*name:…)` that `relaxed` reads as a verb of an unknown name is no longer
judged as a pattern, so `(?<=a(*plb:b*))c` and `(*foo:[z-a])b`, refused through `1.1.116`, are
accepted with the verb's tree.

The reference lists are in `docs/tasks/artifacts/regex_pcre2_fidelity/validator_walks/`, seven since
2026-12-08, with the count each release reads as PCRE2 does under each profile.

**What it costs.** The validator alone, the released file against this one in one binary (`rustc -O`, `/usr/bin/time -l`, the lowest of three runs, instructions retired per validation, the default reading): the oracle's patterns that the parser accepts 1,362.0 → 771.3 (-43.4 %); those of them that hold `(?<=` or `(?<!` 1,858.7 → 2,810.6 (+51.2 %); the eight patterns of `regex_validation_microbench` 1,427.3 → 593.5 (-58.4 %); `a` 140 → 96, `[a-z]` 378 → 416, `(?#a)b` 275 → 183, `(?[ [a-z] ])` 823 → 625, `(?<=a)b` 447 → 537, `(?<=(?=a)b)c` 793 → 1,023, `(a)(*scs:(1)b)` 902 → 1,477, `(?<n>a)\k<n>` 781 → 226. Under the `relaxed` reading the oracle's patterns retire 770.6.

## Cross-references

- Platform book — *Quality & Closure Model → THE EBNF IS THE SINGLE SOURCE OF TRUTH* —
  the doctrine that removed the validator.
- [Changelog Index](changelog-index.md) — the per-release record of which check migrated
  when, and the version each migration shipped in.
