# JSON-RFC8259: the JSON parser equals the FULL official standard (RFC 8259 / ECMA-404), zero restriction

## Metadata

- Tree ID: `JSON-RFC8259`
- Status: **`active`** (GO by the director on 2026-12-16, ~21:30, verbatim in the log; created and parked 2026-07-22, session #189).
  ▶ **Order: the first tree after the commit of the shared release `PGEN-REGEX-PCRE2-0103`**, which holds the working tree dirty. Until
  then only reading and scratch work, under `rust/target/routed_in_5/g24/json_std/`.
- Roadmap lane: director commitment 2026-07-22
  ([[project_json_rfc8259_full_standard_commitment]], verbatim in the decision
  record): the current `grammars/json.ebnf` is a self-described "Simplified JSON
  Grammar" — honest cert, toy language. The committed target is the OFFICIAL
  standard with zero restriction, both fidelity directions. Also the first
  worked exemplar of the horizon goal ([[project_horizon_universal_parser]]).
- Created: `2026-07-22`
- Owner: repo-local workflow

## Goal (the tree's single deliverable)

`grammars/json.ebnf` accepts exactly the RFC 8259 / ECMA-404 language: full
string escapes (`\"` `\\` `\/` `\b` `\f` `\n` `\r` `\t` `\uXXXX` incl.
surrogate pairs), full number grammar (optional minus, `0` or nonzero-lead
integer part — NO leading zeros, optional fraction, optional exponent
`e|E[+|-]digits`), RFC whitespace exactly (space/tab/LF/CR), and the RFC
rejection surface (raw control chars U+0000–U+001F inside strings, leading
zeros, trailing commas) — verified by a spec-derived
conformance gate (accept + reject matrices, expecteds from the RFC text, never
from the implementation), cert `fully_certified` re-earned at the new grammar,
and full book/contract lockstep.

## The standards, read 2026-12-16 from their own texts (rfc-editor.org, ecma-international.org)

| Text | Date | Its JSON text | Differs from RFC 8259 in syntax |
| --- | --- | --- | --- |
| **RFC 8259** (STD 90) | December 2017 | `ws value ws` | — |
| **ECMA-404, 2nd edition** | December 2017 | a JSON value | no: "The JSON syntax specified by this specification and by RFC 8259 are intended to be identical" |
| RFC 7159 | March 2014 | `ws value ws` | no, every rule of the ABNF is the same; UTF-16 and UTF-32 were allowed in transmission |
| RFC 7158 | March 2013 | `ws value ws` | no, every rule of the ABNF is the same |
| ECMA-404, 1st edition | October 2013 | a JSON value | no |
| **RFC 4627** | July 2006 | `object / array` | **yes: a string, a number or a literal name alone is no JSON text** |

The ABNF rules of the four RFCs were compared by a script, rule by rule: `JSON-text` is the one that differs. So there are two languages, and two profiles:

- **`rfc_8259`, the default**: the latest standard. A text of RFC 7159, RFC 7158 or either edition of ECMA-404 is a text of this profile, and the book says so; no profile repeats it.
- **`rfc_4627`**: an object or an array at the top, nothing else differs. Still relevant: a consumer that was written to it relies on the first character.

**What the text settles**
- **Strict.** ECMA-404 §2: "A conforming processor of JSON texts should not accept any inputs that are not conforming JSON texts." RFC 8259 §9 permits extensions ("MAY"); there are none here.
- **A lone surrogate, `"\uDEAD"`, is ACCEPTED.** RFC 8259 §8.2: the ABNF "allows member names and string values to contain bit sequences that cannot encode Unicode characters", and §9: a parser "MUST accept all texts that conform to the JSON grammar". (This file said the contrary until today.) How the tree shows it is decided in `.2`.
- **A byte order mark in front** is not in the grammar; §8.1 lets a parser ignore it ("MAY"). Refused, after the sentence of ECMA-404 above.
- **Two members of one name** are accepted: §4 says names "SHOULD be unique", which binds no parser.
- **The encoding is UTF-8** (§8.1); bytes that are no UTF-8 are refused before the parse.
- **Depth and size** may be limited by an implementation (§9). Here the host's stack sets the depth, and the book gives the figures.

## Known gap map (pre-audit reading of `grammars/json.ebnf`, 48 lines)

- Strings `/"[^"]*"/`: NO escapes (under-accept: `"a\"b"` truncates; `\uXXXX`
  absent) + raw control chars accepted (over-accept vs RFC §7).
- Numbers `/-?[0-9]+(\.[0-9]+)?/`: NO exponent (under-accept: `1e10`, `1E+5`)
  + leading zeros accepted (over-accept vs RFC §6: `int = zero / digit1-9 *DIGIT`).
- Whitespace `\s`: PCRE2 `\s` ⊃ RFC ws (over-accept: `\f`/`\v` as separators;
  RFC §2 allows only %x20 / %x09 / %x0A / %x0D).
- Structure (object/array/pair recursion, top-level any-value) looks RFC-shaped;
  to be confirmed by the `.1` matrix.

## Leaves

### `.1` — Tools-first conformance audit (read-only)

- Status: `done` (2026-12-17, `PGEN-JSON-RFC8259-0003`). The verdicts are the standards' own, written before any parser was asked
  ([[feedback_corpus_expected_from_spec_not_fix]]): `rust/test_data/json_conformance/standard_rows.tsv`, 264 texts, each with its verdict under
  RFC 8259 / ECMA-404 and under RFC 4627. `docs/tasks/artifacts/json_rfc8259/read_the_rows.py` gives them to a built parser.
- **Measured on the parser of release `PGEN-REGEX-PCRE2-0103`** (`--no-profiles --show`): `JSON-ROWS: standard=rfc_8259 profile=none rows=264 right=197 refused_wrongly=25 accepted_wrongly=42`.

  | Section of RFC 8259 | right | refused, the standard accepts | accepted, the standard refuses |
  | --- | --- | --- | --- |
  | 2, the text and its white space | 33 | 0 | 9: a form feed, a vertical tab, a no-break space and other Unicode blanks between tokens; a byte order mark |
  | 3, values | 18 | 0 | 0 |
  | 4, objects | 21 | 0 | 0 |
  | 5, arrays | 13 | 0 | 0 |
  | 6, numbers | 50 | 24: every exponent | 4: a leading zero |
  | 7, strings | 45 | 1: an escaped quote | 29: a raw control character (8), an escape the standard does not have (11), a `\u` without four hexadecimal digits (9), a string left open by a backslash (1) |
  | 8.2, strings that encode no Unicode text | 5 | 0 | 0 |
  | ECMA-404 clause 2, nothing that does not conform | 12 | 0 | 0 |

- **A second set, of another maker.** The 36 texts of json.org's `JSON_checker`, and one of simplejson, as CPython's own test suite carries
  them (`read_json_checker.py`; nothing of them is kept here): this parser gives 28 of 37 the verdict of RFC 8259. The draft grammar of `.2`, read by the interpreter, gives all 37 theirs, under both profiles.
  With JSONTestSuite that makes two recognized suites, which is what `EXTERNAL-CORPUS.2d` asked for.
- **What `.2` has to repair**: the number, the string and the white space. The shape of objects and arrays is right. The byte order mark is
  the file reader's doing, not the grammar's.

### `.2` — DESIGN

- Status: `done` (2026-12-17, `PGEN-JSON-RFC8259-0004`). What was decided, each with its reason:
  - **Two profiles in one grammar**, `rfc_8259` (the default) and `rfc_4627`. Two rules stand under the entry, `any_value` and `structured_value`, each open in one profile, so no text is read twice.
  - **Lists are repetitions**, `value ("," value)*`, and the tree carries them flat. They were recursions: a list of N items was N levels deep, in the parse and in the tree (`[head, [tail...]]`).
  - **A string and a number are their spelling**, the string with its quotation marks, without the blanks around them, which the old tokens carried. A lone surrogate is a text of the
    standard and has no Rust string, so the parser hands over the spelling and leaves the decoding to the reader of the tree.
  - **White space is declared** (`@whitespace_characters`), no longer written into every token.
  - **The encoding of a file is declared** (`@source_encoding`, `.6`): the reader of files decoded Latin-1 and UTF-16 for every language, and §8.1 wants UTF-8.

### `.3`, `.4`, `.5` — the grammar, the standing gate, the books

- Status: `done` (2026-12-17, `PGEN-JSON-RFC8259-0005`, JSON parser release `1.0.0`, integration contract `1.0.0`, AST-dump schema `1`). Ledger `JSON-0002` to `JSON-0006`.
- **The standing gate**: `make -C rust json_conformance_gate`, two tests of `rust/src/families/json.rs`: every row of the bank under both profiles, and the 318 files of JSONTestSuite as their names say. The library suite runs both at every push.

#### Acceptance Checklist (enforced) — `.3`, `.4`, `.5`
- [x] **REPRODUCE / ISSUE** — `read_the_rows.py PROBE --no-profiles --show` on the release before: 197 of 264 texts get the verdict of the standard, 25 JSON texts are refused and 42 that are none are accepted (`.1`). JSONTestSuite: 163 of 188 refused that must be.
- [x] **ROOT CAUSE (WHY + WHERE)** — `grammars/json.ebnf`, which called itself simplified: `string := /\s*"[^"]*"\s*/` knows no escape and takes raw control characters, `number := /\s*-?[0-9]+(\.[0-9]+)?\s*/` knows no exponent and takes leading
  zeros, and `\s` is wider than the four characters of §2. The list rules recur, so a list of N items is N levels. The old probe refuses `[1e1]` and `["a\"b"]` with `furthest_position=1`: the array is open, and its first element is no value.
- [x] **FIX** — EBNF tier: the grammar alone, 16 rules after the productions of RFC 8259. No engine byte.
- [x] **ADDRESSED (verified)** — `read_the_rows.py` on the built parser: 264 of 264 right under `rfc_8259` and 264 of 264 under `rfc_4627`. `read_json_checker.py`: 37 of 37 under both profiles. `json_conformance_gate`: 528 verdicts of the bank and 318 files, none wrong. `json_against_reference.py`, the verdict and the value against Python's reader on random texts: 120,000 texts of three kinds and both profiles, no verdict and no value differs. Certificate at seeds 0, 7 and 42 under both profiles: total=15 proof=0 witness=15 UNKNOWN=0 fully_certified=true (sample_parse_failures=0).
- [x] **NO REGRESSION** — the other ten generated parsers are byte-identical (`cmp`); the library suite reads 1,593 passed, none failed, 38 ignored, with `interpreter_is_byte_identical_to_the_json_registry_parser` among them. The texts the parser before read rightly are read as before; the tree is new, schema `1`, the first that is published
- [x] **LOCKSTEP** — the json book, the platform book, the contract, the ledger, the done-bar register, the two recognized suites' pages, `CHANGES.md`, `docs/TASK_TREE.md`, `MEMORY.md`.

### `.7` — Time and memory of a deep text

- Status: `done` (2026-12-17, with `.3`). The parser keeps, for a rule it may ask twice at one place, a copy of all that the rule wrote (`ENGINE-UNIVERSAL-SERVICES.163`). The old list rules called themselves, so each copy held the rest of the
  list and a text cost the square of its length and of its depth. In the new grammar a value is built before the list around it is remembered, and the copy holds one word for it.
  Read on this release: 1,000 nested arrays 39 MB, 2,000 74 MB, 4,000 143 MB, 8,000 279 MB (debug build; the parser before: 100 MB for 1,000 and 366 for 2,000, release build). A long list: 10,000 numbers 0.05 s and 21 MB, 160,000 (1.76 MB) 0.65 s and 250 MB; the parser before took 2.5 GB for the 10,000. Ledger `JSON-0006`.

### `.6` — A grammar says which encodings its files may have: `@source_encoding`

- Status: `done` (2026-12-17, `PGEN-JSON-RFC8259-0004`). Opened by `.2`, ENGINE tier, neutral: the engine knows no language's encoding, the grammar names a subset of the reader's steps (`utf_8`, `utf_8_bom`, `utf_16`, `iso_8859_1`).
  A grammar that declares none is read as before, and the generator writes no byte for it.

#### Acceptance Checklist (enforced) — `.6`
- [x] **REPRODUCE / ISSUE** — on the released probe, a file that holds the byte `FF` between two quotation marks is accepted as JSON, and so is one that begins with a byte order mark (`parseability_probe --parse json`, return code 0).
- [x] **ROOT CAUSE (WHY + WHERE)** — `decode_source_bytes` (`rust/src/source_text.rs`) has one ladder for every language (mark, UTF-8, UTF-16, Latin-1), chosen for the hardware languages, whose files are often Latin-1; no
  grammar could say otherwise: of the sources that `git ls-files 'rust/src/**.rs'` lists, that file alone decodes bytes, and the registry of directives (`semantic_directive_registry.rs`) had no name for an encoding. The probe says it on the accepted file: `source-encoding: … decoded as iso-8859-1 (first non-UTF-8 byte at file offset 2)`, so the parser reads `ÿ`, which the file does not hold.
- [x] **FIX** — `@source_encoding`, compiled by `rust/src/ast_pipeline/source_encoding.rs`, carried in the parser's compiled annotations, asked by every reader of files: the two probes, the interpreter's host, the harness's generated probe.
- [x] **ADDRESSED (verified)** — the same two files on the new build: the one with the byte `FF` is refused before the parse, "file is not valid UTF-8 (first invalid byte at file offset 2), and the grammar declares that a file of the language is UTF-8", and the one with a byte order mark is refused by the grammar, which is handed the mark. A declared name the engine does not know, an empty list and a value that is no list are errors of the generator. Tests: `a_language_that_is_utf_8_alone_refuses_other_bytes_and_keeps_the_mark`, `each_step_is_allowed_by_its_own_name`, `a_language_that_declares_nothing_is_read_as_before`
- [x] **NO REGRESSION** — no generated parser moves: all eleven come out byte-identical (`cmp`), the JSON parser of the grammar before among them, so no verdict and no tree can move by the directive. The readers of files are the part that changed, and a language that declares nothing is read as before. The library suite, run with this and with `.3` together: 1,593 passed, none failed, 38 ignored
- [x] **LOCKSTEP** — the annotation specification, the steering matrix, the platform book with an example, the EBNF book.

### `.8` — The family's status gate, and the claim `Done`

- Status: `done` (2026-12-17, `PGEN-JSON-RFC8259-0007`). **The gate computes `Done`.** JSON is the first family that reaches it.
- `json_conformance_gate` reads the two banks through the built probe, in 11 s where the test run took 217 s, and writes a summary; the register names it as the family's leg 3. `json_parser_family_status_gate` computes
  the status from six criteria and fails when the register claims another. `sota_exit_gate` needs it, so every full CI run computes it.
- `scripts/acceptance_boundary.py` puts the contract's table of texts and verdicts to the parser (`DONE-BAR.5d`): 40 texts, 80 verdicts.
- `rust/scripts/lib/family_generator_closure.py` reads leg 1 for any grammar, the profiles named by the caller: samples, coverage and certificate, and no branch that every profile closes. The next family's gate takes it as it is.

#### Acceptance Checklist (enforced) — `.8`
- [x] **REPRODUCE / ISSUE** — `bash scripts/report_family_status.sh json`: "no family-status gate computes this family's closure at all", leg 1 `UNPROVEN`, leg 2 `UNMET`, leg 3 `UNMET`, for a parser that passes the official suite whole.
- [x] **ROOT CAUSE (WHY + WHERE)** — WHERE `done_bar_family_register_v0.json`, `leg3_surface: null`, and `rust/scripts/`: `git ls-files 'rust/scripts/*_parser_family_status_gate.sh'` lists regex, SystemVerilog and VHDL, none for JSON. WHY: the family had no
  release before `1.0.0`. The proofs themselves hold: `CERTIFICATE-COVERAGE: grammar='json' … total=15 proof=0 witness=15 UNKNOWN=0 fully_certified=true (sample_parse_failures=0`, seeds 0, 7 and 42, both profiles.
- [x] **FIX** — OPS tier: two gates, one reader, three registers. No grammar, engine or parser byte.
- [x] **ADDRESSED (verified)** — the gate on today's tools: `json_status: Done`, `json_unmet_closure_criteria_count: 0`; with the parser of the release before in its place: `In Progress`, the rows and leg 3 unmet; with the old claim in the register it computes `Done` and
  fails on the difference. `GENERATOR-CLOSURE-SELF-TEST: PASSED arms=14`, `ACCEPTANCE-BOUNDARY-SELF-TEST: PASSED arms=18`.
- [x] **NO REGRESSION** — no emission source and no generated file is among the files changed, so every generated parser stays byte-identical; the library suite still runs both banks.
- [x] **LOCKSTEP** — the platform book (*Roadmap and Live Status*, *Parser Families*, *Quality and Closure Model*), the JSON book, the contract, `CHANGES.md`.
- [x] **NEUTRALITY TIER** — N/A: no engine capability. The reader of leg 1 names no grammar.

### `.9` — The suite's counts on the status page

- Status: `todo` (opened 2026-12-17 by `.8`). The family's status page says that a corpus is wired and shows no count, because the page's reader knows three shapes of census and JSON's is a fourth, a suite whose file names are the verdicts. The numbers stand in
  *Conformance* of the JSON book. After `ENGINE-UNIVERSAL-SERVICES.163`.

## Acceptance Criteria (tree)

1. The grammar's accepted language equals RFC 8259/ECMA-404 on the locked
   conformance matrices (both directions), expecteds spec-derived.
2. Cert `fully_certified` (UNKNOWN=0, spf=0, seeds 0/7/42) at the new census.
3. All other grammars/parsers byte-inert; all standing gates green.
4. Honest boundaries (if any — e.g. lone-surrogate handling) DOCUMENTED in the
   book + contract, never silent.
5. Every slice tool-backed WHY+WHERE + measured before→after in its leaf.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `JSON-RFC8259.1` (conformance audit) | `done` 2026-12-17 | 264 rows from the standards, 197 right. |
| — | `.2` DESIGN, `.6` (`@source_encoding`) | `done` 2026-12-17 | The grammar can say that a file is UTF-8. |
| — | `.3`, `.4`, `.5` | `done` 2026-12-17 | JSON `1.0.0`: the whole standard, held by `json_conformance_gate`. |
| — | `.7` (time and memory of a deep text) | `done` 2026-12-17 | Both grow with the length and the depth, no longer with their square. |
| — | `.8` (status gate, the claim `Done`) | `done` 2026-12-17 | Computed from six criteria, at every full CI run. |
| 1 | `.9` (the suite's counts on the status page) | `todo` | The page says a corpus is wired and shows no count. |

## Log

- `2026-07-22` (session #189): Tree created on the director's verbatim
  commitment ([[project_json_rfc8259_full_standard_commitment]]). Pre-audit
  gap reading banked above (strings/numbers/whitespace, both fidelity
  directions).
- `2026-07-22` (same session, director, verbatim): "Do not switch to the JSON
  full support yet. Log the decision in a task-tree then move on." ⇒ tree
  PARKED at creation; no leaf opened; resumes only on an explicit director GO.
- `2026-12-16` (`PGEN-JSON-RFC8259-0002`): the director raised the full-standard parser again and asked for a view. The view given: worth doing, right after the release of regex
  `1.1.121`, before a new language. The tree stays PARKED until an explicit GO. Read for the answer, on the released parsers (`parseability_probe --parse json`):
  - 37 small texts whose verdict RFC 8259 fixes: 25 right, 12 wrong. Refused: an exponent, alone (`1E+2`) and in an object (`2.5e-3`), and a string with escapes. Accepted: `01`, a raw tab
    and a raw newline in a string, `"\x41"`, `"\u12"`, a block comment, a line comment, a form feed and a no-break space as white space.
  - ⚠️ **Time grows with the square of the length of an array, not recorded before.** Records of one shape: 61 kB 0.23 s, 125 kB 0.84 s, 254 kB 3.17 s, 513 kB 13.13 s. A flat array of 1,000, 4,000
    and 16,000 ones: 0.04, 0.43 and 6.12 s. Nested arrays: 10,000 in 7.18 s, 20,000 in 33.8 s, and 100,000 opening brackets (two
    must-reject shapes of the suite) gave no verdict in 50 s; none ended the process. The cause is not attributed: the list rules recur (`elements := value "," elements`) and their
    annotation copies the rest of the list at each item, which is the first thing to test. It is a step of its own AFTER `.4`: the director, the same day, *"For all PGEN parsers, it is functionality
    first, and speed second with functionality locked."* The standard first (`.2`, `.3`), held by the conformance gate in both directions (`.4`), then the time, with every verdict and tree unchanged.
  - An RFC 8259 form of the grammar exists in the history: `050b4cb2e` (2026-06-08), 95 of 95 must-accept and 181 of 188 must-reject files of `json_corpus_bundle/`, taken back the same day by
    `580601673` so that the full parser be done later. `.2` starts from it. Its list rules are the same ones.
- `2026-12-16`, ~21:30, the director, verbatim: *"the JSON parser (EBNF) shall capture, implement the whole and latest JSON standard in priority and known previous standard if they are still relevant using
  @profile... As all PGEN parsers, the JSON parser shall be sota, signoff, production-grade and shall 100% stick the standard(s)."* ⇒ **the GO.** The standards were read the same hour, see above. The
  comments that the engine let through are gone already (`ENGINE-UNIVERSAL-SERVICES.161`, ledger `JSON-0001`): of the 188 must-reject files of `json_corpus_bundle/` 163 are refused, 158 before.
  Production-grade includes the time: an array's cost still grows with the square of its length, so the tree closes with that repaired, after `.4`.
- `2026-12-16`, 21:32, scratch work while the shared release was regenerating (no tracked grammar touched): a draft of 14 rules, one for each production of RFC 8259, both profiles declared, read with the
  generator's interpreter over the 318 files of `json_corpus_bundle/`. `rfc_8259`: **95 of 95 must-accept accepted, 188 of 188 must-reject refused**. `rfc_4627`: 188 of 188 refused, and 87 of 95 accepted;
  the eight others are a string, a number or a literal name alone, which is the one difference of that standard. It is the interpreter's reading, not the generated parser's. The list rules are written as
  repetitions (`value ("," value)*`), so the copy of the rest of a list at each item, the suspected cause of the square growth, is not in it. Draft: `rust/target/routed_in_5/g24/json_std/g/json.ebnf`.
  - ⚠️ **To settle in `.2`: the file reader.** 13 of the suite's 35 implementation-defined files are no UTF-8, and 11 of them are accepted, because the command line's reader of a source file decodes other encodings and
    takes a byte order mark away before the parser sees the text. The library takes a Rust string, which is UTF-8 by its type. RFC 8259 §8.1 asks for UTF-8; the reader serves the hardware languages,
    whose files are often Latin-1. A JSON file that is no UTF-8 is to be refused with its byte position.
  - **269 texts written from the standard**, clause by clause, each with its verdict under both profiles (117 JSON texts of RFC 8259, 34 of them no text of RFC 4627, and 152 that are none). Two readers
    of other makers, Python's `json` and Node's `JSON.parse`, give the same verdict on every one. The draft gives 268 under each profile; the one left is the byte order mark, which the command line's
    reader takes away. They are the rows of the gate `.4`: `rust/target/routed_in_5/g24/json_std/rows.py`, to be moved to `docs/tasks/artifacts/json_rfc8259/` with `.1`.
- `2026-12-17` (`PGEN-JSON-RFC8259-0003`): `.1` done. The rows moved from scratch into the tree, 264 of them: five of the 269 stood there twice. The parser of the release gives 197 the verdict of the
  standard, refuses 25 that are JSON and accepts 42 that are not.
- `2026-12-17` (`PGEN-JSON-RFC8259-0004`): `.2` written down and `.6` done: a grammar says which encodings its files may have. No generated parser moves.
- `2026-12-17` (`PGEN-JSON-RFC8259-0005`): `.3`, `.4` and `.5` done in one commit, JSON `1.0.0`. The grammar is the whole standard, the gate holds it in both directions, and the family has a release identity and a contract of its own.
