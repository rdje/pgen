# docs/contracts/PGEN_VHDL_PARSER_INTEGRATION_CONTRACT.md

## Purpose
Define the current downstream integration contract for PGEN's `vhdl` parser family.

This is the document downstream projects embedding the PGEN VHDL parser should read first.

## Contract Identity
- Contract version:
  - `1.0.10`
- Parser release version:
  - `1.0.12` (`ENGINE-UNIVERSAL-SERVICES.189`, 2026-12-29, ledger `VHDL-0014`, `VHDL-0015`: **`+v` and `exit` give their trees**. An inline
    group's first alternative no longer takes its rule's template, so `+v` gives `sign: [[], "+"]` as `-v` gives `[[], "-"]`;
    `exit` reads IEEE 1076-2019 10.12 in two fields, `loop_label` and `condition`. AST-dump schema `3` → `4`)
  - previously `1.0.11` (`ENGINE-UNIVERSAL-SERVICES.163`, `.164`, `.165`, `.178` and `.179`, 2026-12-18, ledger `VHDL-0013`: **a nested text costs
    memory in line with its depth**, no longer with its square; **a comment in front of `/` is skipped**; **a text nested deeper
    than the parse stack can follow is refused with the diagnostic**, by `--parse` and by `--parse-dump-ast`, and never ends
    the process. AST-dump schema `3` unchanged; no verdict and no tree of the VHDL corpus moves)
  - previously `1.0.10` (`ENGINE-UNIVERSAL-SERVICES.68`, 2026-12-17: **a deeply nested text parses faster**: the check that cost the square of the depth is gone, the memory still costs it (`.163`); and `ENGINE-UNIVERSAL-SERVICES.161`, ledger `VHDL-0010`: **the comments are the standard's** — `//` starts none any more, and a text may end in a `--` comment. No tree moves. See the release's section below.)
  - previously `1.0.9` (`ENGINE-UNIVERSAL-SERVICES.129`, 2026-11-22, ledger `VHDL-0008`: **the separators between lexical elements are the standard's** — `grammars/vhdl.ebnf` declares `@whitespace_characters:` with the space, the no-break space and the five format effectors of IEEE 1076-2019 §15.3 and §15.2, and the layout skipper is written from it; through `1.0.8` a vertical tab, a form feed or a no-break space between two lexical elements was refused. See the release's section below.)
  - previously `1.0.8` (`ENGINE-UNIVERSAL-SERVICES.112` slice 3, 2026-09-28: **the dialect this grammar implements is grammar-declared** — `grammars/vhdl.ebnf` carries `@default_profile: vhdl_1076_2019` and `@profiles: ["vhdl_1076_2019"]` on its entry rule, so the generated parser carries `GRAMMAR_PROFILES` / `DEFAULT_GRAMMAR_PROFILE` and the embedding API derives the profile it has published as `vhdl_1076_2019` since 1.0 instead of typing it. Every parse runs under that profile by default, exactly as before; a request for it resolves to it; a request for any OTHER profile is now refused at the entry rule (before, an unknown requested profile was silently ignored). No rule, no verdict on any input that names no profile, no AST byte moved; AST-dump schema stays `3`.)
  - previously `1.0.7` (`ENGINE-UNIVERSAL-SERVICES.65`, 2026-08-28: engine-level, grammar-agnostic, ledger
    `VHDL-0006` — **the 4096-frame recursion ceiling is replaced by a bound the parse thread's own
    stack supplies.** `4096` survives only as the depth at which the guard first measures its stack
    spend. Measured after the change at a deliberately SMALL 96 MiB reservation — under a third of
    the shipped default — nested parentheses no longer cliff below the measurement harness's own
    16 384-level cap, against **681** before. The bound is provably host-derived rather than merely
    larger: varying the reservation moves the boundary linearly (18.82 levels per MiB, flat to
    0.145 % across 96–256 MiB on the cross-checked SystemVerilog shape, and 0.120 % on a second
    SV shape added by `ENGINE-UNIVERSAL-SERVICES.71` whose 192 MiB point was PREDICTED to ≈2 284
    before the run and measured 2 286), and `PGEN_PARSE_STACK_BYTES`
    lets a host that can afford more depth buy it. Corpus: **0 differences over 13 720 files**;
    AST-dump schema stays `3`. Cost was **quadratic in depth**: release `1.0.10` removed one
    of its two causes (`ENGINE-UNIVERSAL-SERVICES.68`), release `1.0.11` the other, the memory of a nested text (`.163`); ✅ the reservation's DEFAULT is
    no longer a literal — since `.69`(a) (2026-08-31) it is derived from the host, readable with
    `parseability_probe --stack-reservation`, and since `.87`(d) the same day it is derived in
    BOTH directions: `max(96 MiB, physical_memory / 64)`, with no upper clamp. The share is
    chosen so a 16 GiB host derives EXACTLY the historic 256 MiB — the design point — so a
    SMALLER host is no longer handed a stack it cannot afford and a LARGER one is no longer held
    to a 16 GiB machine's depth. ⛔ Both directions are accept-set changes: the boundary is
    linear in the reservation, so **the same file can parse on one host and be refused on
    another**; pin `PGEN_PARSE_STACK_BYTES` across a fleet or in CI if you need one answer. An
    implausible physical-memory reading (outside `[512 MiB, 64 TiB)`) is UNKNOWN and takes the
    fixed 256 MiB reference)
  - `1.0.6` (`ENGINE-UNIVERSAL-SERVICES.66`, 2026-08-28: engine-level, grammar-agnostic — a
    per-quantifier **10 000-iteration cap** (`SAFETY_LIMIT`) is removed. It did not refuse: it
    **stopped iterating**, silently truncating the repetition, so the parse failed at the enclosing
    level as an ordinary *"did not consume full input"* with nothing naming the cause. On VHDL the
    measured carriers were **`when`/`else` conditional-assignment chains and `elsif` ladders**, both
    of which capped at exactly 10 000 arms. The replacement bound is derived from the INPUT rather
    than being a larger constant — every counted iteration must advance the cursor, so a repetition
    cannot have more elements than the input has bytes — which makes it unreachable for any real
    parse while still terminating a pathological zero-width loop. **This is an ACCEPT-SET WIDENING**:
    conforming source that was silently truncated now parses. The VHDL grammar is unchanged; the
    generated parser is regenerated because codegen moved; no AST-shape change, so the AST-dump
    schema stays `3`. The recursion ceiling's own accept boundary is unmoved (nested parens 681/682)
    and the interpreter stays byte-identical to the generated parser
    (`parse_harness_equivalence_gate`, 4/4). **External-corpus effect, measured against a PRE-change
    per-file census: exactly ONE file of 13 720 changes verdict, and it is the defect being fixed** —
    `ghdl/testsuite/gna/issue3002/top_concat_16k.vhdl` (192 384 bytes, **17 407** `&` concatenation
    operators, i.e. 1.7x past the retired cap) goes **fail -> pass**. A real file from GHDL's own
    regression suite that this parser had been rejecting, reported as an ordinary syntax error. ⚠️ Bound: this makes a large machine-generated file
    *legal*, not yet *ingestible* — parse memory measures 2 500×–8 000× the input size and scales
    linearly, tracked as `ENGINE-UNIVERSAL-SERVICES.67`.)
  - history: `1.0.5`; `1.0.4`
- Embedding API contract baseline:
  - tracked under `rust/docs/EMBEDDING_API_CONTRACT.md`
  - `1.3.2` (`ENGINE-UNIVERSAL-SERVICES.43`, 2026-08-21, backward-compatible fix completing `1.3.1`): crossing the 4096-frame recursion ceiling now returns its clean `E_PARSE_FAILURE` in **bounded time**. `1.3.1` guaranteed the host's STACK and left the parse unbounded — measured on this family's shipped parser, 400 nested parens were accepted in 0.09 s and 600 returned no result in 90 s. ⭐ VHDL is where the finding was proven ENGINE-level rather than SystemVerilog-specific: its generated parser was byte-identical across the concurrent SV grammar campaign (`generated_reproducibility_gate` tier 2, 11/11) and showed the identical threshold, so a defect present in an unchanged parser was not introduced by a change to a different one. The ceiling now files its failures under a depth stamp; see the Stack-Robustness Contract in `rust/docs/EMBEDDING_API_CONTRACT.md`. The generated VHDL parser IS regenerated (engine-level codegen change); no accept-set and no AST-shape change.
  - history: `1.3.1` (`SV-CORPUS-GRAD.8c.3`, 2026-07-22, backward-compatible stack-robustness fix): every VHDL embedding parse runs on a dedicated 256 MiB-stack thread, so over-deep recursion returns a clean `E_PARSE_FAILURE` diagnostic (the engine's 4096-frame recursion ceiling) instead of aborting the host process with a stack-overflow SIGABRT. See the Stack-Robustness Contract in `rust/docs/EMBEDDING_API_CONTRACT.md`. No parser release/schema bump — the generated parser artifact is unchanged.
- VHDL AST-dump schema version:
  - `4` (release `1.0.12`, ledger `VHDL-0014`, `VHDL-0015`: `+v`'s `sign` is the token pair, and `exit` gives `{loop_label, condition}`; `condition_or_label` is gone)
  - `3` (unchanged by release `1.0.4` — acceptance widening only; the last shape change is the `1.0.3` AST-Shape Corrections batch)
- Current grammar family label:
  - `vhdl`
- Per-family mdBook:
  - `docs/vhdl_parser_book/` (HTML built locally at `docs/vhdl_parser_book-html/`, a build output that is not in Git)
- Per-family gate:
  - `make -C rust SHELL=/opt/homebrew/bin/bash vhdl_parser_book_gate`

## What release 1.0.12 does not read

<!-- ANCHOR: not-read -->
The grammar of this release is a subset of IEEE 1076-2019, and a smaller one than these documents said until 2026-12-17. Of 203 texts with one ordinary construct each, written from the standard's clauses, it refuses **106** (leaf `CORPUS-GRAD-ALL.2.4`), in `1.0.10` and in `1.0.11` alike, and it accepts 34 of the 161 invalid texts written beside them, in both (measured on the candidate of `1.0.11`, 2026-12-18). `1.0.11` repairs one row of the list, a comment in front of `/`. The next release reads them all.

**Refused, although the standard allows it:**

| Construct | Example | Clause |
| --- | --- | --- |
| integer, real, physical, access, file and protected types; an enumeration of characters; an array with two ranges; a record with its name at the end; an incomplete type | `type t is range 0 to 3;`, `type t is ('0', '1');` | 5 |
| every type, subtype and component declaration in a package **body** | `package body p is type t is (a, b); end;` | 4.8 |
| a resolved subtype, a constraint with `(open)`; a constant without a value; a signal with `bus` or `register` | `subtype t is resolved u;` | 6.3, 6.4.2 |
| declarations of attributes, aliases, files, shared variables, groups, disconnections; attribute specifications | `attribute keep : string;`, `alias a is b;` | 6, 7 |
| a subprogram body that ends with `end;` or `end f;`; an operator as the name of a function; `pure`; `signal` or `variable` in front of a parameter; generics, `parameter`, an instance of a subprogram | `function "+" (a, b : t) return t;` | 4.2 to 4.4 |
| a port without a mode in a component; `signal` in front of a port; a mode view | `component c is port (a : bit); end component;` | 6.5.2, 6.8 |
| generics that are types, subprograms or packages; a package with a generic clause; an instance of a package; a package inside a package | `package p is new work.g;` | 4.7, 4.9, 6.5 |
| declarations and statements in an entity | `entity e is begin assert a; end;` | 3.2.3, 3.2.4 |
| configurations that bind a component, configuration specifications | `for all : c use open;` | 3.4, 7.3 |
| real literals, exponents | `12.0`, `1E6`, `16#F.F#` | 15.5 |
| a quotation mark in a string, the character `'`, extended identifiers, letters outside ASCII | `"a""b"`, `'''`, `\a b\`, `é` | 15.4, 15.6, 15.7 |
| bit strings with a length, or with the bases `UB`, `UO`, `UX`, `SB`, `SO`, `SX` and `D` | `12SX"F-"`, `UX"FF"` | 15.8 |
| the operators `sll`, `srl`, `sla`, `sra`, `rol`, `ror`, `?=` and its relatives, `??`, `abs`; a logical operator with one operand | `a sll 2`, `and data` | 9.2 |
| qualified expressions, allocators, conditional expressions, external names, a range as a choice | `byte'(a)`, `new node`, `(0 to 3 => '1')` | 8.7, 9.3 |
| a label in front of a concurrent assignment or assertion; `postponed`; `transport`, `reject`, `inertial`, `guarded`; selected assignments; a procedure call | `l : y <= a;`, `check(a, b);` | 11.3 to 11.6 |
| an instance of an entity with its architecture, or with the word `component`; a conversion in a port map | `u : entity work.e(rtl) port map (a);` | 11.7 |
| a block with a guard or ports; `for … generate` with `begin`, with declarations or with its name at the end; `if … generate` with `else` or `elsif`; `case … generate` | `end generate g;` | 11.2, 11.8 |
| a label in front of a sequential statement, and so `next l;`; a range in `when`; `case?`; `force`, `release`; conditional and selected assignments of variables; `return when`; a sequential block | `l : v := 1;`, `when 3 to 4 =>` | 10 |

**Accepted, although the standard forbids it:**

| Construct | Example | Clause |
| --- | --- | --- |
| a reserved word as a name; an underline at the end of a name, or two in a row | `signal entity : bit;`, `a_`, `a__b` | 15.4, 15.10 |
| a base outside 2 to 16, white space inside a literal, a misplaced underline | `17#0#`, `16 #F#`, `X"F_"` | 15.5.3, 15.8 |
| logical operators mixed without parentheses | `a and b or c` | 9.1 |
| `others` beside another choice | `(1 \| others => a)` | 9.3.3 |
| a context clause without a unit, a loose `;` | `library ieee;` as a whole file | 13.1 |
| ports in front of generics, a generate statement without a label, a configuration without a block, a signal in a package body | | 3.2, 3.4, 4.8, 11.8 |
| two ranges in one slice; a positional element behind a named one; anything behind `others` | `a(1 to 2, 3 to 4)`, `f(a => 1, 2)` | 6.5.7.1, 8.5, 9.3.3.1, 10.9 |
| a function parameter of mode `out` or `inout` without `impure`; a null waveform in a concurrent assignment | `s <= null after 1 ns;` | 4.2.2.1, 11.6 |

Because a reserved word can be read as a name, a wrong statement can be accepted as another one: `wait (clk);` is read as the call of a procedure named `wait`.
<!-- ANCHOR_END: not-read -->

## Known wrong trees in release 1.0.11 (planned for the next release)

- `VHDL-0014`: `v := +v;` gives `sign: {type: "binop_chain", level: "additive", sign: [[], "+"], lhs:
  "<invalid_sequence_access>", rest: "<invalid_sequence_access>"}`, where `-v` gives `sign: [[], "-"]`.
- `VHDL-0015`: `exit when v > 0;` gives `condition_or_label: {condition_or_label: <the condition>}`, one level too deep; `exit l;` is right.

Both have one cause, in the engine: an inline group's first alternative takes its rule's template
(`ENGINE-UNIVERSAL-SERVICES.189`, measured 2026-12-22 and 2026-12-23).

## Release 1.0.12 / Contract 1.0.10 — ENGINE-UNIVERSAL-SERVICES.189 (2026-12-29): `+v` and `exit` give their trees (ledger `VHDL-0014`, `VHDL-0015`); schema 3 → 4

Every value below is the release's compiled parser's, read against `1.0.11`'s on the same text (2026-12-24).

| Text | Through `1.0.11` | Since `1.0.12` |
| --- | --- | --- |
| `v := +v;` (`VHDL-0014`) | `sign: {type: "binop_chain", level: "additive", sign: [[], "+"], lhs: "<invalid_sequence_access>", rest: "<invalid_sequence_access>"}` | `sign: [[], "+"]`, as `-v` gives `[[], "-"]` |
| `exit when v > 0;` (`VHDL-0015`) | `{condition_or_label: {condition_or_label: <the condition>}}` | `{loop_label: [], condition: <the condition>}` |
| `exit l;` | `{condition_or_label: [[[], "l"], []]}` | `{loop_label: [[], "l"], condition: []}` |
| `exit l when v > 0;` | `{condition_or_label: [[[], "l"], [[[], "when"], <the condition>]]}` | `{loop_label: [[], "l"], condition: <the condition>}` |
| `exit;` | `{condition_or_label: []}` | `{loop_label: [], condition: []}` |

- **Cause.** One engine defect: an inline group's first alternative took its rule's template
  (`ENGINE-UNIVERSAL-SERVICES.189`). The engine repair gives `+v` its tree. `exit` needed the grammar too: with the group
  given its default, `exit when v > 0;` gave `[[[], "when"], <cond>]` under the rule's own `condition_or_label`. The
  statement now reads, as IEEE 1076-2019 10.12 writes it (`[ label : ] exit [ loop_label ] [ when condition ] ;`, `docs/vhdl/2019/md/section-10-sequential-statements.md:1171`), an optional label that is not the
  word `when` and an optional condition, in two fields.
- **What did not change.** Over the VHDL corpus `stimuli/vhdl/subs` and the shape contract, 13,723 texts of which 4,396
  are accepted by both releases, no verdict moves; 39 trees move, 30 by an `exit` and 9 by a unary plus, and no other
  field (2026-12-24). The corpus's characterization (its 13,720 files, `stimuli/run_external_corpus.sh vhdl 60 8 0` on
  the release probe, 2026-12-29) reads 4,393 accepted and 9,327 refused, its results and refusal positions
  byte-identical to `1.0.11`'s.
- **For a consumer:** read `loop_label` and `condition`; `condition_or_label` is gone. A name is still the raw token pair
  (`[[], "l"]`) in this release.

## Maintenance Update 2026-12-16 — an AST dump of a deep input no longer ends the host process (`PGEN-ENGINE-UNIVERSAL-SERVICES-0222`; embedding API `2.4.1`; release/contract/schema versions UNCHANGED)

- **What was wrong (ledger `VHDL-0009`).** A parse runs on a thread of its own and refuses what is too deep for it. Its AST dump did not:
  the tree went back to the calling thread and was copied, written and freed there by recursion. An expression in 400 nested parentheses ended the process on a
  thread of 2 MiB (debug build, read on the tree of 2026-12-16). Without a dump nothing of the kind was found.
- **Now** the dump is encoded where the parse ran. No verdict, tree or dump byte changes, and no call changes its form.
- **For a consumer:** nothing to do. A thread of 2 MiB is enough to ask for a dump; `rust/docs/EMBEDDING_API_CONTRACT.md` states it.

## Release 1.0.11 / Contract 1.0.9 — ENGINE-UNIVERSAL-SERVICES.163, .164, .165, .178 and .179 (2026-12-18): memory in line with the depth, a comment in front of `/`, and a deep text refused, never fatal (ledger `VHDL-0013`)

- **Memory.** A nested expression costs memory in line with its depth, no longer with its square. Peak footprint in MB of
  `constant c : integer := (…(1)…);`, one parse at a time (`ENGINE-UNIVERSAL-SERVICES.163`):

  | Levels | 50 | 100 | 200 | 400 | 800 | 1,600 | 3,200 |
  | --- | --- | --- | --- | --- | --- | --- | --- |
  | `1.0.10` | 8.8 | 12.3 | 24.9 | 73.6 | 238 | 884 | not read |
  | `1.0.11` | 4.8 | 5.1 | 5.7 | 7.3 | 10.0 | 15.7 | 27.0 |

  `1.0.10` took 4.2 s for 10,000 levels and had taken 302 GB after a minute on 40,000. `1.0.11` parses 32,000 levels in 0.06 s
  with 230 MB.
- **Depth.** On the host this was measured on (24 GiB of memory, so a parse stack of 384 MiB:
  `parseability_probe --stack-reservation`), 142,094 nested parentheses are accepted, in 0.27 s and 1.0 GB. A deeper text is
  refused with the diagnostic `The text nests deeper than this parse can follow at position …`, exit code `1`, by `--parse`
  and by `--parse-dump-ast`. A candidate of this release ended the process (exit code `134`) on texts of 151,599 to 156,398
  levels while it built their tree; the release bounds the build by the stack the parse was given (`.178`), and over 230 texts
  of seven families, at and past each family's boundary, none ended the process. These depths were not read on `1.0.10`,
  which had taken 302 GB after a minute on 40,000 levels.
- **The dump entry's diagnostic** (`.179`, ledger `REGEX-0189`). For `x <= (1 +;` in an architecture, `1.0.10` said
  `… at position 24 [furthest_position=62, +38 bytes deeper than surface position]` through `--parse` and only
  `… at position 24` through `--parse-dump-ast` and the embedding API's AST-dump entries. Both now give the first.
- **What a refusal costs.** Above about 159,400 levels the parse refuses in 0.11 s. Between the boundary and that depth the
  parse accepts and the tree's build reaches the end of the stack: the refusal is right but takes 1.8 s
  (`ENGINE-UNIVERSAL-SERVICES.181`, after this release).
- **The comment** (`ENGINE-UNIVERSAL-SERVICES.165`, ledger `VHDL-0013`). Where a rule asked for the token `/`, the parser skipped
  no comment that begins with `/`. A token now takes the bytes where a comment opens only if it reads the comment's whole
  opening; `/` does not read `/*`.

  | Text | `1.0.10` | `1.0.11` |
  | --- | --- | --- |
  | `constant k : integer := 4 /* x */ / 2;` | **refused** | accepted |
  | `constant k : integer := 4 /* x */ + 2;` | accepted | accepted |

- **What did not change.** Over the VHDL corpus `stimuli/vhdl/subs` and the shape contract, 13,723 texts of which 4,396 are
  accepted, no verdict and no tree moves. Of the 203 texts with one construct each and the 161 invalid texts of *What release
  1.0.11 does not read*, every verdict is that of `1.0.10`. AST-dump schema `3`.
- **For a consumer:** nothing to do. The advice of `1.0.10`, to limit the memory of a process that parses untrusted text
  because of nesting, is no longer needed; the depth a host follows is still its stack (`PGEN_PARSE_STACK_BYTES`).

## Release 1.0.10 / Contract 1.0.8 — ENGINE-UNIVERSAL-SERVICES.68 and .161 (2026-12-17): nested text parses faster, and the comments are the standard's (ledger `VHDL-0010`)

- **What changed.** An expression in 3 200 nested parentheses parses in 231 ms; it took 312 ms. At every rule the parser asks whether
  the same rule is already open at the same place, and it read the whole stack of open rules to answer. It now stops at the
  first one that began earlier in the text: no older one can be at the same place.
- **What did not change.** The memory of a parse still grows with the square of the depth, and the time with it: 800 levels take 238 MB, 1 600 take 884 MB, in `1.0.9` and in `1.0.10`.
  Until that is repaired
  (`ENGINE-UNIVERSAL-SERVICES.163`, the engine's next change), limit the memory of a process that parses untrusted text.
- **The comments.** IEEE 1076-2019 §15.9 knows two: `--` to the end of the line, and `/* … */`. Until `1.0.9` the engine skipped `//` to the
  end of the line in every language, and the grammar read a `--` comment only in front of a token. Both are repaired: the
  grammar declares `@comments: [ { open: "--" }, { open: "/*", close: "*/" } ]`, and the parser skips what is declared and nothing else.

  | Text | `1.0.9` | `1.0.10` |
  | --- | --- | --- |
  | `entity e is // x`, then `end entity;` | accepted | **refused** |
  | `entity e is end entity;`, then `-- x` as the last line | refused | **accepted** |
  | `entity e is /* x */ end entity;` | accepted | accepted |

- **What did not change.** No tree and no dump byte of a text that both releases accept; AST-dump schema `3`. Ordinary files cost 1.7 % more: instructions counted over 229 files of the corpus, every 60th. Over the VHDL corpus (13,720 files) 23 files move, all from refused to accepted, and each ends in a `--` comment: 4,393 are accepted and 9,327 refused (4,370 and 9,350 before).
- **The parser's source** is 30 % smaller and its machine code 14.5 %: helper code that a rule does not use is no longer written.
- **For a consumer:** if your VHDL texts carry `//` comments, which no VHDL standard knows, they are refused now; write `--`.
  Nothing else is to do.

## Release 1.0.9 / Contract 1.0.7 — ENGINE-UNIVERSAL-SERVICES.129 (2026-11-22): the separators are the standard's (ledger `VHDL-0008`)

- **The standard.** IEEE 1076-2019 §15.3: "A separator is either a space character (SPACE or NBSP), a format effector, or the end of a
  line." §15.2: "Format effectors are the ISO/IEC (and ASCII) characters called horizontal tabulation, vertical tabulation, carriage
  return, line feed, and form feed."
- **The defect.** Through `1.0.8` the generated layout skipper took a space, a horizontal tab, a line feed and a carriage return, the
  same four for every grammar. `entity e is`, a form feed, `end entity;` was refused, and so was the same text with a vertical tab or a
  no-break space as the separator.
- **The change.** `grammars/vhdl.ebnf` declares `@whitespace_characters: ["space", "no_break_space", "horizontal_tab",
  "vertical_tab", "carriage_return", "line_feed", "form_feed"]`, a grammar-level directive of the engine
  (`docs/book/src/annotation-system.md`). The no-break space is two bytes in UTF-8 and is matched whole. AST-dump schema `3` is
  unchanged: no tree's shape moves.
- **Behaviour.** The accept set widens by the three separators. An em space, which the standard does not name, separates nothing.
- **Verification.** `docs/tasks/artifacts/sv_corpus_grad/a_form_feed_is_white_space/run.sh` (4 of 4 readings of this family); the library test
  `the_declared_white_space_separates_tokens_and_no_other_character_does`; the family's gates on the regenerated parser. The
  generated parser moved by one function, `consume_optional_whitespace` (181 bytes).
- **Over the corpus.** No verdict moves: the external corpus (13,720 files, `stimuli/run_external_corpus.sh vhdl 60 8 0` on the release probe) reads 4,370 accepted and 9,350 refused, the same files as on `1.0.8`. Seven files hold a newly admitted separator (five a no-break space, two a vertical tab; none a form feed); both releases refuse all seven, and one is read further: GHDL `testsuite/gna/issue2233/to_string_real-2.vhdl`, whose no-break space stands between `architecture h of` and `tb is`, was refused there (`furthest_position=269`) and is now refused at a real literal (`furthest_position=452`). The grammar's decimal literal reads digits alone, no fraction and no exponent: a class of the VHDL campaign's worklist (`CORPUS-GRAD-ALL.2`), on `1.0.8` as on `1.0.9`.

## Release 1.0.8 / Contract 1.0.6 — ENGINE-UNIVERSAL-SERVICES.112 slice 3 (2026-09-28): the dialect is grammar-declared (surface-neutral)

- `grammars/vhdl.ebnf`: `@default_profile: vhdl_1076_2019` and `@profiles: ["vhdl_1076_2019"]` on `vhdl_file` — the only gated rule. The generated parser starts on that profile, restores it for `set_grammar_profile(None)`, and carries `GRAMMAR_PROFILES = ["vhdl_1076_2019"]`.
- Behaviour: identical for every caller that requests no profile or `vhdl_1076_2019` (all of today's); a caller requesting a profile the grammar does not declare is refused at the entry rule instead of being silently ignored.
- Why: the embedding API's `vhdl_1076_2019` was a spelling only the API knew; the `ENGINE-NEUTRALITY` doctrine requires the engine to derive a family's dialects from the grammar's own declaration (`ENGINE-UNIVERSAL-SERVICES.112`).
- Verification: the VHDL formal exhaustive closure umbrella, the equivalence and semantic-directive suites and the AST-shape contract on the regenerated parser (the slice-3 record).

## Schema Versioning

The VHDL parser carries two version axes:

1. **Parser release version** (`1.0.12`). Tracks the parser library's release identity. Bumped on every functional change, including bug fixes, perf work, and grammar changes.
2. **AST-dump schema version** (`4`). Tracks the AST output shape. Bumped only when the output shape changes in a way consumers may need to adapt to.

A single parser release can carry the same schema version as the previous release (no shape change) or a bumped schema version (shape changed). The two version numbers move independently.

| Schema version | First parser release | Notable changes |
|---|---|---|
| 4 | 1.0.12 | **`ENGINE-UNIVERSAL-SERVICES.189`, ledger `VHDL-0014`, `VHDL-0015`.** `v := +v;` gives `sign: [[], "+"]` (through `1.0.11` a `binop_chain` object holding `<invalid_sequence_access>`), and an `exit` statement `{loop_label, condition}`, each `[]` when absent (through `1.0.11` `{condition_or_label}`, whose value took four shapes). |
| 3 | 1.0.3 | **POST-SV-AUDIT Category-A batch (breaking, not a parser bug).** 17 static-conclusive Category-A raw-envelope list-shape corrections in `grammars/vhdl.ebnf` from the POST-SV-AUDIT.2.3 static classification (`docs/POST_SV_AUDIT_LEDGER.md`, `PGEN-POST-SV-AUDIT-0004`). 14 bare-list rules — `library_clause`, `use_clause`, `selected_name`, `identifier_list`, `generic_interface_list`, `port_interface_list`, `parameter_list`, `enumeration_type_definition`, `index_constraint`, `association_list`, `sensitivity_list`, `actual_parameter_part`, `choices`, `aggregate_choice_list` — no longer expose the raw `{first, rest}` envelope (`rest` was the raw `[[sep, item], …]` single-token-separator iteration a consumer had to walk past); each is corrected to the canonical extraction-spread `[$F, $R::2*]` and now emits a **top-level clean flat array** (`return_object` → `return_array`). The `target` aggregate branch (`{kind: "aggregate", first, rest}` → `{kind: "aggregate", items: [$2, $3::2*]}`) and both `aggregate` branches (`named_first` / `positional_first` — only the trailing iteration `rest` cleaned to `rest: [$5::2*]`, the meaningful `first_choices` / `first_value` / `second` fields kept) stay `return_object` with a new `normalized_text`. All separators are single tokens (comma / semi / dot / bar); **no** inline-alternation, **no** `<invalid_sequence_access>` corruption — this is a clean Category-A shape improvement and is **not** logged in `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` (that ledger is reserved for the `<invalid_sequence_access>` corruption/crash class). Annotation count **256** (UNCHANGED — the bare-list rules flip `return_object` → `return_array`; the `target`-aggregate + `aggregate` ones stay `return_object` with a new `normalized_text`; no count delta). **112** distinct rules (UNCHANGED). Same accept set (no grammar acceptance change — purely the annotation form). Schema bumped `2 → 3` because the 17 rule shapes changed in a consumer-visible way. Gate-locked. |
| 2 | 1.0.2 | **VHDL-0001 correctness fix (breaking).** The `additive` (`simple_expression`) and `multiplicative` (`term`) `binop_chain` levels no longer emit `"<invalid_sequence_access>"` for multi-operand input. The two iteration-lead inline operator alternations — `(plus \| minus \| ampersand)` in `simple_expression` and `(star \| slash \| kw_mod \| kw_rem)` in `term` — that were the lead element of a `( … term )* ` / `( … factor )* ` iteration (and corrupted the positional model so the bare `rest: $N` mis-recursed) are lifted into **named** rules `adding_operator := plus -> {kind: "plus"} \| minus -> {kind: "minus"} \| ampersand -> {kind: "concat"}` and `multiplying_operator := star -> {kind: "mul"} \| slash -> {kind: "div"} \| kw_mod -> {kind: "mod"} \| kw_rem -> {kind: "rem"}`, matching vhdl's own `logical_operator` / `relational_operator` `{kind: …}` idiom. The `simple_expression` / `term` `binop_chain` annotations are **unchanged** (`{type: "binop_chain", level, sign, lhs, rest}` / `{type: "binop_chain", level, lhs, rest}`); only the inline group became a named rule, so each level's `rest` is now a clean `[ <op-envelope>, <operand> ]` array where the **op-envelope is the typed `{kind: …}` object** (uniform with the `logical` / `relational` levels — vhdl's op-envelope is the `{kind}` object, not a raw token array). The leading `(plus \| minus)?` sign in `simple_expression` is **not** an iteration lead and was empirically unaffected — left as-is. Annotation count `249 → 256` (the 3 new `adding_operator` + 4 new `multiplying_operator` `return_object` branches); distinct rules `110 → 112` (the new `adding_operator` / `multiplying_operator`). All annotations remain `return_object`. Same accept set (no grammar acceptance change — purely the two alternation lifts + their 7 branch annotations). Gate-locked. |
| 1.0.0 | 1.0.1 | **VHDL-Slice-1** — initial 249-annotation baseline (110 distinct rules). Design units, declarations, types, statements, expressions (binop_chain shape across the 5-level operator hierarchy), and literals all typed. **NOTE:** the `additive` (`simple_expression`) and `multiplicative` (`term`) `binop_chain` `rest` shapes in this baseline were defective (`VHDL-0001`, the inline-alternation-`$N` `"<invalid_sequence_access>"` malformation on multi-operand input) — see schema `2` for the correction. |
| 0.1.0 | 1.0.0 | Foundation baseline. Grammar (`grammars/vhdl.ebnf`) un-annotated except for `vhdl_file -> {type, design_units}` root. AST dump is the recursive-envelope shape across all rules. |

Bump-trigger guidance:

- A new return annotation lands on a previously-unannotated rule → schema bump.
- An existing return annotation is restructured → schema bump.
- A grammar rule changes shape in a way that's user-visible → schema bump.
- Pure performance optimizations producing the same AST → NO bump.
- Internal codegen reorganization that doesn't reach the output → NO bump.

## Resolved Defects — `VHDL-0002` (fixed in release 1.0.4, schema stays 3)

- **`VHDL-0002` — based literals were rejected on every input
  (`Released`, fixed in parser release `1.0.4` / schema `3` unchanged).**
  *Historical (releases `1.0.0` through `1.0.3`):* the parser rejected **every**
  VHDL based literal — `2#1010#`, `16#FF#`, and all other `base#value#` forms —
  with `Parser did not consume full input`, even though `grammars/vhdl.ebnf`
  models them (`based_literal := unsigned_number hash based_value hash`).
  Root cause: the generated parser's internal layout skipper
  (`consume_layout_for_regex`) hard-coded `#`-to-end-of-line comment skipping
  (an EBNF meta-grammar convention that does not exist in VHDL), so the
  `hash := trivia /#/` token's own `#` was consumed as a "comment" before the
  regex could match it. The skipper's string-terminal counterpart already
  guarded against swallowing comment-introducer tokens; the regex side lacked
  the symmetric guard. Fixed engine-side (parser-agnostic): the skipper's
  comment arms now stand down when the active token's own pattern matches at
  the comment introducer. **Acceptance widening only** — every previously
  accepted input parses byte-identically; based literals now additionally
  parse, surfacing as `{"kind": "based", "body": {"base": …, "value": …}}`
  inside `literal` (a shape declared since schema `1`, reachable for the first
  time), so the schema stays `3`. Repro:
  `printf 'architecture a of e is signal i:t:=2#1010#;begin end;' | parseability_probe --parse vhdl /dev/stdin`
  (rejected at ≤ `1.0.3`, parses at `1.0.4`). Locked by
  `vhdl_based_literal_hash_token_is_not_swallowed_as_comment`
  (`rust/src/ast_shape_contract.rs`). Ledger row: `VHDL-0002` in
  `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`.

## Resolved Defects — `VHDL-0001` (fixed in release 1.0.2, schema 2)

- **`VHDL-0001` — `simple_expression` / `term` `binop_chain.rest`
  `<invalid_sequence_access>`
  (`Released`, fixed in parser release `1.0.2` / schema `2`).**
  *Historical (release `1.0.1`, schema `1`):* for any multi-operand
  additive (`simple_expression`) or multiplicative (`term`) expression,
  the `binop_chain` `rest` array surfaced the literal sentinel string
  `"<invalid_sequence_access>"` (three of them at the `additive` level)
  plus malformed nested `binop_chain` objects instead of the clean
  `(op, operand)` iteration. Root cause:
  `simple_expression := (plus | minus)? term (adding_operator term)*`
  and `term := factor (multiplying_operator factor)*` previously bound
  the bare positional `rest: $N` to an **inline alternation group**
  (`(plus | minus | ampersand)` / `(star | slash | kw_mod | kw_rem)`) as
  the lead element of the `( … )*` iteration — the same emit-time defect
  class fixed for `rtl_const_expr` in RTL-CE-Slice-2, for
  `systemverilog_preprocessor` as `SVPP-0001`, and for `rtl_frontend` as
  `RTL-FE-0001`. **This is the final grammar in the systemic
  inline-alternation-`$N` class — the class is now fully resolved across
  `rtl_const_expr` / `systemverilog_preprocessor` / `rtl_frontend` /
  `vhdl`.** The single-operand surface (empty `rest`), the leading
  `(plus | minus)?` `sign` (not an iteration lead), and the
  `logical` / `relational` / `power` levels were unaffected. **Fix
  (proven RTL-CE-Slice-2 / `systemverilog.ebnf` op-chain idiom, matching
  vhdl's own `logical_operator` / `relational_operator` convention):**
  the two inline operator alternations are lifted into **named** rules
  `adding_operator := plus -> {kind: "plus"} | minus -> {kind: "minus"}
  | ampersand -> {kind: "concat"}` and `multiplying_operator := star ->
  {kind: "mul"} | slash -> {kind: "div"} | kw_mod -> {kind: "mod"} |
  kw_rem -> {kind: "rem"}`; the `simple_expression` / `term`
  `binop_chain` annotations are unchanged (only `$N` now binds the clean
  named rule). The parser is regenerated and the corrected shape is
  machine-locked. For input
  `entity e is end;\narchitecture a of e is begin x <= b + c; end;\n`
  the fixed `additive`-level `binop_chain.rest` is the clean array
  `[ [ {"kind": "plus"}, {"type": "binop_chain", "level":
  "multiplicative", "lhs": <c>, "rest": []} ] ]` — one
  `[op-envelope, operand]` entry per operator where the op-envelope is
  the typed `{kind: "plus"|"minus"|"concat"}` (additive) /
  `{kind: "mul"|"div"|"mod"|"rem"}` (multiplicative) object, `[]` when
  no operator, with **no** `<invalid_sequence_access>` anywhere.
  Consumers read the operator directly from the typed `{kind}`
  op-envelope (uniform with the `logical` / `relational` levels). The
  honest pre-fix history is kept in the
  [Schema Versioning](#schema-versioning) table (schema `1.0.0` row) and
  the binary-addition worked example's schema-`2` transition note;
  tracked (status `Released`) in
  `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` (`VHDL-0001`).
  Documented in
  [the binary-addition worked example](../vhdl_parser_book/src/examples-binary-addition.md).

## AST-Shape Corrections — 1.0.3 (POST-SV-AUDIT) — 17 Category-A raw-envelope list rules → clean lists; schema 2 → 3

Landed 2026-05-17. The POST-SV-AUDIT static classification pass
(`docs/POST_SV_AUDIT_LEDGER.md`, leaf POST-SV-AUDIT.2.3, tracked
`PGEN-POST-SV-AUDIT-0004`) found **17 static-conclusive Category-A
raw-envelope misuses** in `grammars/vhdl.ebnf`. They are corrected, the
parser is regenerated, and the manifest inventory is re-locked.

All 17 are a **clean AST-shape improvement** — every separator is a
single token (comma / semi / dot / bar), there is **no** inline
alternation, and **no** rule emitted `<invalid_sequence_access>`. They
are therefore **not** logged in
`docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` (that ledger is
reserved for the `<invalid_sequence_access>` corruption/crash class —
`VHDL-0001`, the systemic inline-alternation-`$N` defect, lives there;
this Category-A batch carries **no bug-ledger row**). This is distinct
from `VHDL-0001`: that was a released-parser bug (the inline-alternation
corruption that emitted `<invalid_sequence_access>` in
`simple_expression` / `term` `binop_chain.rest`); these 17 are deliberate
audit-driven shape corrections, so they carry a schema bump only.

### The 17 Category-A list rules (raw `{first, rest}` → extraction-spread)

Each rule was a static-conclusive Category-A
pure-single-token-separator list rendered as the raw recursive-envelope
`{first, rest}` (resp. `{…, first, rest}`) — `rest` surfaced the raw
`[[sep, item], …]` separator envelope, forcing every consumer to index
past the separator on each iteration. The fix is the canonical
extraction-spread idiom (drop the semantically-irrelevant separator;
emit a clean flat list). The 14 bare-list rules now emit a **top-level
array** (`return_object` → `return_array`); the `target` aggregate
branch and the two `aggregate` branches keep their meaningful
discriminator/value fields and only the trailing iteration list pair
changed (they stay `return_object` with a new `normalized_text`).
`≤ 1.0.2` (schema `≤ 2`) shapes are kept as labeled history.

| Rule (`grammars/vhdl.ebnf`) | `≤ 1.0.2` / schema `≤ 2` shape (history) | `1.0.3` / schema `3` shape | Annotation form |
|---|---|---|---|
| `library_clause` | `{first: $2, rest: $3}` | `[$2, $3::2*]` | `return_object` → `return_array` (top-level identifier array; sep `comma`) |
| `use_clause` | `{first: $2, rest: $3}` | `[$2, $3::2*]` | `return_object` → `return_array` (top-level `selected_name` array; sep `comma`) |
| `selected_name` | `{first: $1, rest: $2}` | `[$1, $2::2*]` | `return_object` → `return_array` (top-level name-segment array; sep `dot`) |
| `identifier_list` | `{first: $1, rest: $2}` | `[$1, $2::2*]` | `return_object` → `return_array` (top-level identifier array; sep `comma`) |
| `generic_interface_list` | `{first: $1, rest: $2}` | `[$1, $2::2*]` | `return_object` → `return_array` (top-level element array; sep `semi`) |
| `port_interface_list` | `{first: $1, rest: $2}` | `[$1, $2::2*]` | `return_object` → `return_array` (top-level element array; sep `semi`) |
| `parameter_list` | `{first: $2, rest: $3}` | `[$2, $3::2*]` | `return_object` → `return_array` (top-level element array; sep `semi`) |
| `enumeration_type_definition` | `{first: $2, rest: $3}` | `[$2, $3::2*]` | `return_object` → `return_array` (top-level identifier array; sep `comma`) |
| `index_constraint` | `{first: $2, rest: $3}` | `[$2, $3::2*]` | `return_object` → `return_array` (top-level `discrete_range` array; sep `comma`) |
| `association_list` | `{first: $2, rest: $3}` | `[$2, $3::2*]` | `return_object` → `return_array` (top-level `association_element` array; sep `comma`) |
| `sensitivity_list` | `{first: $1, rest: $2}` | `[$1, $2::2*]` | `return_object` → `return_array` (top-level name array; sep `comma`) |
| `actual_parameter_part` | `{first: $2, rest: $3}` | `[$2, $3::2*]` | `return_object` → `return_array` (top-level element array; sep `comma`) |
| `choices` | `{first: $1, rest: $2}` | `[$1, $2::2*]` | `return_object` → `return_array` (top-level `choice` array; sep `bar`) |
| `aggregate_choice_list` | `{first: $1, rest: $2}` | `[$1, $2::2*]` | `return_object` → `return_array` (top-level `aggregate_choice` array; sep `bar`) |
| `target` (aggregate branch) | `{kind: "aggregate", first: $2, rest: $3}` | `{kind: "aggregate", items: [$2, $3::2*]}` | stays `return_object`, new `normalized_text` (sep `comma`) |
| `aggregate` (`named_first`) | `{kind: "named_first", first_choices: $2, first_value: $4, rest: $5}` | `{kind: "named_first", first_choices: $2, first_value: $4, rest: [$5::2*]}` | stays `return_object`, new `normalized_text` (only the trailing `rest` iteration cleaned; `first_choices` / `first_value` kept; sep `comma`) |
| `aggregate` (`positional_first`) | `{kind: "positional_first", first_value: $2, second: $4, rest: $5}` | `{kind: "positional_first", first_value: $2, second: $4, rest: [$5::2*]}` | stays `return_object`, new `normalized_text` (only the trailing `rest` iteration cleaned; `first_value` / `second` kept; sep `comma`) |

In every case the `1.0.3` list is a **clean flat array** of the element
type in source order — there is **no** raw `[[sep, item], …]` envelope
and no separator to skip. A consumer written against `≤ 1.0.2` that
walked `.first` + `.rest[][1]` (or, for the 14 bare-list rules, treated
the rule's value as a `{first, rest}` object) must repin to schema `3`
and treat the field (or the rule's whole value, for the 14 bare-list
rules) as a flat element array. The `target` aggregate branch keeps its
`kind` discriminator; the two `aggregate` branches keep their
`first_choices` / `first_value` / `second` meaningful fields and only
the trailing `rest` iteration changed.

### Counts and locking

Annotation count: **256** (UNCHANGED — the 14 bare-list Category-A
rules flip `return_object` → `return_array`; the `target` aggregate
branch and the two `aggregate` branches stay `return_object` with a new
`normalized_text`; there is **no count delta**). **112** distinct rules
(UNCHANGED — no rule added or removed; only annotation form changed).
Same accept set (no grammar acceptance change — purely the 17
annotation-form changes). Schema bumped `2 → 3` because the 17
Category-A rule shapes changed in a consumer-visible way. Gate-locked:
`cargo test --lib --features generated_parsers vhdl_ast_shape_contract`
and
`make -C rust SHELL=/opt/homebrew/bin/bash vhdl_parser_book_gate`.

> **Audit-campaign note:** POST-SV-AUDIT.2.3 follows POST-SV-AUDIT.2.1
> (`systemverilog_preprocessor` `macro_formals`,
> `PGEN-POST-SV-AUDIT-0002`, sv_preprocessor 1.0.3 / schema 3) and
> POST-SV-AUDIT.2.2 (`rtl_frontend` 15 Category-A + `RTL-FE-0002`,
> `PGEN-POST-SV-AUDIT-0003`, rtl_frontend 1.0.3 / schema 3). Unlike
> POST-SV-AUDIT.2.2 — whose `RTL-FE-0002` `event_control_list`
> inline-alternation corruption *was* an `<invalid_sequence_access>`
> defect and *did* get a bug-ledger row — every one of these 17 vhdl
> rules is a pure single-token-separator Category-A correction with no
> corruption, so **no** bug-ledger row is added; the batch is tracked
> via `docs/POST_SV_AUDIT_LEDGER.md`, this section, and the schema-`3`
> Schema-Versioning row only.

## Release 1.0.2 / Contract 1.0.2 Highlights — VHDL-0001 correctness fix (simple_expression / term binop_chain.rest); schema 1 → 2

Landed 2026-05-17. A worked-example pass surfaced that the `1.0.1`
baseline shipped one systemic return-annotation defect (`VHDL-0001`)
that the (root-keys-only) shape-contract regression lock did not catch.
It is fixed, the parser is regenerated, and the manifest inventory is
tightened to the full 256-entry surface so the corrected shape is now
machine-locked.

- **`simple_expression` / `term` `binop_chain.rest`
  `<invalid_sequence_access>` (VHDL-0001).** For any multi-operand
  additive (`simple_expression`) or multiplicative (`term`) expression,
  the `binop_chain` `rest` array emitted the literal sentinel
  `"<invalid_sequence_access>"` (3× at the `additive` level) plus
  malformed nested `binop_chain` objects instead of the clean
  `(op, operand)` iteration. Root cause:
  `simple_expression := (plus | minus)? term (adding_operator term)* ->
  {type: "binop_chain", level: "additive", sign: $1, lhs: $2, rest: $3}`
  and `term := factor (multiplying_operator factor)* -> {type:
  "binop_chain", level: "multiplicative", lhs: $1, rest: $2}` bound the
  bare positional `rest` to an **inline alternation group**
  (`(plus | minus | ampersand)` / `(star | slash | kw_mod | kw_rem)`) as
  the lead element of the `( … )*` iteration, which corrupts the
  positional model so the rule's own annotation is mis-recursed. **Fix
  (proven RTL-CE-Slice-2 / `systemverilog.ebnf` op-chain idiom, matching
  vhdl's own `logical_operator` / `relational_operator` `{kind}`
  convention):** the two inline alternations are lifted into **named**
  rules:

  ```ebnf
  adding_operator := plus      -> {kind: "plus"}
                   | minus     -> {kind: "minus"}
                   | ampersand -> {kind: "concat"}
  multiplying_operator := star   -> {kind: "mul"}
                        | slash  -> {kind: "div"}
                        | kw_mod -> {kind: "mod"}
                        | kw_rem -> {kind: "rem"}
  simple_expression := (plus | minus)? term (adding_operator term)*
                    -> {type: "binop_chain", level: "additive",       sign: $1, lhs: $2, rest: $3}
  term              := factor (multiplying_operator factor)*
                    -> {type: "binop_chain", level: "multiplicative", lhs: $1, rest: $2}
  ```

  The `simple_expression` / `term` `binop_chain` annotations and the
  level discriminators are **unchanged** — only the inline groups became
  named rules, so each `rest` now binds the clean named op-rule. The
  leading `(plus | minus)?` `sign` in `simple_expression` is **not** an
  iteration lead, was empirically unaffected, and was deliberately left
  as-is. The fixed shape for input
  `entity e is end;\narchitecture a of e is begin x <= b + c; end;\n`
  has the `additive`-level node
  `{type: "binop_chain", level: "additive", sign: [], lhs: {…
  multiplicative …}, rest: [ [ {"kind": "plus"}, {type:
  "binop_chain", level: "multiplicative", lhs: <c>, rest: []} ] ]}`.
  `rest` is now a clean `[op-envelope, operand]` array where the
  **op-envelope is the typed `{kind: …}` object** (`{kind: "plus"}` /
  `{kind: "minus"}` / `{kind: "concat"}` at the `additive` level;
  `{kind: "mul"}` / `{kind: "div"}` / `{kind: "mod"}` / `{kind: "rem"}`
  at the `multiplicative` level), `[]` for no operator — **no**
  `<invalid_sequence_access>` anywhere. This is uniform with the
  `logical` / `relational` levels (whose `logical_operator` /
  `relational_operator` op-envelope is already the `{kind}` object);
  vhdl's op-envelope convention differs from `rtl_const_expr` /
  `rtl_frontend` (whose op-envelope is the `["", tok]` raw-token array)
  — vhdl's is the typed `{kind}` object at every level. Consumers read
  the operator directly from the `{kind}` op-envelope.

Annotation count: **256** (was 249; +7 = the 3 new `adding_operator`
`return_object` branches `{kind: "plus"}` / `{kind: "minus"}` /
`{kind: "concat"}` plus the 4 new `multiplying_operator` `return_object`
branches `{kind: "mul"}` / `{kind: "div"}` / `{kind: "mod"}` /
`{kind: "rem"}`). **112** distinct rules (was 110; +2 =
`adding_operator` / `multiplying_operator`). All 256 remain
`annotation_type: "return_object"`. Same accept set (no grammar
acceptance change — purely the two alternation lifts + their 7 branch
annotations). Schema bumped `1 → 2` because `simple_expression` /
`term` `binop_chain.rest` changed shape in a consumer-visible way (was
the malformed `<invalid_sequence_access>` sentinel, now the clean
`[{kind}-op-envelope, operand]` iteration). Gate-locked:
`cargo test --lib --features generated_parsers vhdl_ast_shape_contract`
and
`make -C rust SHELL=/opt/homebrew/bin/bash vhdl_parser_book_gate`.

> **Systemic note (class fully resolved):** the
> inline-operator-alternation-`$N` antipattern that caused `VHDL-0001`
> is the same emit-time defect class fixed for `rtl_const_expr` in
> RTL-CE-Slice-2 (`RTL-CE-0001`), for `systemverilog_preprocessor` as
> `SVPP-0001` (fixed in 1.0.2), and for `rtl_frontend` as `RTL-FE-0001`
> (fixed in 1.0.2). `vhdl` was the **final grammar** carrying an
> instance of this class; with this release the systemic
> inline-alternation-`$N` class is now **fully resolved across
> `rtl_const_expr` / `systemverilog_preprocessor` / `rtl_frontend` /
> `vhdl`**. Each family's correction is tracked separately in its own
> contract Highlights + bug-ledger entry
> (`docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`).

## Release 1.0.1 / Contract 1.0.1 Highlights — VHDL-Slice-1: full grammar typed (110+ rules / 249 annotations)

Initial typing campaign covering the entire vhdl.ebnf surface in one batch. The grammar is line-by-line annotated with consumer-facing typed shapes; consumers can dispatch on `kind` / `type` discriminators or address named fields directly. Coverage:

```ebnf
# File root
vhdl_file                       -> {type: "vhdl_file", design_units}

# Dispatch wrappers (10 kinds / 4 / 5 / 12 / 13 / 8 / 9 / 3 / 2 / 5 / 7 / 3 / 2 / 9 / 13 / 2 / 2 / 5 / 2 / 6 / 6 / 6 / ...)
design_unit                     -> {kind, body}    -- 10 kinds
context_item                    -> {kind, body}    -- 4 kinds
entity_declarative_item         -> {kind, body}    -- 5 kinds
architecture_declarative_item   -> {kind, body}    -- 12 kinds
package_declarative_item        -> {kind, body}    -- 13 kinds
package_body_declarative_item   -> {kind, body}    -- 8 kinds
subprogram_declarative_item     -> {kind, body}    -- 9 kinds
process_declarative_item        -> {kind, body}    -- 9 kinds
sequential_statement            -> {kind, body}    -- 13 kinds
concurrent_statement            -> {kind, body}    -- 7 kinds

# Keyword leaves
signal_mode                     -> {kind: "in" | "out" | "inout" | "buffer" | "linkage"}
view_mode                       -> {kind: "in" | "out" | "inout" | "buffer" | "linkage"}
parameter_mode                  -> {kind: "in" | "out" | "inout"}
logical_operator                -> {kind: "and" | "or" | "xor" | "nand" | "nor" | "xnor"}
relational_operator             -> {kind: "eq" | "ne" | "lt" | "le" | "gt" | "ge"}

# Design units
entity_declaration              -> {name, items, end_label}
architecture_body               -> {name, entity_name, items, statements, end_label}
package_declaration             -> {name, header, items, end_label}
package_body                    -> {name, items, end_label}
configuration_declaration       -> {name, entity_name, items, end_label}
context_declaration             -> {name, items, end_label}

# Generic / port / parameter interfaces
generic_clause                  -> {list}
generic_interface_list          -> {first, rest}
generic_interface_element       -> {kind, names, subtype, default}
port_clause                     -> {list}
port_interface_list             -> {first, rest}
port_interface_element          -> {names, mode, subtype, default}
parameter_list                  -> {first, rest}
parameter_interface_element     -> {names, mode, subtype, default}

# Declarations
signal_declaration              -> {names, subtype, default}
constant_declaration            -> {names, subtype, value}
variable_declaration            -> {names, subtype, default}
file_declaration                -> {names, subtype, open_mode, filename}
subtype_declaration             -> {name, subtype}
component_declaration           -> {name, generic, port, end_label}
type_declaration                -> {name, definition}
view_declaration                -> {name, subtype, elements}
alias_declaration               -> {name, target}

# Types
type_definition (3 kinds)       -> {kind: "enumeration"|"array"|"record", body}
enumeration_type_definition     -> {first, rest}
array_type_definition           -> {index_range, element_subtype}
record_type_definition          -> {elements}
record_element_declaration      -> {names, subtype}
subtype_indication              -> {type_mark, constraint}
constraint (2 kinds)            -> {kind: "range"|"index", body}
range_constraint                -> {range}
index_constraint                -> {first, rest}
discrete_range (5 kinds)        -> {kind: "range"|"attribute"|"name"|"subtype_range"|"subtype_box", ...}
range_expression (2 kinds)      -> {kind: "to"|"downto", low|high, high|low}

# Statements
process_statement               -> {label, sensitivity, items, statements, end_label}
concurrent_signal_assignment    -> {target, rhs}
target (2 kinds)                -> {kind: "name"|"aggregate", ...}
component_instantiation         -> {label, unit, generic_map, port_map}
instantiated_unit (3 kinds)     -> {kind: "component"|"entity"|"configuration", name}
port_map_aspect                 -> {associations}
association_list                -> {first, rest}
association_element             -> {formal, actual}
generate_statement (2 kinds)    -> {kind: "for"|"if", ...}
block_statement                 -> {label, items, statements, end_label}
signal_assignment_statement     -> {target, rhs}
variable_assignment_statement   -> {target, value}
procedure_call_statement        -> {name, params}
if_statement                    -> {condition, then_body, elsif_branches, else_body}
case_statement                  -> {value, alternatives}
case_statement_alternative      -> {choices, body}
loop_statement (3 kinds)        -> {kind: "while"|"for"|"infinite", ...}

# Expressions (5-level binop_chain hierarchy)
expression                      -> {type: "binop_chain", level: "logical",        lhs, rest}
relation                        -> {type: "binop_chain", level: "relational",     lhs, rest}
simple_expression               -> {type: "binop_chain", level: "additive",       sign, lhs, rest}
term                            -> {type: "binop_chain", level: "multiplicative", lhs, rest}
factor                          -> {type: "binop_chain", level: "power",          lhs, rest}
primary (7 kinds)               -> {kind: "literal"|"aggregate"|"attribute_name"|"function_call"|"name"|"parens"|"not", ...}

# Literals (6 kinds)
literal                         -> {kind: "physical"|"decimal"|"based"|"bit_string"|"string"|"character", body}
decimal_literal                 -> {value}
based_literal                   -> {base, value}
```

The `binop_chain` shape is the consumer-facing left-fold contract for VHDL's 5-level expression hierarchy. Each level emits `{type: "binop_chain", level, lhs, rest}` where `lhs` is the leading operand and `rest` is the iteration array of (op, operand) pairs; consumers fold left-associatively.

Annotation count: **249** (was 1 / pre-typing baseline). Same accept set.

## AST Envelope and `design_unit` Dispatch

This section is the consumer-facing dispatch contract: how a downstream
integrator goes from the host AST-dump call to a typed VHDL tree, and how to
branch on the top-level discriminators. Every shape below is transcribed from
the live inventory `generated/vhdl_return_annotations.json`
(inventory-file `version: 1` — the inventory **format** version, not the
AST-dump schema; `grammar: "vhdl"`, `annotation_count: 256`),
cross-checked against the embedded copy in
`rust/test_data/ast_shape_contract/vhdl_v1.json` (identical content), and is
consistent with the curated per-rule reference at
`docs/vhdl_parser_book/src/rules-top-level.md`.

### The `AstDumpPayload` envelope

The AST-dump host entry points
(`parse_vhdl_1076_2019_ast_dump`, the generic
`parse_grammar_profile_ast_dump*` family, and the named-result form
`parse_grammar_profile_ast_dump_named`) return — on success — an
`AstDumpPayload` (defined in `rust/src/embedding_api.rs`, contract in
`rust/docs/EMBEDDING_API_CONTRACT.md`). It is a canonical-JSON payload string
plus truncation metadata, with exactly four fields:

| Field | Type | Meaning |
|---|---|---|
| `dump_json` | string | The canonical (key-sorted) JSON encoding of the typed VHDL AST. Parse this string to obtain the `vhdl_file` root object described below. |
| `truncated` | bool | `false` for a complete dump; `true` when `max_ast_bytes` was exceeded and `dump_json` instead carries the truncation diagnostic envelope. |
| `full_bytes` | int | Byte length of the full encoded AST payload (before any truncation). |
| `emitted_bytes` | int | Byte length actually placed in `dump_json`. Equals `full_bytes` when not truncated. |

When `truncated` is `true`, `dump_json` is replaced by a deterministic
truncation diagnostic envelope (not the AST). That envelope carries
`pgen_dump_contract_version` (currently `1`), `kind:
"pgen_ast_dump_truncation"`, `truncated: true`, `dump_kind:
"parser_return_ast"`, `max_bytes`, `full_bytes`, and `reason`. Consumers must
check `truncated` (or, equivalently, the presence of
`pgen_dump_contract_version` / `kind == "pgen_ast_dump_truncation"` in the
parsed `dump_json`) before treating `dump_json` as a VHDL AST. If
`max_ast_bytes` is too small to fit even the diagnostic envelope, the API
returns `E_INVALID_LIMITS` instead.

> Accuracy note: the live `AstDumpPayload` struct exposes precisely
> `dump_json` / `truncated` / `full_bytes` / `emitted_bytes`. The
> `pgen_dump_contract_version` / `schema_version` / `grammar` / `profile` /
> `root` keys are **not** members of `AstDumpPayload` itself —
> `pgen_dump_contract_version` appears only inside the truncation diagnostic
> envelope, the schema axis is the **AST-dump schema version `3`** tracked in
> [Schema Versioning](#schema-versioning) (and surfaced for the regex sibling
> via `parser_embedding_api_contract().family_contracts["regex"].ast_dump_schema_version`), the
> grammar family is the fixed `vhdl` label, and the profile is the fixed
> `vhdl_1076_2019` stable profile (see [Stable Integration
> Surface](#stable-integration-surface)). The "root" is the parsed
> `vhdl_file` object documented next. This contract documents the surface as
> it exists in `rust/src/embedding_api.rs`, not an idealized envelope.

### The `vhdl_file` root

The parsed `dump_json` is, for a successful VHDL parse, a single typed root
object. Per `grammars/vhdl.ebnf` (line 11–12):

```ebnf
vhdl_file := design_unit*
          -> {type: "vhdl_file", design_units: $1}
```

```json
{
  "type": "vhdl_file",
  "design_units": [ /* array of design_unit shapes, source order */ ]
}
```

Consumers dispatch on `obj["type"] == "vhdl_file"` at the root, then iterate
`obj["design_units"]` — each element is one typed `design_unit` object in
source order.

### The 10-branch `design_unit` dispatch

`design_unit` is the primary top-level dispatcher. It is a 10-branch
`kind`-tagged shape (`grammars/vhdl.ebnf` line 14). Consumers dispatch on
`obj["kind"]`; every branch except `"semi"` carries a `body` holding the
underlying typed shape:

```ebnf
design_unit := library_clause              -> {kind: "library",            body: $1}
             | use_clause                  -> {kind: "use",                body: $1}
             | context_reference_clause    -> {kind: "context_reference",  body: $1}
             | entity_declaration          -> {kind: "entity",             body: $1}
             | architecture_body           -> {kind: "architecture",       body: $1}
             | package_declaration         -> {kind: "package",            body: $1}
             | package_body                -> {kind: "package_body",       body: $1}
             | configuration_declaration   -> {kind: "configuration",      body: $1}
             | context_declaration         -> {kind: "context",            body: $1}
             | semi                        -> {kind: "semi"}
```

| `kind` | `body` shape (fields) | Underlying rule (`grammars/vhdl.ebnf`) |
|---|---|---|
| `"library"` | `[identifier, …]` — clean flat array of the comma-separated library identifiers (`1.0.3` / schema `3`; was `{first, rest}` at ≤ `1.0.2`) | `library_clause` (line 29) |
| `"use"` | `[selected_name, …]` — clean flat array of the comma-separated selected names (`1.0.3` / schema `3`; was `{first, rest}` at ≤ `1.0.2`) | `use_clause` (line 31) |
| `"context_reference"` | `{name}` — the referenced context name | `context_reference_clause` (line 33) |
| `"entity"` | `{name, items, end_label}` — `items` is the `entity_declarative_item*` array; `end_label` is the optional trailing identifier | `entity_declaration` (line 51) |
| `"architecture"` | `{name, entity_name, items, statements, end_label}` — `items` are declarative items, `statements` are concurrent statements | `architecture_body` (line 84) |
| `"package"` | `{name, header, items, end_label}` — `header` is the optional `package_header` | `package_declaration` (line 100) |
| `"package_body"` | `{name, items, end_label}` | `package_body` (line 102) |
| `"configuration"` | `{name, entity_name, items, end_label}` — `items` is the `configuration_item*` array | `configuration_declaration` (line 144) |
| `"context"` | `{name, items, end_label}` — `items` is the `context_item*` array | `context_declaration` (line 35) |
| `"semi"` | _(no `body` — a lone top-level `;` separator)_ | `semi` (line 427) |

The `"semi"` branch is the only bodyless one: it carries solely
`{kind: "semi"}` for a stray top-level `;`. Every other branch carries
`{kind, body}` where `body` is the typed shape of the named rule. The full
per-family shapes (declarations, types, statements, the five-level
`binop_chain` expression hierarchy, literals) are enumerated in
`docs/vhdl_parser_book/src/rules-top-level.md`; the machine-checkable
enumeration of every `(rule, branch_index, annotation_type, normalized_text)`
tuple is `generated/vhdl_return_annotations.json` and its embedded copy
`rust/test_data/ast_shape_contract/vhdl_v1.json`.

## Declarations, Types, Statements, and Expressions

This section is the consumer-facing per-family shape contract: for every
VHDL rule family it enumerates the `kind` discriminator(s) and the exact
field list the parser emits. Every `kind` value, field name, and branch
count below is transcribed from the live inventory
`generated/vhdl_return_annotations.json`
(inventory-file `version: 1`, `grammar: "vhdl"`,
`annotation_count: 256`, **112 distinct rules**), cross-checked against the embedded
shape-contract manifest `rust/test_data/ast_shape_contract/vhdl_v1.json`
(content-identical on the `(rule, branch_index, annotation_type,
normalized_text)` tuples; the embedded copy omits only the diagnostic
`raw_text` field), and consistent with the curated per-rule reference at
`docs/vhdl_parser_book/src/rules-top-level.md`. The top-level `vhdl_file`
root and the 10-branch `design_unit` dispatcher are documented in
[AST Envelope and `design_unit` Dispatch](#ast-envelope-and-design_unit-dispatch)
and are not repeated here.

Two emission conventions recur:

- **Dispatch rules** emit `{kind: "<branch>", body: $N}` (or per-branch
  named fields). Consumers dispatch on `obj["kind"]`. A bodyless
  `{kind: "semi"}` (and, for `sequential_statement`, `{kind: "null"}`)
  marks the lone-`;` / `null` branch — there is no `body`.
- **Separated-list rules** emit a **clean flat array** of the element
  type in source order — the canonical extraction-spread `[$F, $R::2*]`
  idiom (the semantically-irrelevant single-token separator — `,` / `;`
  / `.` / `|` — is dropped). This is the `1.0.3` / schema `3` shape from
  the POST-SV-AUDIT.2.3 Category-A correction
  (`PGEN-POST-SV-AUDIT-0004`). The 14 bare-list rules
  (`library_clause`, `use_clause`, `selected_name`, `identifier_list`,
  `generic_interface_list`, `port_interface_list`, `parameter_list`,
  `enumeration_type_definition`, `index_constraint`, `association_list`,
  `sensitivity_list`, `actual_parameter_part`, `choices`,
  `aggregate_choice_list`) emit a **top-level array**; the `target`
  aggregate branch and the two `aggregate` branches keep their
  meaningful discriminator/value fields and carry the cleaned trailing
  list in `items` / `rest`. At `≤ 1.0.2` / schema `≤ 2` these rules
  emitted the raw `{first, rest}` (resp. `{…, first, rest}`) envelope
  where `rest` was the raw `[[sep, item], …]` recursive iteration a
  consumer had to walk past; that history is kept in
  [AST-Shape Corrections — 1.0.3](#ast-shape-corrections--103-post-sv-audit--17-category-a-raw-envelope-list-rules--clean-lists-schema-2--3).

Field selectors below name JSON keys exactly as emitted; a field bound to
an optional grammar element is `[]` when that element is absent (e.g.
`signal_declaration.default`, `subtype_indication.constraint`,
`return_statement.value`, `function_specification.impure`).

### Context clauses and selected names

| Rule (`grammars/vhdl.ebnf`) | Shape |
|---|---|
| `library_clause` (line 29) | `[identifier, …]` — clean flat array of the comma-separated library identifiers (`1.0.3` / schema `3`; was `{first, rest}` at ≤ `1.0.2`). |
| `use_clause` (line 31) | `[selected_name, …]` — clean flat array of the comma-separated selected names (`1.0.3` / schema `3`; was `{first, rest}` at ≤ `1.0.2`). |
| `context_reference_clause` (line 33) | `{name}` — the referenced context name. |
| `context_item` (line 37, 4 kinds) | `{kind: "library", body}` / `{kind: "use", body}` / `{kind: "context_reference", body}` / `{kind: "semi"}` (bodyless). |
| `selected_name` (line 42) | `[name_segment, …]` — clean flat array of the dotted name segments (`1.0.3` / schema `3`; was `{first, rest}` at ≤ `1.0.2`). |

### Design units

| Rule (`grammars/vhdl.ebnf`) | Shape |
|---|---|
| `entity_declaration` (line 51) | `{name, items, end_label}` — `items` is the `entity_declarative_item*` array; `end_label` the optional trailing identifier after `end`. |
| `architecture_body` (line 84) | `{name, entity_name, items, statements, end_label}` — `items` are declarative items, `statements` are concurrent statements. |
| `package_declaration` (line 100) | `{name, header, items, end_label}` — `header` is the optional `package_header`. |
| `package_body` (line 102) | `{name, items, end_label}`. |
| `configuration_declaration` (line 144) | `{name, entity_name, items, end_label}` — `items` is the `configuration_item*` array. |
| `context_declaration` (line 35) | `{name, items, end_label}` — `items` is the `context_item*` array. |
| `configuration_item` (line 146, 3 kinds) | `{kind: "for", target}` / `{kind: "use", body}` / `{kind: "semi"}` (bodyless). |

### Declarative-item dispatch rules

Each declarative region is a `kind`-tagged dispatch over the declarations
it admits. Every branch emits `{kind, body}` except the bodyless
`{kind: "semi"}` branch.

| Rule (`grammars/vhdl.ebnf`) | `kind` values (branch order) |
|---|---|
| `entity_declarative_item` (line 54, 5) | `"generic"`, `"port"`, `"component"`, `"use"`, `"semi"` |
| `architecture_declarative_item` (line 87, 12) | `"signal"`, `"constant"`, `"file"`, `"type"`, `"subtype"`, `"component"`, `"subprogram_declaration"`, `"subprogram_body"`, `"package_instantiation"`, `"alias"`, `"use"`, `"semi"` |
| `package_declarative_item` (line 107, 13) | `"subprogram_declaration"`, `"subprogram_body"`, `"type"`, `"subtype"`, `"constant"`, `"signal"`, `"file"`, `"component"`, `"package_instantiation"`, `"view"`, `"alias"`, `"use"`, `"semi"` |
| `package_body_declarative_item` (line 121, 8) | `"subprogram_declaration"`, `"subprogram_body"`, `"constant"`, `"signal"`, `"file"`, `"alias"`, `"use"`, `"semi"` |
| `subprogram_declarative_item` (line 161, 9) | `"variable"`, `"file"`, `"constant"`, `"type"`, `"subtype"`, `"subprogram_declaration"`, `"subprogram_body"`, `"use"`, `"semi"` |
| `process_declarative_item` (line 279, 9) | `"variable"`, `"file"`, `"constant"`, `"type"`, `"subtype"`, `"subprogram_declaration"`, `"subprogram_body"`, `"use"`, `"semi"` |

### Generic / port / parameter interfaces

| Rule (`grammars/vhdl.ebnf`) | Shape |
|---|---|
| `generic_clause` (line 60) | `{list}` — the inner `generic_interface_list`. |
| `generic_interface_list` | `[generic_interface_element, …]` — clean flat array of the semi-separated elements (`1.0.3` / schema `3`; was `{first, rest}` at ≤ `1.0.2`). |
| `generic_interface_element` (2 kinds) | `{kind: "value", names, subtype, default}` / `{kind: "package", body}`. |
| `port_clause` (line 71) | `{list}` — the inner `port_interface_list`. |
| `port_interface_list` | `[port_interface_element, …]` — clean flat array of the semi-separated elements (`1.0.3` / schema `3`; was `{first, rest}` at ≤ `1.0.2`). |
| `port_interface_element` | `{names, mode, subtype, default}` — `mode` is the typed `signal_mode`. |
| `parameter_list` | `[parameter_interface_element, …]` — clean flat array of the semi-separated elements (`1.0.3` / schema `3`; was `{first, rest}` at ≤ `1.0.2`). |
| `parameter_interface_element` | `{names, mode, subtype, default}` — `mode` is the typed `parameter_mode`. |
| `generic_map_aspect` | `{associations}` — the inner `association_list`. |
| `port_map_aspect` | `{associations}`. |
| `association_list` | `[association_element, …]` — clean flat array of the comma-separated elements (`1.0.3` / schema `3`; was `{first, rest}` at ≤ `1.0.2`). |
| `association_element` | `{formal, actual}`. |
| `actual_part` (2 kinds) | `{kind: "expression", body}` / `{kind: "open"}` (bodyless). |
| `actual_parameter_part` | `[actual_parameter_element, …]` — clean flat array of the comma-separated elements (`1.0.3` / schema `3`; was `{first, rest}` at ≤ `1.0.2`). |
| `actual_parameter_element` (2 kinds) | `{kind: "association", body}` / `{kind: "range_expression", body}`. |
| `identifier_list` | `[identifier, …]` — clean flat array of the comma-separated identifiers (`1.0.3` / schema `3`; was `{first, rest}` at ≤ `1.0.2`). |

#### Mode keyword leaves

Each is a bare `{kind}` object — no `body`; the keyword token is
redundant with `kind`.

| Rule (`grammars/vhdl.ebnf`) | `kind` values |
|---|---|
| `signal_mode` (line 78, 5) | `"in"`, `"out"`, `"inout"`, `"buffer"`, `"linkage"` |
| `view_mode` (line 136, 5) | `"in"`, `"out"`, `"inout"`, `"buffer"`, `"linkage"` |
| `parameter_mode` (line 176, 3) | `"in"`, `"out"`, `"inout"` |

### Declarations

| Rule (`grammars/vhdl.ebnf`) | Shape |
|---|---|
| `signal_declaration` (line 184) | `{names, subtype, default}` — `default` is `[]` when no `:= expr` initializer. |
| `constant_declaration` (line 186) | `{names, subtype, value}`. |
| `variable_declaration` (line 188) | `{names, subtype, default}`. |
| `file_declaration` | `{names, subtype, open_mode, filename}`. |
| `subtype_declaration` | `{name, subtype}`. |
| `component_declaration` | `{name, generic, port, end_label}`. |
| `type_declaration` (line 197) | `{name, definition}` — `definition` is the typed `type_definition`. |
| `view_declaration` | `{name, subtype, elements}`. |
| `view_element` | `{name, mode}` — `mode` is the typed `view_mode`. |
| `alias_declaration` | `{name, target}`. |
| `package_header` | `{generic}`. |
| `package_generic_interface_element` | `{name, base, map}`. |
| `package_instantiation_declaration` | `{name, base, map}`. |
| `subprogram_declaration` (2 kinds) | `{kind: "procedure", spec}` / `{kind: "function", spec}`. |
| `subprogram_body` (2 kinds) | `{kind: "procedure", spec, items, statements, end_label}` / `{kind: "function", spec, items, statements, end_label}`. |
| `procedure_specification` | `{name, parameters}`. |
| `function_specification` | `{impure, name, parameters, return_type}` — `impure` is `[]` for a pure function, set when `impure` is present. |

### Types and constraints

| Rule (`grammars/vhdl.ebnf`) | Shape |
|---|---|
| `type_definition` (3 kinds) | `{kind: "enumeration", body}` / `{kind: "array", body}` / `{kind: "record", body}`. |
| `enumeration_type_definition` | `[identifier, …]` — clean flat array of the comma-separated enumeration literals (`1.0.3` / schema `3`; was `{first, rest}` at ≤ `1.0.2`). |
| `array_type_definition` | `{index_range, element_subtype}`. |
| `record_type_definition` | `{elements}`. |
| `record_element_declaration` | `{names, subtype}`. |
| `subtype_indication` (line 212) | `{type_mark, constraint}` — `constraint` is `[]` when the subtype is unconstrained. |
| `constraint` (line 214, 2 kinds) | `{kind: "range", body}` / `{kind: "index", body}`. |
| `range_constraint` | `{range}`. |
| `index_constraint` | `[discrete_range, …]` — clean flat array of the comma-separated discrete ranges (`1.0.3` / schema `3`; was `{first, rest}` at ≤ `1.0.2`). |
| `discrete_range` (line 220, 5 kinds) | `{kind: "range", body}` / `{kind: "attribute", body}` / `{kind: "name", body}` / `{kind: "subtype_range", subtype, range}` / `{kind: "subtype_box", subtype}`. |
| `range_expression` (line 226, 2 kinds) | `{kind: "to", low, high}` / `{kind: "downto", high, low}`. |

### Concurrent statements

| Rule (`grammars/vhdl.ebnf`) | Shape |
|---|---|
| `concurrent_statement` (line 233, 7 kinds) | `{kind, body}` for `"signal_assignment"`, `"assert"`, `"process"`, `"component_instantiation"`, `"generate"`, `"block"`; `{kind: "semi"}` (bodyless) for the lone-`;` branch. |
| `concurrent_signal_assignment_statement` | `{target, rhs}`. |
| `process_statement` (line 270) | `{label, sensitivity, items, statements, end_label}`. |
| `process_label` | `{name}`. |
| `sensitivity_clause` | `{list}` — the inner `sensitivity_list`. |
| `sensitivity_list` | `[name, …]` — clean flat array of the comma-separated sensitivity names (`1.0.3` / schema `3`; was `{first, rest}` at ≤ `1.0.2`). |
| `component_instantiation_statement` | `{label, unit, generic_map, port_map}` — `unit` is the typed `instantiated_unit`. |
| `instantiated_unit` (3 kinds) | `{kind: "component", name}` / `{kind: "entity", name}` / `{kind: "configuration", name}`. |
| `generate_statement` (2 kinds) | `{kind: "for", label, var, range, statements}` / `{kind: "if", label, condition, statements}`. |
| `block_statement` | `{label, items, statements, end_label}`. |

### Sequential statements

| Rule (`grammars/vhdl.ebnf`) | Shape |
|---|---|
| `sequential_statement` (line 289, 13 kinds) | `{kind, body}` for `"signal_assignment"`, `"variable_assignment"`, `"if"`, `"case"`, `"loop"`, `"exit"`, `"wait"`, `"assert"`, `"report"`, `"return"`, `"procedure_call"`; `{kind: "null"}` and `{kind: "semi"}` are bodyless. |
| `signal_assignment_statement` | `{target, rhs}`. |
| `signal_assignment_rhs` | `{value, conditional}` — `conditional` carries the optional `when`-clause tail. |
| `variable_assignment_statement` | `{target, value}`. |
| `target` (2 kinds) | `{kind: "name", name, params}` / `{kind: "aggregate", items}` — `items` is the clean flat comma-separated target list (`1.0.3` / schema `3`; the aggregate branch was `{kind: "aggregate", first, rest}` at ≤ `1.0.2`). |
| `if_statement` (line 316) | `{condition, then_body, elsif_branches, else_body}` — `elsif_branches` is the `(elsif … then …)*` iteration; `else_body` is `[]` when there is no `else`. |
| `case_statement` (line 319) | `{value, alternatives}`. |
| `case_statement_alternative` | `{choices, body}`. |
| `loop_statement` (line 328, 3 kinds) | `{kind: "while", condition, body}` / `{kind: "for", var, range, body}` / `{kind: "infinite", body}`. |
| `exit_statement` | `{condition_or_label}`. |
| `wait_statement` | `{timeout}` — the optional `for expression` clause. |
| `assert_statement` | `{condition, report, severity}`. |
| `report_statement` | `{message, severity}`. |
| `return_statement` | `{value}` — `value` is `[]` for a bare `return;`. |
| `procedure_call_statement` | `{name, params}`. |

### Expressions — the `binop_chain` left-fold contract

VHDL's expression grammar is a **five-level operator-precedence cascade**
(`grammars/vhdl.ebnf` lines 348–367):
`expression` → `relation` → `simple_expression` → `term` → `factor`.
Every level emits the same typed shape — a `binop_chain` object — so a
single consumer fold routine handles the entire expression tree:

```ebnf
expression        := relation (logical_operator relation)*
                  -> {type: "binop_chain", level: "logical",        lhs: $1, rest: $2}
relation          := simple_expression (relational_operator simple_expression)?
                  -> {type: "binop_chain", level: "relational",     lhs: $1, rest: $2}
simple_expression := (plus | minus)? term (adding_operator term)*
                  -> {type: "binop_chain", level: "additive",       sign: $1, lhs: $2, rest: $3}
term              := factor (multiplying_operator factor)*
                  -> {type: "binop_chain", level: "multiplicative", lhs: $1, rest: $2}
factor            := primary (power primary)?
                  -> {type: "binop_chain", level: "power",          lhs: $1, rest: $2}
```

The `adding_operator` / `multiplying_operator` iteration leads are
**named rules** as of the `1.0.2` `VHDL-0001` correctness fix (schema
`2`). At `1.0.1` / schema `1` they were inline alternations
(`(plus | minus | ampersand)` / `(star | slash | kw_mod | kw_rem)`) as
the lead element of the `( … )*` iteration, which corrupted the
positional model so the `additive` (`simple_expression`) and
`multiplicative` (`term`) `binop_chain.rest` emitted
`"<invalid_sequence_access>"` on multi-operand input. They are now the
named rules below; the `simple_expression` / `term` `binop_chain`
annotations are unchanged (only the inline group became a named rule),
and the leading `(plus | minus)?` `sign` — not an iteration lead — was
empirically unaffected and left as-is. See
[Resolved Defects — `VHDL-0001`](#resolved-defects--vhdl-0001-fixed-in-release-102-schema-2).

| Level (`level`) | Rule (`grammars/vhdl.ebnf`) | Fields | Operators |
|---|---|---|---|
| `"logical"` | `expression` (line 348) | `lhs`, `rest` | `and` / `or` / `xor` / `nand` / `nor` / `xnor` |
| `"relational"` | `relation` (line 350) | `lhs`, `rest` | `=` / `/=` / `<` / `<=` / `>` / `>=` |
| `"additive"` | `simple_expression` (line 361) | `sign`, `lhs`, `rest` | unary `+`/`-` (`sign`); binary `+` / `-` / `&` (`adding_operator`) |
| `"multiplicative"` | `term` (line 363) | `lhs`, `rest` | `*` / `/` / `mod` / `rem` (`multiplying_operator`) |
| `"power"` | `factor` (line 365) | `lhs`, `rest` | `**` |

**Consumer left-fold rule (normative).** Every level emits
`{type: "binop_chain", level, lhs, rest}` where `lhs` is the leading
operand and `rest` is the **clean iteration array** of
`[op-envelope, operand]` entries (one entry per operator; `[]` when no
operator). At **every** level the op-envelope is the typed `{kind: …}`
object (uniform: `logical_operator` / `relational_operator` /
`adding_operator` / `multiplying_operator` all emit `{kind}`). **No
level ever emits `<invalid_sequence_access>`** as of schema `2`.
**Consumers MUST fold `rest` left-associatively onto `lhs`** — evaluate
`lhs`, then for each `[op-envelope, operand]` entry in `rest` (in array
order) apply the operator named by `op-envelope.kind` with the running
result as the left side and `operand` as the right side. This left-fold
is identical at all five levels by construction, so one fold routine
walks the whole expression tree.

> **Schema `2` note (`VHDL-0001`).** At `1.0.1` / schema `1` the
> `additive` (`simple_expression`) and `multiplicative` (`term`) levels
> emitted `"<invalid_sequence_access>"` (3× at the `additive` level)
> plus malformed nested `binop_chain` objects for multi-operand input —
> a real parser defect (`VHDL-0001`) fixed in `1.0.2` / schema `2` by
> the named `adding_operator` / `multiplying_operator` rules. The shape
> above is the corrected, gate-locked output; the pre-fix history is
> kept in the [Schema Versioning](#schema-versioning) table (schema
> `1.0.0` row), [Resolved Defects — `VHDL-0001`](#resolved-defects--vhdl-0001-fixed-in-release-102-schema-2),
> and the [binary-addition worked example](../vhdl_parser_book/src/examples-binary-addition.md).

Two level-specific notes:

- The **`"additive"`** level (`simple_expression`) carries an extra
  leading `sign` field for the optional unary `+`/`-`; `sign` is `[]`
  when no leading sign is present. Apply `sign` to the folded result of
  `lhs`/`rest`.
- The **`"relational"`** level's `rest` is **at most one `(op, operand)`
  pair** — the grammar uses `?`, not `*` (`relation := simple_expression
  (relational_operator simple_expression)?`). The `"logical"`,
  `"additive"`, and `"multiplicative"` levels iterate `*` (zero or more
  pairs); `"power"` (`factor`) likewise uses `?` and so carries at most
  one pair.

#### Operator leaves

`logical_operator`, `relational_operator`, `adding_operator`, and
`multiplying_operator` are all typed bare-`{kind}` leaves (no `body`).
As of the `1.0.2` `VHDL-0001` fix the `adding_operator` /
`multiplying_operator` rules are the named iteration-lead rules of
`simple_expression` / `term` (they were inline alternations at `1.0.1`),
so the op-envelope is the uniform typed `{kind}` object at **every**
level of the cascade.

| Rule (`grammars/vhdl.ebnf`) | `kind` values |
|---|---|
| `logical_operator` (line 391, 6) | `"and"`, `"or"`, `"xor"`, `"nand"`, `"nor"`, `"xnor"` |
| `relational_operator` (line 398, 6) | `"eq"`, `"ne"`, `"lt"`, `"le"`, `"gt"`, `"ge"` |
| `adding_operator` (line 405, 3) — **`1.0.2` `VHDL-0001` fix** | `"plus"`, `"minus"`, `"concat"` (the `simple_expression` `additive`-level op-envelope) |
| `multiplying_operator` (line 409, 4) — **`1.0.2` `VHDL-0001` fix** | `"mul"`, `"div"`, `"mod"`, `"rem"` (the `term` `multiplicative`-level op-envelope) |

The 3 `adding_operator` + 4 `multiplying_operator` `return_object`
branches are the +7 entries that took the annotation count `249 → 256`
and the distinct-rule count `110 → 112` at the `1.0.2` `VHDL-0001` fix.

### `primary` and aggregates

`primary` is the leaf-operand dispatcher at the bottom of the
`binop_chain` cascade.

| Rule (`grammars/vhdl.ebnf`) | Shape |
|---|---|
| `primary` (line 359, 7 kinds) | `{kind: "literal", body}` / `{kind: "aggregate", body}` / `{kind: "attribute_name", body}` / `{kind: "function_call", name, params}` / `{kind: "name", body}` / `{kind: "parens", expr}` / `{kind: "not", expr}`. |
| `attribute_name` | `{prefix, prefix_params, attribute, attribute_params}`. |
| `aggregate` (line 370, 2 kinds) | `{kind: "named_first", first_choices, first_value, rest}` / `{kind: "positional_first", first_value, second, rest}` — the meaningful `first_choices` / `first_value` / `second` fields are unchanged; only the trailing comma-separated `rest` iteration is now a clean flat `aggregate_element_association[]` (`1.0.3` / schema `3`; `rest` was the raw `[[comma, aea], …]` envelope at ≤ `1.0.2`). |
| `aggregate_element_association` (2 kinds) | `{kind: "named", choices, value}` / `{kind: "positional", value}`. |
| `aggregate_choice_list` | `[aggregate_choice, …]` — clean flat array of the `|`-separated aggregate choices (`1.0.3` / schema `3`; was `{first, rest}` at ≤ `1.0.2`). |
| `aggregate_choice` (5 kinds) | `{kind: "others"}` (bodyless) / `{kind: "name", body}` / `{kind: "decimal", body}` / `{kind: "character", body}` / `{kind: "string", body}`. |
| `choices` | `[choice, …]` — clean flat array of the `|`-separated choices (`1.0.3` / schema `3`; was `{first, rest}` at ≤ `1.0.2`). |
| `choice` (2 kinds) | `{kind: "expression", body}` / `{kind: "others"}` (bodyless). |

### Literals

| Rule (`grammars/vhdl.ebnf`) | Shape |
|---|---|
| `literal` (line 396, 6 kinds) | `{kind, body}` for `"physical"`, `"decimal"`, `"based"`, `"bit_string"`, `"string"`, `"character"`. |
| `decimal_literal` (line 404) | `{value}`. |
| `based_literal` (line 406) | `{base, value}`. |

`physical_literal`, `bit_string_literal`, `string_literal`, and
`character_literal` are matched as terminal/regex leaves and carried
through the recursive-envelope shape (the string of matched text); they
carry no per-rule annotation — only the dispatch in `literal` is typed.

The above enumerates the full typed surface of contract `1.0.3`
(**256 annotations across 112 distinct rules**, schema version `3`).
This contract section is curated; the authoritative machine-checkable
enumeration of every `(rule, branch_index, annotation_type,
normalized_text)` tuple is `generated/vhdl_return_annotations.json` and
its embedded copy `rust/test_data/ast_shape_contract/vhdl_v1.json`. The
per-rule reference at `docs/vhdl_parser_book/src/rules-top-level.md`
mirrors these family groupings; if any disagree, the inventory artifact
wins, and this integration contract wins over the book.

## Source Of Truth
- Grammar source:
  - `grammars/vhdl.ebnf`
- Public host API:
  - `rust/src/embedding_api.rs`
- Public API contract:
  - `rust/docs/EMBEDDING_API_CONTRACT.md`
- Build-time generated parser discovery:
  - `rust/build.rs`
  - `PGEN_VHDL_PARSER_PATH`
- Live closure/status surface:
  - `docs/book/src/roadmap-and-live-status.md`
- Machine-checkable shape inventory:
  - `generated/vhdl_return_annotations.json`
  - `rust/test_data/ast_shape_contract/vhdl_v1.json`

## Stable Integration Surface
- Grammar family:
  - `vhdl`
- Stable host profile:
  - `vhdl_1076_2019`
- Stable convenience entry points:
  - `parse_vhdl_1076_2019(...)`
  - `parse_vhdl_1076_2019_ast_dump(...)`
- Stable generic entry points:
  - `parse_grammar_profile(...)`
  - `parse_grammar_profile_result(...)`
  - `parse_grammar_profile_ast_dump(...)`
- Stable diagnostics:
  - `E_BACKEND_UNAVAILABLE`
  - `E_PARSE_FAILURE`
  - `E_INPUT_TOO_LARGE`
  - `E_INVALID_LIMITS`
  - `E_INVALID_ARGUMENT`
  - `E_UNSUPPORTED_PROFILE`

## Build / Availability Requirements
- Downstream consumers should inspect `parser_embedding_api_contract().supports_vhdl_generated_backend` during startup or build validation.
- The generated backend is resolved by `rust/build.rs`, not by importing internal generated parser modules directly.

## Validation / Release Gates
- Public host API stability:
  - `make -C rust SHELL=/bin/bash embedding_api_gate`
  - `make -C rust SHELL=/bin/bash nexsim_parser_embedding_contract_gate`
- Family closure/proof:
  - `make -C rust SHELL=/opt/homebrew/bin/bash vhdl_parser_family_status_gate`
  - `make -C rust SHELL=/opt/homebrew/bin/bash vhdl_parser_family_status_contract_gate`
  - `make -C rust SHELL=/opt/homebrew/bin/bash vhdl_combined_telemetry_contract_gate`

## Scope / Non-Goals
- The stable downstream contract is the host-oriented embedding API, not internal generated parser modules or internal AST types.
- `vhdl` is an unfinished family in the live tracker, and this release reads a part of the language only (see *What release 1.0.11 does not read*), so downstream integrators should treat the embedding surface as real but still pay attention to the current live blocker list in `docs/book/src/roadmap-and-live-status.md`.
- When reporting downstream bugs, follow `docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md`; accepted released-parser bugs should then be logged in `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`.

## Companion Documentation — VHDL Parser Integration mdBook

This contract is the **downstream integration surface**: the host-API
envelope, the dispatch/rule-family shapes a consumer compiles against, and
the release/schema axes. It does not duplicate the per-rule walkthroughs or
worked examples — those live in the companion artifacts below. Each surface
is authoritative for a different thing; consult the matching one and respect
the precedence order stated at the end of this section.

| Surface | Path | Authoritative for |
|---|---|---|
| **This contract** | `docs/contracts/PGEN_VHDL_PARSER_INTEGRATION_CONTRACT.md` | The downstream integration surface: AST-dump envelope, `vhdl_file` root, the 10-branch `design_unit` dispatch, and the per-family rule shapes (declarations, types, statements, the 5-level `binop_chain` expression hierarchy, literals). See [AST Envelope and `design_unit` Dispatch](#ast-envelope-and-design_unit-dispatch) and [Declarations, Types, Statements, and Expressions](#declarations-types-statements-and-expressions). |
| **Per-parser mdBook** | `docs/vhdl_parser_book/` (source `src/*.md`; HTML built locally at `docs/vhdl_parser_book-html/`, a build output that is not in Git) | The per-rule reference and teaching surface: build recipe, public API, AST-envelope walkthrough, every rule shape, per-feature worked examples (including the binary-addition worked example with the `VHDL-0001` schema-`1`→`2` fix transition), schema-versioning timeline, glossary, changelog index. Curated, not machine-checked. |
| **Shape-contract manifest** | `rust/test_data/ast_shape_contract/vhdl_v1.json` | The machine-checkable shape lock embedded in the regression test. Content-identical to the live inventory on the `(rule, branch_index, annotation_type, normalized_text)` tuples (the embedded copy omits only the diagnostic `raw_text` field). Drift fails the AST-shape-contract test. |
| **Declared-annotation inventory** | `generated/vhdl_return_annotations.json` | The live machine-checkable enumeration of every typed-shape annotation the VHDL grammar emits (inventory-file `version: 1` — the inventory format version, not the AST-dump schema; `grammar: "vhdl"`, `annotation_count: 256`, **112 distinct rules**). The generator-side source of truth for the typed surface. |
| **Embedding-API contract** | `rust/docs/EMBEDDING_API_CONTRACT.md` | The canonical host-API truth: the `AstDumpPayload` struct (`dump_json` / `truncated` / `full_bytes` / `emitted_bytes`), the entry-point signatures, the truncation diagnostic envelope, and the stable diagnostics. The struct shape this contract documents is transcribed from there. |
| **Released-parser bug ledger** | `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` | The accepted-bug log for the released VHDL parser; the `VHDL-0001` defect lives there (status `Released`, fixed in parser release `1.0.2` / schema `2`). Consult before integrating around a suspected parser defect; file new accepted bugs here per `docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md`. |

Precedence when surfaces disagree (highest first): the **embedding-API
contract** (`rust/docs/EMBEDDING_API_CONTRACT.md`) wins for the host-API /
`AstDumpPayload` truth; the **declared-annotation inventory**
(`generated/vhdl_return_annotations.json`) and its embedded
shape-contract manifest copy win for the exact typed-shape enumeration;
**this integration contract** wins over the **per-parser mdBook** for
downstream compliance. Report any disagreement as a documentation bug
rather than silently coding to the lower-precedence surface.

### Gate Recipe

The exact, copy-pasteable per-family commands a downstream integrator or
releaser runs. Each is verified against the repo (`rust/Makefile`,
`docs/vhdl_parser_book/src/build-recipe.md`,
`rust/src/ast_shape_contract.rs`); none are invented — do not substitute
flags.

**1. On-demand parser regen.** The VHDL parser is on-demand-only (not in the
default build). Build `ast_pipeline`, then regenerate the parser from
`grammars/vhdl.ebnf` (run from `rust/`, per
`docs/vhdl_parser_book/src/build-recipe.md`):

```bash
cd rust && cargo build --release --features ebnf_dual_run --bin ast_pipeline
./target/release/ast_pipeline ../grammars/vhdl.ebnf \
    --generate-parser --output ../generated/vhdl_parser.rs
```

To wire the regenerated parser into a cargo build, point
`PGEN_VHDL_PARSER_PATH` at the absolute path of the generated file before
`cargo build --release --features generated_parsers` (see
`docs/vhdl_parser_book/src/build-recipe.md` § "Wiring into a downstream
Cargo build").

**2. Per-family book gate.** Builds the VHDL parser book and verifies the
built HTML landing pages (Makefile target `vhdl_parser_book_gate`,
`rust/Makefile` line 733):

```bash
make -C rust SHELL=/opt/homebrew/bin/bash vhdl_parser_book_gate
```

**3. AST-shape-contract regression lock.** With the generated backend wired
in (`PGEN_VHDL_PARSER_PATH` exported), run the shape-contract test that
diffs the running generated parser against
`rust/test_data/ast_shape_contract/vhdl_v1.json` (test fn
`vhdl_ast_shape_contract_holds_against_running_generated_parser` in the
`pgen::ast_shape_contract` library module,
`rust/src/ast_shape_contract.rs` line 839):

```bash
cargo test --lib --features generated_parsers vhdl_ast_shape_contract
```

The substring `vhdl_ast_shape_contract` selects exactly the
`vhdl_ast_shape_contract_holds_against_running_generated_parser` test.
Any drift between the running parser's emitted shapes and the locked
manifest fails this test, surfacing the change before release.

**4. Family closure / proof gates.** Anyone publishing a parser-release
version bump also runs the closure/proof gates enumerated in
[Validation / Release Gates](#validation--release-gates) (e.g.
`make -C rust SHELL=/opt/homebrew/bin/bash vhdl_parser_family_status_gate`).
That section is the full list; it is not repeated here.

## Glossary

Contract-scoped definitions of the terms a downstream integrator needs to
read this document. Where a term has a normative definition, this contract
is authoritative; the per-parser book's
[glossary](../vhdl_parser_book/src/glossary.md) paraphrases the same terms
for quick lookup. Numbers below are pinned to contract `1.0.3` /
schema `3` / **256 annotations across 112 distinct rules**.

- **`AstDumpPayload`** — the success return of the VHDL AST-dump host
  entry points (defined in `rust/src/embedding_api.rs`, contract in
  `rust/docs/EMBEDDING_API_CONTRACT.md`). A canonical-JSON payload string
  plus truncation metadata, with **exactly four fields**: `dump_json`,
  `truncated`, `full_bytes`, `emitted_bytes`. It does **not** carry
  `root` / `schema_version` / `grammar` / `profile` members — see
  [The `AstDumpPayload` envelope](#the-astdumppayload-envelope) for the
  precise accuracy note.
- **`dump_json`** — the `AstDumpPayload` field holding the canonical
  (key-sorted) JSON encoding of the typed VHDL AST. Parse this string to
  obtain the `vhdl_file` root object. When `truncated` is `true` this
  string is replaced by the truncation diagnostic envelope, not the AST.
- **Truncation diagnostic envelope** — the deterministic JSON object that
  replaces the AST in `dump_json` when `max_ast_bytes` is exceeded. It
  carries `pgen_dump_contract_version` (currently `1`), `kind:
  "pgen_ast_dump_truncation"`, `truncated: true`, `dump_kind:
  "parser_return_ast"`, `max_bytes`, `full_bytes`, and `reason`.
  Consumers must check `truncated` (or detect `kind ==
  "pgen_ast_dump_truncation"`) before treating `dump_json` as a VHDL AST.
- **AST-dump schema version** — the integer version axis tracking the AST
  output shape, currently `3` (bumped `1 → 2` by the `1.0.2` `VHDL-0001`
  correctness fix, then `2 → 3` by the `1.0.3` POST-SV-AUDIT.2.3
  Category-A list-shape batch). Bumped only when the emitted shape changes
  in a way consumers may need to adapt to (new annotation on a
  previously-unannotated rule, restructured annotation, user-visible
  grammar-shape change). Pure perf work / internal codegen
  reorganization do not bump it. See [Schema Versioning](#schema-versioning).
- **Parser release version** — the parser library's release identity,
  currently `1.0.3`. Bumped on every functional change (bug fixes, perf
  work, grammar changes). Moves independently of the schema version.
- **`design_unit` dispatch** — the primary top-level dispatcher: a
  10-branch `kind`-tagged shape (`"library"`, `"use"`,
  `"context_reference"`, `"entity"`, `"architecture"`, `"package"`,
  `"package_body"`, `"configuration"`, `"context"`, `"semi"`). Every
  branch except the bodyless `"semi"` carries a `body`. Every parse
  roots at `{type: "vhdl_file", design_units: [...]}`; each element of
  `design_units` is one `design_unit` object. See
  [The 10-branch `design_unit` dispatch](#the-10-branch-design_unit-dispatch).
- **`binop_chain` left-fold** — the consumer-facing contract for VHDL's
  five-level operator-precedence cascade (`expression` → `relation` →
  `simple_expression` → `term` → `factor`). Every level emits
  `{type: "binop_chain", level, lhs, rest}`; consumers MUST fold `rest`
  left-associatively onto `lhs`. One fold routine walks the whole
  expression tree. See
  [Expressions — the `binop_chain` left-fold contract](#expressions--the-binop_chain-left-fold-contract).
- **Shape-contract manifest** — the embedded machine-checkable shape lock
  `rust/test_data/ast_shape_contract/vhdl_v1.json`. Content-identical to
  the declared-annotation inventory on the `(rule, branch_index,
  annotation_type, normalized_text)` tuples (omits only the diagnostic
  `raw_text` field). Drift fails the
  `vhdl_ast_shape_contract_holds_against_running_generated_parser`
  regression test (see [Gate Recipe](#gate-recipe)).
- **Declared-annotation inventory** — the live machine-checkable
  enumeration of every typed-shape annotation the VHDL grammar emits:
  `generated/vhdl_return_annotations.json` (inventory-file `version: 1`
  — the inventory format version, not the AST-dump schema;
  `grammar: "vhdl"`, `annotation_count: 256`, **112 distinct rules**).
  The generator-side source of truth for the typed surface; mirrored by
  the embedded shape-contract manifest copy.
- **Recursive envelope** — the default JSON shape produced by
  un-annotated rules: a recursive composition of arrays (sequences,
  quantified iterations, the `rest` tail of a `{first, rest}` list),
  strings (terminal/regex leaves), and matched-branch passthroughs (for
  alternations). Un-matched optionals are the empty array `[]`, never
  `null`. It is what a consumer reaches when descending below the typed
  surface (identifier tokens; physical / bit-string / string / character
  literals; the few utility rules with no per-rule annotation).
- **Generic host AST-dump surface** — the
  `parse_grammar_profile_ast_dump*` family
  (`parse_grammar_profile_ast_dump`,
  `parse_grammar_profile_ast_dump_with_limits`, the `*_result` and
  `*_named` forms). The grammar-agnostic entry points that, for the
  `vhdl` grammar + `vhdl_1076_2019` profile, return the same
  `AstDumpPayload` as the named convenience entry point
  `parse_vhdl_1076_2019_ast_dump`. Signatures are in
  `rust/docs/EMBEDDING_API_CONTRACT.md`; the stable entry-point list is
  in [Stable Integration Surface](#stable-integration-surface).
