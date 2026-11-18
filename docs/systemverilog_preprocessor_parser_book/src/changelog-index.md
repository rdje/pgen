# Changelog Index

This chapter is an index — pointers into the documents that carry the full changelog detail, plus the short list of releases relevant to this book. Use it to find what changed in a given release.

## Where the canonical changelogs live

| Source | Granularity | Purpose |
|---|---|---|
| `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md` | Per-release shape change | **The authoritative contract.** Its "Schema Versioning" table and per-release Highlights sections list the AST shape changes consumers care about, and its "Known Defects" section records released-parser defects. Where this book and the contract disagree, the contract wins. |
| `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` | Per-bug | The canonical per-bug tracker. When a defect is accepted (whether downstream-reported or internally surfaced), the ledger row records the reproducer, root cause, fix proof, and the parser release it was fixed in. Carries `SVPP-0001` (status `Released`, fixed in `1.0.2` / schema `2`), `SVPP-0002` (status `Released`, fixed in `1.0.4`, AST-dump schema **unchanged** `3` — the macro body/default content rules were not comment-aware, so valid SV with a backtick inside a block comment in a macro body/default was wrongly rejected; see "Resolved defects" below), and `SVPP-0003` (status `Released`, fixed in `1.0.6`, AST-dump schema **unchanged** `4` — its direct sibling: the `` `ifdef``/`` `elsif`` condition content rule `condition_text` was not comment-aware, so a condition holding a block comment with an operator char inside it was wrongly rejected and the enclosing `pp_conditional` could not close; `GRAMMAR-WELLFORMED.H.5.5`). The `1.0.3` POST-SV-AUDIT `macro_formals` Category-A fix is **not** in this ledger — it is a deliberate audit-driven AST-shape correction (no `<invalid_sequence_access>`, no crash), tracked via `docs/POST_SV_AUDIT_LEDGER.md` and the schema-`3` Highlights instead. |
| `CHANGES.md` (root) | Per-release | Human-readable summary of all repository changes, sv_preprocessor among them. |
| Git tags + commit log | Commit-by-commit | The most granular source — use for diffs once you know which release to inspect. |

When investigating "what changed and why," start with the contract document, drop down to the bug ledger for specific accepted bugs, and fall back to git for diffs.

## Why this index is short by design

The main SystemVerilog parser's changelog index is long because its return-annotation campaign landed rule-by-rule across 115 slices, each bumping the schema version and getting its own row. **The sv_preprocessor parser is different: it has a small, line-oriented directive grammar that was typed in a single comprehensive slice — SVPP-Slice-1 — plus a follow-up correctness fix (`SVPP-0001`, release `1.0.2` / schema `2`), a POST-SV-AUDIT Category-A shape correction (`macro_formals`, release `1.0.3` / schema `3`), a schema-neutral macro-comment correctness fix (`SVPP-0002`, release `1.0.4`, schema **stays** `3`), the `condition_text -> $text` annotation (release `1.0.5` / schema `4`, `GRAMMAR-WELLFORMED.H.5.1.3.2`), and a schema-neutral condition-comment correctness fix (`SVPP-0003`, release `1.0.6`, schema **stays** `4`, `GRAMMAR-WELLFORMED.H.5.5`), so the sv_preprocessor schema timeline has a short list of entries (`SVPP-0002`/`1.0.4` and `SVPP-0003`/`1.0.6` are release bumps with no new schema row — schema `3` spans `1.0.3`–`1.0.4`, schema `4` spans `1.0.5`–`1.0.6`).** This is the intended state, not an incomplete index. Subsequent shape-affecting slices, if any, will each add a contract Highlights section, a [Schema Versioning](schema-versioning.md) row, and an entry below.

## Releases relevant to this book

This book is **live** and tracks current main HEAD. The schema entries below mirror the "Schema Versioning" table in `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md`; the contract is authoritative for the live state. The newest release is the first entry below. A release that does not change the AST-dump schema shares its schema row with the release before it.

### Release 1.0.23 — an escaped name before a continuation (schema `13`)

Landed 2026-11-18 (leaves `SV-CORPUS-GRAD.13c.2v.58`, `.13c.2v.55`, `.13c.2v.60` and `.13c.2v.61`; ledger `SVPP-0055`, `SVPP-0051`, `SVPP-0056`, `SVPP-0057`).

- **Release:** parser release `1.0.23`, contract `1.0.23`, AST-dump schema `13`. [Preprocessing service](preprocessing-service.md) `1.1.5`. Four defects closed, two of them found on the way; one from before is open.
- **One term.** A [*line continuation*](glossary.md#line-continuation) is a backslash immediately before a line end in a macro's definition: the macro goes on on the next line. Release `1.0.22` decided that such a backslash continues the line wherever it stands.
- **What was wrong, in four groups.**
  - *An escaped name before a continuation* (`SVPP-0055`). An escaped identifier is a backslash, any characters, then white space. The parser read the characters up to white space, so in `` `define M `\a\ `` at a line's end the name was `\a\` and the macro ended at that line. The same for the macro's own name (`` `define \a\ ``). The service's default reader then refused a legal text.
  - *An escaped usage inside a macro string* (`SVPP-0056`). A macro string is the text between two `` `" `` tokens; a macro used inside it is expanded. With an escaped name it was not: `` `"`\a p`" `` kept `` `\a `` as written, inside the string, and nothing said so.
  - *A backslash at a line's end inside a formal list* (`SVPP-0057`). A formal list may run over lines, and a backslash there is a character. The service's default reader dropped it: a default value written `\a\` became `\a`.
  - *The column after a cut line* (`SVPP-0051`). Where the service cuts a line in two (after a `*/` that closes a comment opened on an earlier line, after a directive that shares its line with text, after the `"""` that closes a string opened earlier), it mapped the rest to columns counted from 1.
- **What changed in the tree.** An escaped name that a backslash and a line end follow directly is without that backslash, and the define continues. That is why the schema number moved. No corpus file's tree changes: no corpus define writes such a name.
- **What a consumer does.** Pin `1.0.23` and schema `13`. If you only use the pipeline, no corpus verdict and no corpus text changes. If you read the source map, a position after a cut line now names the column it stands at.
- **What keeps it true.** The [standing test](glossary.md#readers-differential) that reads every short text three ways, with one more class that must read 0. Four new tests of both readers, and five new bank cases.
- **A count that was wrong.** The open entry said three texts per edition. Reading every row of the class beside it found sixteen more: legal texts that the default reader refused, which that class had counted as the older reader's leniency.
- **What is still open.** One entry from release `1.0.21` (`SVPP-0052`): a macro string that the service finds across a line end. It is the next release's, and the label of the family stays `Mostly Done` until it is closed.

### Release 1.0.22 — a backslash in a macro's text, and an escaped identifier wherever it stands (schema `12`)

Landed 2026-11-17 (leaf `SV-CORPUS-GRAD.13c.2v.54`; ledger `SVPP-0049`, `SVPP-0050`, `SVPP-0053`, `SVPP-0054`).

- **Release:** parser release `1.0.22`, contract `1.0.22`, AST-dump schema `12`. [Preprocessing service](preprocessing-service.md) `1.1.4`. Four defects closed; one found on the way is open, beside two from before.
- **Two terms.** An *escaped identifier* is SystemVerilog's way to write a name that holds any character: a backslash, the characters, then white space (`\bus+index`). A [*line continuation*](glossary.md#line-continuation) is a backslash immediately before a line end in a macro's definition: the macro goes on on the next line.
- **What was wrong, in four groups.**
  - *A string continued over a line in a macro.* The parser's tree cut it at the line end and read its later lines as ordinary macro text: a parenthesis or a comma there became a piece of its own (`SVPP-0049`). What the macro expanded to was right.
  - *A backslash in a macro's text.* After two backslashes at a line's end the parser's tree ended the macro and the service's older reader continued it. A quotation mark, `//` or `/*` written right after a backslash was read as a string's start or a comment's, so `` `define A(x) wire \"x\" ; `` was refused and `` `define B wire \a//b ; `` lost the end of its line (`SVPP-0050`). And where a `//` comment in a macro ended in a backslash followed by white space, which continues nothing, the service cut the comment and wrote a stray backslash into what the macro expanded to.
  - *An escaped identifier as an argument.* `` `M(\p//q ) `` passed the name `\p`: the rest was cut as a comment, and nothing said so (`SVPP-0053`).
  - *An escaped identifier in ordinary source.* ``wire \a"b ; wire c = `M ;`` was refused with "an internal expansion gap, please report it": the quotation mark inside the name was taken for a string's start and the macro after it was never expanded. With `//` in the name the same; with `/*` the older reader took the following lines for a comment (`SVPP-0054`).
- **The decision.** Two sentences of the standard. A macro's text ends at the first line end that no backslash immediately precedes: so a backslash before a line end continues the line wherever it stands, after another backslash too. And an escaped identifier holds any printable character up to white space: so nothing inside it starts a string or a comment. In a macro's text the name also ends at a backtick that begins a token, and an argument's name inside it is replaced, which is how code in use builds such names. The two reference tools disagree with each other on these texts (the contract has the readings); neither follows both sentences.
- **What changed in the tree.** A string continued over a line is one `text` fragment. A define line that ends in two backslashes continues. That is why the schema number moved. No corpus file's tree changes: the corpus has one define with such a string, and it stands in a file the parser refuses earlier, for another reason.
- **What a consumer does.** Pin `1.0.22` and schema `12`. If your code walks a define's fragments, a continued string is one fragment now. If you only use the pipeline, no corpus verdict changes and one corpus file's expanded text does: Surelog's `tests/TestMacros/macros.v` loses the stray backslash above (the parser refuses that file a few lines earlier, before and after). A file of yours that puts a quotation mark or a comment opener inside an escaped identifier is read now.
- **What keeps it true.** The [standing test](glossary.md#readers-differential) that reads every short text three ways. The classes this release closed read 0 there, and five new tests hold the texts above under both readers.
- **What is still open.** One shape found on the way (`SVPP-0055`): a macro usage with an escaped name that ends in a backslash at the line's end. And two from release `1.0.21`: the source map's column after a cut line (`SVPP-0051`), and a macro string that the service finds across a line end (`SVPP-0052`), which was planned for this release and is not in it. It needs the service to remember which line ends a backslash preceded, through the whole expansion; the leaf has the three ways to do that.

### Release 1.0.21 — a macro's text is read by its tokens (schema `11`)

Landed 2026-11-17 (leaves `SV-CORPUS-GRAD.13c.2v.50`, `.13c.2v.52` and `.13c.2v.53`; ledger `SVPP-0040`, `SVPP-0041`, `SVPP-0043` to `SVPP-0048`).

- **Release:** parser release `1.0.21`, contract `1.0.21`, AST-dump schema `11`. [Preprocessing service](preprocessing-service.md) `1.1.3`. Eight defects closed; four found on the way are open.
- **Three terms.** A *triple-quoted string* is the 2023 edition's string form that opens and closes with three quotation marks and may run over several lines. A [*macro string*](glossary.md#macro-string) is the text between two `` `" `` in a macro's definition: the macro builds a string from it, with its arguments put in. A *paste* is the token ``` `` ```, which joins the text on its two sides.
- **What was wrong, in four groups.**
  - *The 2023 string in a macro.* The standard's own example, a macro whose text is a triple-quoted string over five lines, was refused. Where such a string held a quotation mark, an argument was put inside the string and nothing said so (`SVPP-0040`, `SVPP-0041`).
  - *A macro string.* When it ran over two lines, a `//` comment written after it became part of the macro, and every use of the macro commented out the rest of its line (`SVPP-0043`). The same happened after a `` `" `` that nothing closed, and after a paste that stood before a quotation mark (`SVPP-0046`). And for `//` inside a macro string the parser's tree said "comment" where the service said "part of the string" (`SVPP-0044`).
  - *Putting an argument in.* An argument was written into a block comment that named it; if the argument held `*/`, the comment ended there and the file was refused (`SVPP-0047`). After the string `` "`" `` no argument was put in at all, silently (`SVPP-0048`).
  - *After a usage over several lines.* The older of the service's two readers could take the following lines for comment text and refuse a legal file; both readers could expand a usage written inside a comment (`SVPP-0045`).
- **The decision on `//` inside a macro string.** It is part of the string. The standard says the `` `" `` token changes a quotation mark's meaning in three ways (the mark is kept, arguments are put in, macros inside are expanded), "to allow string literals to be constructed from macro arguments". It names no fourth change, so the text between the two tokens is the body of a string, and `//` in a string is no comment. Code in everyday use relies on it. The parser's tree now reads it so, as the service always did.
- **What changed in the tree.** Inside a macro string, `//` and `/*` are text. Under the 2023 edition `` `""" `` is one fragment of a new kind, `triple_stringize`, and a triple-quoted string in a macro's text is one piece. That is why the schema number moved. No file of the corpus holds any of these shapes.
- **What a consumer does.** Pin `1.0.21` and schema `11`. If your code switches on a fragment's kind, add `triple_stringize`. If you only use the pipeline, no verdict moves but one: one corpus file is refused one step earlier, by the preprocessor instead of the parser. Under the 2017 edition the expanded text of 214 corpus files differs, inside block comments only (the argument is no longer written into a comment). A byte offset into the expanded text that you stored for such a file may be stale; the source line and column it maps to are the same.
- **What keeps it true.** A new [standing test](glossary.md#readers-differential) gives every short text to the service's two readers and to the parser's tree and compares the three. It runs at every build of the family.
- **What is still open.** Two differences that this test found and that this release does not close (`SVPP-0049`, `SVPP-0050`): how the tree reads the later lines of a string continued over a line inside a macro, and what follows a backslash outside a string. Neither changes what a macro expands to under the default reader. They are the next release. A third was found by comparing the service's text on every corpus file before and after (`SVPP-0051`): where the service cuts a line in two, its source map counts the columns of the second part from 1. No expanded text changes, and it has its own leaf. A fourth was found after the second stop below (`SVPP-0052`): inside one define whose text runs over lines without a backslash (through a block comment or a triple-quoted string, 2023 edition), the service can read a macro string where this parser's tree holds two separate `` `" `` tokens. The tree is the standard's reading. No file of the corpus has the shape.
- **Three stops on the way. The first:** the release chain's first run stopped 1 h 09 min in. The [certificate](glossary.md#certificate-proof--witness--unknown) was whole at 31 of its 32 seeds: at seed 20 the rule that reads a block comment crossing a line in macro text had no witness.
  - *The rule is live.* The other 31 seeds witness it, and at seed 20 the two profile configurations do.
  - *What happened.* A [probe](glossary.md#probe-of-the-certificate-and-a-missed-probe) writes the text the grammar puts before the rule, then the rule. Before this comment the grammar puts a piece of macro text, drawn at random. Where the draw held a `//`, the parser read the forced comment as the rest of that `//` comment, as it should. About half the probes missed this way, and seed 20 lost all ten.
  - *It is not new.* Over 128 seeds the released grammar's probes of the rule miss about as often (117 of 265, against 151 of 317 on this release's first build), by the same two forms. One of its runs found its witness at the tenth and last probe.
  - *What changed.* In the two rules that read a run of macro text, the lone slash now stands first. A probe writes one `/` before the comment, and every probe of the rule finds its witness at the first attempt (176 of 176 over 128 seeds on the release's grammar, all 128 fully certified). The two alternatives start on no common character, so no text is read another way: the fifth candidate's trees equal the fourth's on the bank and on the corpus.
  - *What keeps it from costing an hour again.* The chain now reads the certificate right after its debug build, before any long step. It takes about four minutes.
  - The numbers and the instruments are in `docs/tasks/artifacts/sv_corpus_grad/cert_probe_misses/`.
- **The second stop.** The chain's second run stopped 2 h 36 min in. Its round trip read twelve [joined files](glossary.md#joined-file-of-generated-samples) under the 2023 edition and one was refused, though each of the file's 4,000 texts had been accepted alone.
  - *The text.* Text 1,213 of that file was refused when text 1,207 stood before it. The smallest text of the same shape is `` `define M `" /*"*/ """G""" ``, then an `` `ifdef `` line, then `` `define N `""" a `""" `" ``, then `` `else `` and `` `endif ``. Alone, the first line is a whole define. With the other lines below it, the parser read one define over the first three lines, and the `` `else `` had no `` `ifdef ``.
  - *Why.* Inside a [macro string](glossary.md#macro-string) a comment is no comment, so the quotation mark in `/*"*/` opened a string. That left the three quotation marks after `G` opening a triple-quoted string, which the grammar let run over lines. The parser looked for its end through the rest of the file, found three quotation marks two lines down and a `` `" `` after them, and closed the macro string there.
  - *The decision.* A macro string closes on its line; a backslash at a line's end continues the line. The standard says a quoted string is contained in a single line unless a backslash precedes the line end (§5.9), and a macro string builds a quoted string; of the 2023 token `` `""" `` it says in words that a line end terminates the macro. So a triple-quoted string that crosses a line stands in no macro string: the `` `" `` before it is one token, and the string belongs to the macro's text, where it may cross lines.
  - *Never released.* Release `1.0.20` reads the text above as `1.0.21` now does. The reading that stopped the chain existed only on this release's first two builds.
  - *What keeps it true.* A new test puts another define after every short define and requires the first to keep its lines. On the second build it failed for 93 of 887 and 34 of 1,576 defines of two populations under the 2023 edition; it reads 0 of 11,194 now. Four bank cases hold the texts (213 cases). The chain parses each joined file about half an hour in, before its long build.
  - *What the wider test found besides.* The open entry `SVPP-0052` above. And the older of the service's two readers dropped an empty line inside a triple-quoted string that a macro carries over lines; that is fixed in this release, before any release had it.
- **The third stop.** The chain's third run stopped 4 h 27 min in, where it compares every corpus reading with the copy taken before the release. Three [rows had moved](glossary.md#moved-row-of-a-corpus-reading) under the 2017 edition, and the release had not named them.
  - *What moved.* Not a verdict. The three files (three OpenTitan packages) are refused by the parser before and after, at the same source line and column. What moved is the byte of the expanded text at which the refusal stands: by 10, 15 and 18.
  - *Why.* This release no longer writes an argument into a block comment that names the formal (third group above). UVM's `uvm_field_utils_begin(T)` carries the comment `/* Used for referring to type T in field macros */`. A file that uses the macro had its type's name in that comment and has `T` there now, so all text after it stands a few bytes earlier.
  - *It was half known.* The comparison of the service's text on every corpus file had counted the 214 files whose text differs inside block comments. The next question was not asked: which of them does the parser refuse after the first byte that differs? 142 are refused, three after that byte, and they are the three rows.
  - *What changed.* Nothing in the parser and nothing in the service. The comparison learned a second kind of declared row: one whose verdict stands and whose refusal stands at another byte. It accepts such a row only when that byte is the row's one cell that differs; a refusal at another source line, a moved verdict, and a named row that did not move stop the chain as before. The three rows were declared and the run was resumed at the step that stopped. The steps before it stand, since no source moved.
  - *What keeps it from costing a stop again.* `scripts/sv_rekey_mover_text.py` reads one moved row under the previous release's probe and under the new one and says whether the service's text moved, and where. Naming such rows before the chain, from the comparison of the service's text, is owed to the next release (`SV-CORPUS-GRAD.13c.2v.54`).

### Release 1.0.20 — a quotation mark is read by the edition (schema `10`, unchanged)

Landed 2026-11-13 (leaves `SV-CORPUS-GRAD.13c.2v.48` and `.13c.2v.49`; ledger `SVPP-0038`, `SVPP-0039`).

- **Release:** parser release `1.0.20`, contract `1.0.20`. AST-dump schema `10`, unchanged. Preprocessing service `1.1.1`. Two defects closed. Two more were found while it was prepared and are open, so the family's label stays `Mostly Done` (last entry below). No verdict and no tree moved anywhere in the corpus.
- **The rule at stake.** A string literal stays on its line unless a backslash stands right before the line end. The 2023 edition adds a second form, the [triple-quoted string](glossary.md#triple-quoted-string): three quotation marks open it, the next three close it, and it may hold line ends and quotation marks. So three quotation marks in a row mean two things: the opening of one string under the 2023 edition, an empty string and then a quotation mark under the older ones.
- **What was wrong in the service.** The code that finds where a macro's argument list ends (the *scanner*) had one reading for every edition: a string runs from a quotation mark to the next one, whatever lies between. A string that crossed a line end with no backslash closed its list on the next line, and the older reader (`expander=stage`) expanded the usage. The standard and Verilator refuse that text. The scanner now takes the edition (`SVPP-0038`).
- **What was wrong in the parser.** Under the 2023 profiles `x = """3";` was accepted, read as an empty string followed by the string `"3"`. It is refused now: the three quotation marks open a triple-quoted string that nothing closes (`SVPP-0039`). A note of release `1.0.15` said the parser already read it that way. That was true only where a later `"""` closed the string.
- **What else moved, under the 2023 profiles only.** A macro's default value and a directive's parameter read a triple-quoted string as one piece. `` `define M(a = """") a `` is refused (it read as two empty strings). `` `define M(a = """x `` followed by `` y""") a `` is accepted (it was refused): the standard says a line end inside a triple-quoted string does not end a macro definition. In a directive's parameter the string stays on the directive's line, because a directive is one line under that edition.
- **A mistake caught before the release.** The first version of this change let a triple-quoted string cross a line inside a directive's parameter as well. The parser then accepted `` `timescale `T("""a `` followed by `` )""", 1) ``, and the older reader refused it. The standing test did not see it, because it gave the scanner the whole text where the service gives it one line. Running the two readers on the same written texts showed it. The test now gives the scanner that line, and reads a line end in that form too.
- **What a consumer does.** Pin `1.0.20`; schema `10` stays. Under the 2023 profiles a text with three quotation marks in a row that no later three close is refused. No file of the corpus holds one.
- **What keeps it true.** The [standing test](glossary.md#pairs-differential) reads a quotation mark and a line end together: 686,801 strings in twenty-two runs, no difference. A second test runs both readers on written texts. Ten pinned cases in the reproducer bank.
- **Also in this release: the reader of conditionals was checked against the grammar.** The expander reads an `` `ifdef `` … `` `endif `` piece by piece and decides from the text ahead which rule comes next. Those decisions repeat four facts of the grammar ([the reader's copies](glossary.md#readers-copies-of-the-grammar)). A new test asks the grammar's own rule at every such decision. It found one copy wrong: where a keyword ends when a character outside ASCII follows it. No file on disk holds that shape, and on each such text the reader gave up and the grammar's whole reading took over, so nothing was read wrongly. The copy is fixed. Taking those pieces from the grammar, instead of predicting them, was built and clocked: 6 % to 12 % slower. The prediction stays, and the test stays.
- **What is still open.** This release reads three quotation marks by the edition in passthrough text, in an argument list and in a default value. Macro text, and the service's handling of a string outside an argument list, still read one quotation mark at a time. Under the 2023 profiles that goes wrong when a triple-quoted string holds a quotation mark of its own or crosses a line there. The standard's own example, a macro whose text is a four-line triple-quoted string, is refused. `` `define G(b) """a "b" c""" `` with `` `G(ZZ) `` writes `"""a "ZZ" c"""`: the argument was substituted inside a string, which the standard forbids, and nothing reports it. It was found by running the standard's example before this release's chain. No file of the corpus holds such a string (4 of 16,336 files hold three quotation marks in a row at all). Ledger `SVPP-0040` and `SVPP-0041`; leaf `SV-CORPUS-GRAD.13c.2v.50`; release `1.0.21`, the next item of the lane.

- **2026-11-16, preprocessing service `1.1.2`, no release of this parser: a crash closed.** Running the standard's own examples as texts found that a character outside ASCII which stands outside a comment and a string ended the pipeline with a panic: `module m; wire é; endmodule`, or a macro whose text holds an en dash, as one of the standard's examples does. The parser itself read such files; two functions of the service did not. They do now, and a [test](glossary.md#the-service-returns) of the family gives the service 190,256 short texts with such a character and requires each call to return (ledger `SVPP-0042`). The two entries above stay open, and three more were found the same day. Two are about a [macro string](glossary.md#macro-string): a `//` comment after one that runs over two lines stays in the macro's text (ledger `SVPP-0043`), and this parser's tree and the preprocessing service read `//` inside one two ways (ledger `SVPP-0044`). The third: after a usage whose arguments run over several lines, the service asks the wrong text whether a `/* */` comment is open; the older reader can refuse a legal file, and both can expand a usage written inside a comment (ledger `SVPP-0045`). Release `1.0.21` owes all five.

### Release 1.0.19 — a list closes where the preprocessing service closes it (schema `10`)

Landed 2026-11-13 (leaves `SV-CORPUS-GRAD.13c.2v.45`, `.13c.2v.46` and `.13c.2v.47`; ledger `SVPP-0035`, `SVPP-0036`, `SVPP-0037`).

- **Release:** parser release `1.0.19`, contract `1.0.19`. AST-dump schema `10`. Three defects of the tree closed. No verdict and no tree moved anywhere in the corpus.
- **The sentence at stake.** A macro's argument list ends at its `)`. The standard adds that a `)` or a comma does not count when it stands inside a matched pair of parentheses, brackets, braces or double quotes, or inside an escaped identifier (1800 §22.5.1). PGEN reads that sentence twice: in this parser, and in the preprocessing service that expands macros.
- **What was wrong.** The two did not agree on an *opener that nothing closes*: a `[`, a `{` or a `"` with no partner, or a comment that never ends. The service says the list is still open and refuses the text. The parser took the opener as an ordinary character and closed the list at the next `)`. So `` `define T(a = [) a `` came out of the parser as a macro with one argument whose default is `[`, on a text the service refuses (`SVPP-0036`).
- **Two more, found on the way.** Under the 2005 and 2017 editions a list may run over several lines. A list that those editions do not close was read by the 2023 rule instead, and reported (`SVPP-0035`). And a string that continues on the next line after a backslash, which the standard allows, was not read as a string inside such a list (`SVPP-0037`).
- **How far apart they were.** Every string of up to five characters over `( ) [ ] { } , a` was given to both: they parted on 3,978 of 37,448 argument lists and 318 of 4,501 default values. In every one the parser closed a list the service leaves open.
- **What changed in the tree.** Those texts are refused, or read without a list. And one shape moved on valid text, which is why the schema number moved: in a default value, a parenthesis inside brackets or braces is now a nested group (`x[f(1)]` holds a group for `(1)`), as a parenthesis outside any pair always was. No corpus file holds that shape.
- **What a consumer does.** Pin `1.0.19` and schema `10`. If you walk a default value's groups, handle a `paren_group` inside a `square_group` or a `curly_group`. If you only use the pipeline, nothing: its verdicts are the same.
- **What keeps it true.** A [standing test](glossary.md#pairs-differential) gives every short string of delimiters to the parser's rules and to the service's scanner, inside one process, at every build of the family. Eleven pinned cases.
- **What was still open, and closed in `1.0.20`.** One difference was left, in the service and not in the parser: its older reader let a string cross a line end with no backslash (`SVPP-0038`). The default reader refused such a text.

### Release 1.0.18 — a comment that ends with a backslash; what the generator writes in a default value (schema `9`, unchanged)

Landed 2026-11-12 (leaves `SV-CORPUS-GRAD.13c.2v.41` and `.13c.2v.42`; ledger `SVPP-0033`, `SVPP-0034`).

- **Release:** parser release `1.0.18`, contract `1.0.18`. AST-dump schema `9`, unchanged. Two defects closed. No verdict and no tree moved anywhere in the corpus.
- **A defect of the parser** (`SVPP-0034`). In the 2005 and 2017 editions, a block comment inside a macro whose text ended with a backslash, `/* … \*/`, was not ended by its `*/`. `` `define M /*x\*/ y `` was refused. `` `define M /*x\*/ y /*z*/ w `` was accepted, but the parser read `y` as part of the comment, so the macro's text was `w`. The standard ends a block comment at `*/` whatever stands before it, and the parser now does. The 2023 editions always did. The defect had stood since release `1.0.12`; no file of the corpus holds such a comment.
- **A defect of the generator** (`SVPP-0033`). PGEN ships two things for this language: the parser, and a generator of test inputs for it. In a macro's default value the generator could write an *escaped identifier* (a name that starts with a backslash and, by the standard, ends at white space) with no white space after it: `` `define M(a=[\b]) x ``. The parser reads `\b])` as the name, the parameter list never closes, and the text is refused. The parser was right; the generated text was wrong. A rarer second form was a lone `"` that paired with a later quote.
- **Why no earlier release saw either.** The release's [generation stress](glossary.md#generation-stress-depth-budget-dead-branch) ran at a depth budget where the generator started default values and never finished one with text in it. Run deeper, the parser refused 82 of 144,082 samples; and with the generator's defect fixed, the one sample still refused was the parser's own.
- **What changed.** In the grammar: a backslash in a comment is a character, in three patterns; and a default value's text, which was one pattern, is a sequence of named pieces, so the generator knows where an identifier ends and which characters open a string or a comment.
- **What a consumer does.** Pin `1.0.18`. If you parse under the 2005 or 2017 edition, a define holding a comment that ends `\*/` now reads its whole text. If you generate test inputs from this grammar, default values now come out parseable.
- **What keeps it true.** Five pinned cases and a test of the tree. The stress runs at a budget of 48 at every release and stops on a refused sample or on a [dead branch](glossary.md#generation-stress-depth-budget-dead-branch): an alternative it picked and never completed.
- **What it costs.** Nothing readable on real files: on seven corpus files named before the reading (the four of the previous release's clock and the three with the most default values) the parse and dump move by at most 0.51 % in instructions, inside what the same parser moves against itself. A file made only of defines with default values reads 6.33 % more, because a default value's text is now read piece by piece. Whether the engine can read such pieces as cheaply as the single pattern is owed with the speed work.
- **Found after the release, on the same day, and open** (ledger `SVPP-0035`, `SVPP-0036`; [Status and Distance](status-and-distance.md#why-the-label-reads-mostly-done-since-2026-11-12)). Both concern the argument list of a macro usage written as a directive's parameter, and a macro's default value. Under the 2005 and 2017 editions, when a bracket opened on the usage's line is closed on a later line and no `)` follows, the tree holds a list that ends inside the brackets. And under every edition the parser reads an opening bracket or brace that nothing closes as a character, where PGEN's preprocessing service keeps the list open and refuses the text. No verdict is touched and no corpus file holds either shape. Both close in release `1.0.19`.

### Release 1.0.17 — the tree holds every byte of the file (schema `9`)

Landed 2026-11-12 (leaf `SV-CORPUS-GRAD.13c.2v.35`; ledger `SVPP-0032`).

- **Release:** parser release `1.0.17`, contract `1.0.17`. AST-dump schema `9`. No verdict and no accepted input moved. Every tree that holds a directive gained fields; no field that existed changed.
- **What was wrong.** The tree is what a consumer walks. For a directive it held the parameters and the `//` comment, and it dropped the rest: the directive's own word and whatever stood before it on the line, its line end, the whole `` `endif `` line, some separators, and the parentheses and commas of a macro's formal list. A tool that rebuilt source text from the tree lost them, and so did one that wanted the comment in `` `endif // GUARD ``.
- **How it was found, in two steps.** First a *comment census*: a numbered comment in every gap of 22 directive texts, then a search for each number in the tree. It found 38 to 46 comments missing, depending on the edition. Then a *round trip*: rebuild the file's text from its tree and compare. That found what a census of comments cannot see, punctuation in no field: `` `define F(a,b) `` came back as `Fab`.
- **What changed.** Each such position is a named field: `keyword`, `end`, `endif`, `token`, `slash`, `assign`, `comma`, `open`, `close`, `operator_token`, `formals_open`, `formals_close`, `lead`, `name_end`. [Top-Level Rules](rules-top-level.md) says where each stands, and [Schema Versioning](schema-versioning.md) has the row.
- **What a consumer does.** Nothing, if you read fields by name: they are where they were. Pin schema `9`. If you compare whole objects or count an object's keys, re-pin those comparisons. If you name internal rules: `macro_formals`, `pragma_value_list` and `implication_op` are gone; `macro_formal_list`, `macro_formal_next`, `pragma_expression_next`, `implication_iff` and `implication_if` are new.
- **What keeps it true.** Both instruments run at every release from now on, with a third that holds each new tree to the previous release's tree plus added fields.
- **Two gaps in those checks, found on the day of the release** (leaf `SV-CORPUS-GRAD.13c.2v.40`; no parser byte moved).
  - *The round trip did not say what its files held.* It said that no file differed. Counted, three kinds of tree object were in none of the 52,079 rebuilt trees, all of a 1800-2023 parenthesized condition such as `` `ifdef (A -> B) ``: the operators `->` and `<->`, and a parenthesis inside the expression. Closed the same day: a pinned case holds all five operators and inner parentheses and rebuilds exactly, and the release run now counts what the rebuilt trees held and stops on a kind that nothing held ([shape coverage](glossary.md#shape-and-shape-coverage)); all 87 kinds are held.
  - *The stress test wrote less than its sentence said.* The generator did pick that condition, as often as the plain name. Each attempt ran out of its [depth budget](glossary.md#generation-stress-depth-budget-dead-branch), and the generator wrote the plain name instead, without a message. One seed completed 143 of the 220 alternatives it can reach from the file's entry rule; 25 were picked and never completed, the text of a macro's default value among them. So "0 refused of 48,000 samples", in each release that printed it, was true of samples that held none of those 25. The stress now counts them.
  - *Run deep enough to complete what it picks, the stress found a defect, and it is open.* At a budget of 40 the parser refused 82 of 144,082 generated samples under the three SystemVerilog editions. Each holds an escaped identifier in a default value with no white space after it, as in `` `define M(a=[\b]) x ``. The parser is right to refuse: the standard ends an escaped identifier at white space. The generator is wrong to write it. Ledger `SVPP-0033`, leaf `SV-CORPUS-GRAD.13c.2v.41`; [Status and Distance](status-and-distance.md) says what it does to the label.

### Release 1.0.16 — the generator writes what the parser reads (schema `8`, unchanged)

Landed 2026-11-11 (leaves `SV-CORPUS-GRAD.13c.2v.32` and `.33`; ledger `SVPP-0030`, `SVPP-0031`).

- **Release:** parser release `1.0.16`, contract `1.0.16`. AST-dump schema `8`. No verdict, no tree and no accepted input moved.
- **What this release is about.** The grammar has a *sample generator*: it writes texts from the grammar's own rules, and the parser built from the same grammar must accept every one. A text the parser refuses is a defect on one side or the other. This release closes two, and in both the parser was right.
- **The defect `1.0.15` shipped with is closed.** A block comment in the white space before a macro fragment could be written across a backslash-newline with any text after it. After a `//` comment on the same line, the parser reads to the end of the line as that comment, so the rest of the block comment was read as macro text. The rule `macro_block_comment_line` now has two alternatives: a comment on one line, with any text, and a comment that crosses a line, which the generator writes one fixed way. Together they accept exactly what the rule accepted.
- **A second defect, found by testing a profile nobody had tested.** The stress test had never been run under `sv_2023_tolerant`. Its first run refused 41 of 8,041 samples. IEEE 1800-2023 lets a macro with parameters have an *escaped name* (a name that starts with a backslash and ends at white space): the name, one white-space character, then `(`. The generator wrote two spaces after a name ending in a character such as `@`, and the parser reads that as a macro without parameters whose text begins with `(`. Where the tolerant profile lets a parameter list run over several lines, the later lines were then read as ordinary text. The name is now its own rule, `macro_escaped_formals_name_text`, which tells the generator it is a single token.
- **One sample made safer by hand.** The fixed way a line-crossing comment is written now puts a `//` comment on its second line. The older fixed sample was refused if a `*` followed it after a `//` comment. No generated sample had shown that.
- **The stress test now covers four profiles:** `sv_2017`, `sv_2023`, `verilog_2005` and `sv_2023_tolerant`, twelve seeds and 48,000 samples each. On this release: 0 refused in every one.
- **Rules:** one new (`macro_escaped_formals_name_text`). Annotations: 135 on 76 rules (it was 134 on 75).
- **One question was open at the release and answered the same day** (`SV-CORPUS-GRAD.13c.2v.34`). Under the two 2023 profiles a block comment may hold a newline with no backslash. Can the generator write one in the white space before a macro fragment, after a `//` comment on the same line? It cannot: it draws a pattern's characters from printable ASCII only, so that comment never holds a newline (7,691 written in 48,000 samples under `sv_2023`, none holding one). The parser refuses the hand-written form, rightly; two bank cases pin that reading. No parser byte changed for this.
- **Measured before the release.** In two test binaries of one source tree, this release's parser against `1.0.15`'s: every item's kind and body are equal under four profiles over a 42,192-line file, the UVM macro headers, the UVM library's sources and a 12,308-file corpus sample (16 of 16 digests), the expander's five output tables are byte-identical, and the work per pass differs by −0.22 % to +0.20 % (instructions retired), which is inside the measurement's own spread of 0.33 %.

### Release 1.0.15 — the same trees for about half the work (schema `8`, unchanged)

Landed 2026-11-10 (leaf `SV-CORPUS-GRAD.13c.2v.30`, engine leaf `ENGINE-UNIVERSAL-SERVICES.121` L6; ledger `SVPP-0028`, `SVPP-0029`).

- **Release:** parser release `1.0.15`, contract `1.0.15`. AST-dump schema `8`. No verdict and no tree moved.
- **A line with no directive enters no directive rule.** `pp_item` tried each of its sixteen directive alternatives on every line. They are now the rule `pp_directive`, read only after one look-ahead for white space, comments and a backtick. See [`pp_item` dispatch](rules-top-level.md#pp_item-dispatch).
- **The white space before a macro fragment is read once.** Each of the twelve fragment kinds was a rule that read it for itself. A fragment's `body` is the same list, `[layout, text]`. See [the macro body](rules-top-level.md#family-macro-body-12-kind-fragment).
- **Rules:** seven new (`pp_directive`, `directive_ahead`, `macro_fragment_text`, `macro_token_paste_text`, `macro_stringize_text`, `macro_escaped_quote_text`, `macro_reference_escaped_text`) and eleven gone (`macro_line_continuation`, `macro_escaped_quote`, `macro_directive_word`, `macro_body_text` and its two forms, `macro_lparen`, `macro_rparen`, `macro_comma`, `macro_question`, `macro_colon`). The [Grammar Reference](grammar-reference.md) has the list as it is.
- **In the engine, for every grammar:** a *follow restriction* (`[>! … ]`, a line that tells the sample generator what may not come next) no longer slows the parse of the rule it sits on. This grammar has 37. No other parser changed by a byte.
- **A generator defect closed.** Under `sv_2023`, the generator could write an empty string against another string, `""` and `"3"`. Three quotation marks open a triple-quoted string, so the parser refused the generator's own text, about once in 32,000 samples. The parser was right about that text. (Release `1.0.20` found the other half: on its own, `x = """3";` was still accepted.) `text_string` now tells the generator to keep a quotation mark away from it.
- **A generator defect found and still open.** The release's stress test now reads twelve seeds per profile where it read four. Its first run refused 3 of 48,003 samples under `verilog_2005`: a `//` comment followed on the same line by a block comment that crosses a backslash-newline, written in the white space between two macro fragments. The parser takes the `//` comment to the end of the line, so the rest of the block comment is read as macro text; it is right to refuse it. No text a user writes is affected. Release `1.0.12` had closed the same pair inside a text run only. Owned by `SV-CORPUS-GRAD.13c.2v.32`, ledger `SVPP-0030`.
- **Measured before the release:** the parse of a 42,192-line file with no directive does 58.6 % less work, the UVM library's sources 55.8 % less, the UVM macro headers 53.1 % less, with every item of every file read equal to `1.0.14`'s.

### Release 1.0.14 — a message cites the standard the reader asked for (schema `8`, unchanged)

Landed 2026-11-07 (leaves `SV-CORPUS-GRAD.13c.2v.26`, `.27`, `.29`; ledger `SVPP-0026`, `SVPP-0027`).

- **Release:** parser release `1.0.14`, contract `1.0.14`. AST-dump schema `8`. No verdict or tree moved; the text of some refusals did.
- **A string continued past a backslash that never closes** now reads `string_unterminated`, not the catch-all `line_not_derived`. For example, `x "a\` then `b` on the next line. See [the refusals](rules-top-level.md#family-refusals-release-1012-citations-1013).
- **The expansion stage's own messages read the profile's standard**, from one table of 39 rules with a cell per standard. An undefined macro under `verilog_2005` now cites IEEE 1364-2005 §19.3.1, where it cited IEEE 1800-2017 §22.5.1. See [the service page](preprocessing-service.md).
- **Citations corrected:** the protected envelope (§34.2 in both 1800 editions and §28.1 in 1364-2005, not §34.3) and the text-macro box (Syntax 19-2, not 19-1).

### Release 1.0.13 — a refusal's clause cites every standard it is live under (schema `8`, unchanged)

Landed 2026-11-07 (PGEN-SV-CORPUS-GRAD-0480, leaf `SV-CORPUS-GRAD.13c.2v.25`; ledger `SVPP-0025`).

- **Release:** parser release `1.0.13`, contract `1.0.13`. AST-dump schema `8`. No verdict, tree or code moved; only the text of a clause.
- **Under `verilog_2005` a clause names IEEE 1364-2005.** 23 clauses named only IEEE 1800. See [the refusals](rules-top-level.md#family-refusals-release-1012-citations-1013).
- **Five citations corrected:** `undef_malformed` (Syntax 22-4), `parenthesized_condition` (1364-2005 Syntax 19-5), `string_unterminated` (a sentence 1800-2023 does not hold), `begin_keywords_edition` (a box with no standard), `condition_malformed` (`ifdef_condition`, only 1800-2023's).
- **Checked:** the `refusal_citations` tests read each clause against the three standards' text in this repository.
- **A gap this work found, closed in `1.0.14` (`SV-CORPUS-GRAD.13c.2v.27`).** A string that continues past a backslash and never closes was named `line_not_derived`, where `string_unterminated` is the clause it breaks.

### Release 1.0.12 — a refused input names its clause, a usage's actuals continue where the edition allows, the generator stops writing what its parser refuses (schema `8`, unchanged)

Landed 2026-11-06 (PGEN-SV-CORPUS-GRAD-0479, leaves `SV-CORPUS-GRAD.13c.2v.23`, `.17`, `.18`; ledger `SVPP-0022` – `SVPP-0024`).

- **Release:** parser release `1.0.12`, contract `1.0.12`. AST-dump schema `8`. Embedding API `2.3.0`.
- **Refusals name their clause.** 29 `@refusal` rules, read by `--read-refusal`, `read_grammar_refusal_named` and the expander's tree reader. See [the refusals](rules-top-level.md#family-refusals-release-1012-citations-1013). No verdict can move: the rules run only in a second pass a consumer asks for.
- **A usage's actuals may continue** onto the next line in a directive's parameter under `sv_2017` and `verilog_2005`: `` `timescale `T(1ns,⏎1ps) `` is one usage, its `arguments` holding the newline. Under 1800-2023 the directive is one line, so that reading stands. `` `include `` and `` `line `` keep one line in every edition.
- **Generation:** a block comment that crosses a line in macro text is its own rule, and the sample it writes reads the same after a `//` comment. No parse change.
- **The corpus:** no file changed verdict in any reading, and no AST moved: 16,248 accepted and 88 refused of 16,336 (`sv_2017`), 16,241 accepted and 95 refused of 16,336 (`sv_2023`), 2,887 accepted and 56 refused of 2,943 (`verilog_2005`). The bank holds 160 cases (100 accept, 60 reject), and all 60 rejects name a clause.
- **Open, ordered fixed (`SV-CORPUS-GRAD.13c.2v.25`):** under `verilog_2005`, 23 of the 29 refusal clauses cite IEEE 1800 where the rule applied is IEEE 1364-2005 clause 19. The verdict and the code are right; only the citation is wrong.

### Release 1.0.11 — the carrier holds the bytes it dropped, the file's end belongs to the grammar, a macro default closes where §22.5.1 says, an escaped name is read everywhere (AST-dump schema `8`; 125 annotations / 68 rules)

Landed 2026-11-05 (PGEN-SV-CORPUS-GRAD-0478, leaf `SV-CORPUS-GRAD.13c.2v.22`; ledger `SVPP-0017` – `SVPP-0021`).

- **Release:** parser release `1.0.11`, contract `1.0.11`. **AST-dump schema: `8`** (was `7`).
- **An escaped macro name** is read by `` `undef ``, `` `ifdef ``, `` `ifndef ``, `` `elsif `` and inside 1800-2023's `` `ifdef ( … ) ``, as `` `define `` already read it. White space ends it, so `` `ifdef (\esc) `` stays refused.
- **The file's end belongs to the grammar.** White space and comments after the last item, with no newline, are a final `blank_line` whose `text` holds them. The engine's end-of-input skipper is off for this grammar (`trailing: true`), so what the file accepts is what the items tile.
- **The carrier holds the bytes.** New: `end` on a text run, a `malformed_directive` and a `define`; `text` on a blank line; `body` on `celldefine`, `endcelldefine`, `blank_line`, on the nine fragment kinds and four default-atom kinds that had none; `open` / `close` on a default's `paren_group`.
- **A macro default closes where §22.5.1 says.** A `)` or a comma inside `[ ]`, `{ }` or an escaped identifier is the default's own: `` `define P(p, a = x[)], b = \y) ) p a b `` has three formals. New atoms `square_group` and `curly_group`.
- **Cheaper.** `inline_trivia` and `directive_keyword` are one regex each. Rule entries on `uvm_component.svh`: 1,245,191 → 590,769. The clock: `uvm_pkg_all_v2020_3_1_dpi.svh` (1.9 MB) 0.63 s → 0.37 s of CPU (median of 7, −41 %); `uvm_component.svh` 0.03 s → 0.01 s, at the timer's 10 ms; the control path, the SystemVerilog parser whose bytes did not move, 4.17 s → 4.14 s; load about 3.7, the two probes alternating.
- **What generation writes (no parse change).** `@sample` on six character rules of a macro's actuals and defaults: generation writes a closer or a parenthesis there, so it no longer writes a stray `{` and a later stray `}` that the parser reads as a pair. See *Generation sample* in the [Glossary](glossary.md).
- **The corpus:** no file changed verdict in any reading: 16,248 accepted and 88 refused of 16,336 (`sv_2017`), 16,241 accepted and 95 refused of 16,336 (`sv_2023`), 2,887 accepted and 56 refused of 2,943 (`verilog_2005`).
- **Not in this release (`1.0.12` closed it):** a top-level malformed directive naming its clause (`SV-CORPUS-GRAD.13c.2v.23`). Read as first written it would make the parser accept what it refuses today, so it keeps the verdict and takes a neutral grammar directive instead.

### Release 1.0.10 — the SystemVerilog family's sixth tolerated spelling, under `sv_2023_tolerant` alone (AST-dump schema `7` unchanged; 112 annotations / 60 rules)

Landed 2026-11-04 (PGEN-SV-CORPUS-GRAD-0476, leaf `SV-CORPUS-GRAD.13c.2v.22`; decided 2026-10-26 by a call the director delegated —
the 2026-10-26 addendum of `docs/decisions/project_sv_opt_in_tolerance_profile.md`).

- **Release:** parser release `1.0.10`, contract `1.0.10`. **AST-dump schema: `7`** (unchanged — a layout rule, no AST kind).
- **New — ONE tolerated spelling, under `sv_2023_tolerant` only:** a `` `define ``'s formal argument list continued over
  physical lines with no backslash (`tolerated_formal_newline`, an alternative of `formal_ws`). IEEE 1800-2023 §22.2 puts a
  directive on one line, so `sv_2023` keeps refusing it and names this profile; IEEE 1800-2017 has no such sentence, so
  `sv_2017` read it already; Verilator and Icarus accept it; OpenTitan's CIP header writes it. See [Editions and
  Profiles](profiles.md), *The one tolerated spelling*.
- **Unchanged — the strict profiles:** the corpus census against `1.0.9` moved no `sv_2017` / `sv_2023` / `verilog_2005`
  row (0 transitions and 0 moved trees in each reading, read like for like: 16,248, 16,241 and 2,887 accepted files byte-identical, every rejection table byte-identical); the bank reads 141 cases — 85 accept, 56 reject, 27 under a named profile, 0 failures — the three new cases among them; the doctrine `SV-TOLERANT-PROFILE-SUPERSET` now reads both of the family's grammars.
- **The expander's reading:** the tree reading of the corpus under `sv_2023_tolerant` returns the eight rows the spelling had
  refused under `1.0.9` — 4 pass (`cip_base_pkg.sv`, `dimensions.v`, `t_array_pattern_concat.v`, `t_property_until.v`) and 4 fail at the stage's own positions (`cip_base_vseq.sv:21:47`, `cip_base_vseq__tl_errors.svh:32:64`, `cip_tl_seq_item.sv:6:42` reached from `cip_seq_list.sv`, `t_preproc_def09.v:12:1`), the stage and the tree agreeing on all eight, while under `sv_2023` the tree refuses all eight by §22.2.
- **Not admitted:** a formal list continued by a backslash, a directive split over lines, a comment inside the list.
- **Ledger:** `SVPP-0016`.
- **This book, in lockstep with the grammar** (`PARSER-BOOK-LOCKSTEP.1`, the director's order of 2026-11-04): a new
  chapter, [Grammar Reference](grammar-reference.md), is GENERATED from the grammar's raw AST. It covers every one of the 224 rules,
  with its profiles, the rules that reference it, its typed or default shape, and every AST `type` / `kind` value with the
  rules that emit it. The book gate holds it to the grammar's bytes. Twenty-four present-tense facts that two releases had
  left behind were corrected: the release and schema identity, the annotation counts (112 across 60 rules), the three
  `return_array`s, `macro_body_fragment`'s 12 kinds, and the four profiles where *Top-Level Rules* still named one.

### Release 1.0.9 — per-edition profiles, lexed text, directives anywhere on a line, five corrected trees (AST-dump schema `6` → `7`; 112 annotations / 60 rules)

Landed 2026-10-18 (`PGEN-SV-CORPUS-GRAD-0464`, leaves `SV-CORPUS-GRAD.13c.2v.8` – `.16`), the release the director
ordered on 2026-10-18 (`docs/decisions/feedback_every_parser_meets_its_full_requirements_no_documented_limits.md`).

- **Release:** parser release `1.0.9`, contract `1.0.9`. **AST-dump schema: `7`** (was `6`).
- **New — per-edition PROFILES:** `sv_2017` (the default), `sv_2023`, `sv_2023_tolerant`, `verilog_2005`, the
  SystemVerilog family's own names and aliases. 1800-2023's `` `ifdef ( expr ) `` / `` `elsif ( expr ) `` and
  triple-quoted strings derive under `sv_2023` only; 1364-2005 has no `` `undefineall ``, `` `include <…> ``, formal
  defaults or `` `" `` tokens; each edition has its own `version_specifier` list and LINE DISCIPLINE (1800-2023 puts a
  directive on one line, the earlier editions do not). See [Editions and Profiles](profiles.md).
- **New — the ordered gaps closed:** a conditional on one line is accepted; a line inside a conditional group that does
  not parse is RECORDED (`malformed_directive`), not refused — liveness is the expansion stage's; a macro name may be an
  escaped identifier and may not be a directive's name; a macro usage may stand in any directive parameter; a
  directive may begin mid-line (`` `include `` and `` `line `` excepted).
- **Corrected trees (breaking):** passthrough text is LEXED — a comment or string hides a directive word (`SVPP-0010`;
  Surelog `PPComment/dut.sv`), an unclosed string or comment is refused (`SVPP-0011`), a backslash-continued string is
  one item; text after a conditional directive is the group's first item and `` `elsif `` takes an identifier
  (`SVPP-0012`; `{macro, tail, items}`, was `{condition: {atoms}}`); a formal list never falls back to an object-like
  define — 15 corpus files' defines are now function-like, UVM-core's `uvm_declare_type_alias(TYPE,NAME,SFX=)` among
  them (`SVPP-0013`); a define body no longer runs on into the next line (`SVPP-0014`); a directive inside macro text is
  a `directive` fragment.
- **Measured** — the census of the GENERATED parser against the `1.0.8` probe, each reading's every refusal written
  down (`docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/`):

  | reading | files | fail → pass | pass → fail | refused, each adjudicated | trees moved (each attributed) |
  |---|---:|---:|---:|---:|---:|
  | default (IEEE 1800-2017) | 16,336 | 14 | 38 | 88 | 82 |
  | `sv_2023` | 16,336 | 11 | 42 | 95 | 77 |
  | `verilog_2005` (its lane) | 2,943 | 3 | 55 | 56 | 4 |

  The 38 default `pass → fail` are the suites' own error tests (unterminated strings and comments, bad formals, invalid
  nettypes), strings split between a macro and its usage (§22.5.1), `` `" `` / ``` `` ``` outside macro text (the stage
  refuses all nine), comments between formals, an empty formal list, and two 1800-2023 forms under 1800-2017 — none
  valid under its reading. The census reads the other half too: of the 82 preprocessor-themed suite error tests it
  selects, the default reading refuses 47 and every one of the 35 it accepts carries a written reason (the error is
  the expansion stage's or SystemVerilog's).
- **Found on the way and fixed:** the stimuli generator's gap report counted a COVERED branch as unreachable (its
  reachability was counted after the coverage skip), inflating every syntax-closure gate's "unreachable from the
  entry"; a RED-first unit test pins the fix.
- **Found by the certificate, fixed before the release** (`.13c.2v.16`): the first `1.0.9` build was NOT fully
  certified — 4 rules UNKNOWN and 101 generated samples refused over 32 seeds, where `1.0.8` was clean. Every sample
  was read: most were token boundaries the grammar never declared for generation (a `/` before `/*`, an escaped
  identifier before `(`, a `//` comment before the next item, a zero-width end of input drawn mid-file), now declared
  as follow restrictions or read by the generator; three were PARSER defects no corpus file holds, fixed: a define
  ending the file after white space, a formal default that is only a comment, and macro actuals in a directive
  parameter read without lexing (`` `include `M(")") `` — ledger `SVPP-0015`, present since `1.0.8`). Under `sv_2023` a
  block comment crossing a line inside a directive is now refused. On the release grammar the certificate is clean at its bar — seed 0, 40 samples: **201 rules · 192 witness · 9 proof · 0 unknown, fully certified, 0 refused samples** — and the union of the three profiles is fully certified. Over 32 seeds every one is fully certified with 0 UNKNOWN; one seed (21) reports one refused sample, read: the parser is right (a macro usage's actual list one `)` short), the hazard is generation's — owned,
`SV-CORPUS-GRAD.13c.2v.18`.

### Release 1.0.8 — every clause-22 directive, macro-usage lines, three corrected trees (AST-dump schema `5` → `6`; 100 annotations / 46 rules)

Landed 2026-10-17 (`PGEN-SV-CORPUS-GRAD-0458`, leaves `SV-CORPUS-GRAD.13c.2v.1` – `.7`), found by the first corpus reading of
this parser: the generated parser refused **4,477 of the 16,336** SystemVerilog corpus files at `1.0.7`.

- **Release:** parser release `1.0.8`, contract `1.0.8`. **AST-dump schema: `6`** (was `5`).
- **New:** `pp_item` kinds `resetall`, `undefineall`, `unconnected_drive`, `nounconnected_drive`, `pragma`, `line`,
  `begin_keywords`, `end_keywords`; an `include_path` `macro` kind; a passthrough line may OPEN with a text macro usage
  (`` `uvm_object_utils(c) `` — 4,182 of the 4,477 refusals); `macro_body_fragment` kinds `line_continuation` and
  `escaped_quote`. Ledger `SVPP-0005`.
- **Corrected trees (breaking):** a backslash-continued define body is one define (`SVPP-0006`; was cut at its first
  line); `` `define M (x) y `` is object-like (`SVPP-0008`; was function-like); a plain string literal and a `//` comment
  are whole text fragments of macro text, and a quoted comma in a default keeps the formals (`SVPP-0009`); the branch
  indices of `pp_item` and `macro_body_fragment` shift.
- **Now refused:** `` `include "a.sv" x `` (`SVPP-0007`; §22.4 allows only white space or a comment after the path).
- **Verified:** the census of the generated parser against the `1.0.7` probe — rejections `4,477 → 64`, zero
  `pass → fail`, each of the 64 adjudicated; 11,790 of the 11,859 previously accepted trees byte-identical and the 69 that
  moved each attributed; the 66-case clause-22 bank; the certificate sweep fully certified at all 32 seeds (UNKNOWN 0,
  sample-parse failures 0); the shape manifest's thirteen samples; the family gates. Because the release
  `parseability_probe` is one binary for every family, the SystemVerilog readings were re-derived on the rebuilt
  probes and came back identical.
- **Worked example:** [Clause-22 Directives, a Macro-Usage Line, a Continued Define](examples-clause22.md).
- **Tracked:** leaves `SV-CORPUS-GRAD.13c.2v.1` – `.7` (and the routed `.8` – `.10`); ledger `SVPP-0005` – `SVPP-0009`;
  contract § "Resolved Defects — `SVPP-0005` … `SVPP-0009`" + the schema-`6` row.

### Release 1.0.7 — `SVPP-0004` macro-default balanced-parentheses correction (AST-dump schema `4` → `5`; 68 annotations / 31 rules)

The `SVPP-0004` correctness fix (landed 2026-06-10, `PGEN-GRAMMAR-WELLFORMED-0059`, `GRAMMAR-WELLFORMED.H.9`; found by the `H.7.2` plannable-rule reach pass — the stimuli generator as a bug-finding oracle).

- **Release:** parser release `1.0.7`, contract `1.0.7`. **AST-dump schema: `5`** (was `4`).
- **What was wrong:** a macro default argument on the **last** formal mis-parsed — `` `define M(a=x) y`` (legal IEEE 1800 §22.5.1; the LRM's own examples place defaults on the last formal) produced `formals: []` with the whole `(a=x) y` routed into the macro *body*. `macro_default_atom` carried bare `lparen`/`rparen` alternatives, and the possessive `macro_default_atom+` swallowed the formals' closing `)`, so `macro_formals?` backtracked to empty.
- **Fixed:** the LRM-faithful balanced group `macro_default_paren_group := lparen macro_default_group_atom* rparen -> {kind: "paren_group", atoms: $2}` (commas legal inside the group via `{kind: "comma"}` atoms — and only there) replaces the bare paren alternatives. An unbalanced `)` now correctly terminates the default.
- **Breaking (the schema bump):** (1) default-on-last-formal inputs now produce structured `formals` instead of the buggy empty-formals/body-text shape; (2) paren-bearing defaults now surface one `{kind: "paren_group", atoms: [...]}` atom instead of flat `lparen`/`rparen` atoms. Every other input is byte-identical. Annotation inventory `67 → 68` (29 → 31 rules).
- **Verified:** the decisive repro pair; `` `define M(a=(x,y)) z`` → `paren_group{text, comma, text}`; svpp certificate-coverage sweep `fully_certified=true` + `sample_parse_failures=0` at ALL 32 seeds 0–31; zero-plausible-gap gate GREEN; shape-contract GREEN (+ the `macro_default_on_last_formal` sample).
- **Tracked:** `GRAMMAR-WELLFORMED.H.9`; ledger `SVPP-0004` (status `Released`, fixed `1.0.7`); contract § "Resolved Defects — SVPP-0004" + the schema-`5` row.

### Release 1.0.6 — `SVPP-0003` condition-comment correctness fix (AST-dump schema unchanged `4`; 67 annotations / 29 rules)

The `SVPP-0003` correctness fix (landed 2026-06-09, `PGEN-GRAMMAR-WELLFORMED-0055`, `GRAMMAR-WELLFORMED.H.5.5`).

- **Release:** parser release `1.0.6`, contract `1.0.6`. **AST-dump schema: unchanged `4`** — schema `4` now spans `1.0.5`–`1.0.6`.
- **What changed:** `` condition_text := inline_trivia /[^`(),?:!|&\r\n]+/ `` was **not comment-aware**: its content class admits `/` and `*`, so it ate a comment's opening `/*` then halted at an operator char (`(`,`)`,`?`,`:`,`!`,`|`,`&`) or backtick *inside* the `block_comment`. `condition_expr := condition_atom+` could not span the comment, so the `` `elsif`` failed and the enclosing `pp_conditional` never reached its `` `endif`` closer. A valid `` `ifdef``/`` `elsif`` condition containing such a comment (e.g. `` `elsif x /* a || b */ ``) was therefore **wrongly rejected** at `1.0.5`. A comment is lexically transparent, so this was valid input rejected — a real released-parser bug (`SVPP-0003`), the direct sibling of `SVPP-0002` (`condition_text` was simply missed by that comment-awareness slice). Surfaced by the `GRAMMAR-WELLFORMED.H.5.5` certificate-coverage multi-seed sweep.
- **Fixed:** `condition_text` made comment-aware with the proven `SVPP-0002` idiom (`` /(?:\/\*([^*]|\*+[^*\/])*\*+\/|[^`(),?:!|&\r\n])+/ `` — the `/*…*/` alt tried FIRST so a `/*` opener is consumed atomically; the unchanged char-branch still excludes the operators/backtick) **and** its now-redundant leading `inline_trivia` dropped (keeping it would re-consume, as trivia, a comment-only `condition_text` the generator emits as content, breaking round-trip).
- **Why no schema bump:** `condition_text` stays `-> $text`, the annotation inventory is unchanged (`67` / `29`), and the `$text` matched-span is byte-identical for every previously-parseable input (`` `elsif abc`` → `body` stays `" abc"`). **Every input that parsed at `1.0.5` yields a byte-identical AST at `1.0.6`** — only previously-*erroring* comment-bearing conditions now succeed (with the same `{kind: "text", body}` shape). A consumer never has to adapt, so this is a release bump with no schema bump. `` `elsif a /* p || q */`` now parses; the condition's text atom is `{"kind": "text", "body": " a /* p || q */"}`.
- **Tracked:** `GRAMMAR-WELLFORMED.H.5.5`; ledger `SVPP-0003` (status `Released`, fixed `1.0.6`); contract § "Resolved Defects — `SVPP-0003`" + the schema-`4` row's `1.0.6` addendum; locked by the `condition_comment_special_char` sample in `rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json` and svpp certificate-coverage `sample_parse_failures=0` across seeds 0–31.

### Release 1.0.5 — `condition_text -> $text` (AST-dump schema `4`; 67 annotations / 29 rules)

The `condition_text` literal-text run gained a `-> $text` annotation (landed 2026-06-08, `PGEN-GRAMMAR-WELLFORMED-0049`, `GRAMMAR-WELLFORMED.H.5.1.3.2`).

- **Release:** parser release `1.0.5`, contract `1.0.5`. **AST-dump schema: `4`** (was `3`).
- **What changed:** `` condition_text := inline_trivia /[^`(),?:!|&\r\n]+/ `` was un-annotated (raw envelope); it now declares `-> $text`. So a `condition_atom` `{kind: "text", body: $1}` atom's `body` is now the **flat matched-text string** (e.g. for `` `elsif abc`` → `body` is `" abc"`), where at schema `3` it was the raw `inline_trivia`+content envelope `[[" "], "abc"]`. Annotation inventory `66 → 67` (the first `return_scalar`); distinct annotated rules `28 → 29`. **Same accept set** — only the emitted shape of the `condition_atom` text atom changed.
- **Breaking:** a consumer that walked the `condition_atom` text-atom `body` as an envelope must now read it as a string. (Other text-atom bodies — `macro_body_fragment` / `macro_default_atom` — are unaffected; their `macro_body_text` / `macro_default_text` runs remain raw envelope by design.)
- **Why:** the un-annotated rule caused the stimuli generator to inject a spurious trailing `\n` after a generated `condition_text` (its `\n`-excluding content class drove the word-boundary trailing guard to emit a newline), prematurely ending a `` `elsif`` line and stranding a following `` `"`` stringize at a `pp_item` boundary — the lone svpp certificate-coverage `sample_parse_failures` residual. Marking `condition_text` one atomic lexical span (`$text`, LEXICAL-ANNOTATIONS.6) suppresses that trailing guard. svpp `--report-certificate-coverage` `sample_parse_failures` `1 → 0` (deterministic, seeds 0 and 7). Declarative Level-1 fix — no engine change.
- **Tracked:** `GRAMMAR-WELLFORMED.H.5.1.3.2`; contract § "Schema Versioning" schema-`4` row; locked by the `condition_text` `return_scalar` entry in `rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json`.

### Release 1.0.4 — `SVPP-0002` macro-comment correctness fix (AST-dump schema unchanged `3`; 66 annotations / 28 rules)

The `SVPP-0002` correctness fix (landed 2026-05-18, `PGEN-SV-EXH-PROOF-0008`, `SV-EXH-PROOF.2.3.1`).

- **Release:** parser release `1.0.4`, contract `1.0.4`. **AST-dump schema: unchanged `3`** — schema `3` now spans `1.0.3`–`1.0.4`.
- **What changed:** `macro_default_text` / `macro_body_text` were `` := inline_trivia /[^`(),?:\r\n]+/ ``. That content regex excludes a backtick **and is not comment-aware**, so it greedily consumed a comment's opening `/*` then halted at a backtick *inside* the `block_comment`, splitting it; nothing could resume at the dangling `` `*/ ``, so `macro_body+` / `macro_default_value+` ended short and `pp_define` could not reach `newline`. Valid SystemVerilog with a backtick inside a block comment in a macro body or function-macro default (e.g. `` `define X a /*`*/ ``, `` `define X(a=/*`*/) y ``) was therefore **wrongly rejected** at `1.0.1`–`1.0.3`. A comment is lexically transparent, so this was valid input rejected — a real released-parser bug (`SVPP-0002`), pre-existing (not campaign-caused; surfaced by the SV-EXH-PROOF.2.3 preprocessor closed-loop).
- **The fix:** both rules made comment-aware — `/(?:\/\*([^*]|\*+[^*\/])*\*+\/|[^`(),?:\r\n])+/` (the proven `systemverilog.ebnf` `timeunit_separator_trivia` / `block_comment` idiom, no lookahead). A `/* … */` comment is matched **atomically** by the leading alternative; the unchanged `[^`(),?:\r\n]` branch still excludes a bare backtick (so `macro_token_paste` / `macro_stringize` / `macro_reference` still split real `` ` ``-tokens, and a genuinely-invalid bare backtick is still correctly rejected).
- **Why no schema bump:** the two rules are **un-annotated**, so the annotation inventory is unchanged (`66` / `28`); the `{kind: "text", body: $1}` `macro_body_fragment` shape is unchanged; **every input that parsed at `1.0.3` yields a byte-identical AST at `1.0.4`** — only previously-*erroring* inputs now succeed (with that same standard shape). A consumer never has to adapt, so this is a release bump with no schema bump. `` `define X a /*`*/ `` now parses to `` items[].body.body.fragments[0] == {"kind": "text", "body": [[" "], "a /*`*/"]} ``.
- **Tracked:** `SVPP-0002` (status `Released`) in `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`; contract § "Resolved Defects — `SVPP-0002`"; locked by the `macro_body_comment_backtick` sample in `rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json`.

### Schema 3 / release 1.0.3 — POST-SV-AUDIT `macro_formals` Category-A correction (raw `{first, rest}` → clean list; 66 annotations / 28 rules)

The POST-SV-AUDIT.2.1 Category-A AST-shape correction (landed 2026-05-17, `PGEN-POST-SV-AUDIT-0002`).

- **Schema-version milestone:** integer `3` (first parser release: `1.0.3`).
- **AST-dump schema version:** `3` — the integer consumers **pin** from `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md` § "Contract Identity" as a compile-time constant (still **not** a field of `AstDumpPayload`; re-validate the pin against the contract's "Schema Versioning" table when bumping PGEN).
- **What changed:** the POST-SV-AUDIT static classification found `macro_formals := lparen macro_formal (comma macro_formal)* rparen -> {first: $2, rest: $3}` was a static-conclusive Category-A raw-envelope misuse — `rest` surfaced the raw `[[comma, macro_formal], …]` separator envelope, forcing consumers to index past the `comma`. Corrected to the canonical extraction-spread `macro_formals := lparen macro_formal (comma macro_formal)* rparen -> [$2, $3::2*]` (drop the separator; emit a clean flat `macro_formal` list — the `object_properties` reference idiom). For input `` `define M(a, b, c) a+b+c `` `pp_define.formals` was `{"first": {"default": [], "name": [[], "a"]}, "rest": [[[[], ","], {"default": [], "name": [[" "], "b"]}], [[[], ","], {"default": [], "name": [[" "], "c"]}]]}`; it is now `[{"default": [], "name": [[], "a"]}, {"default": [], "name": [[" "], "b"]}, {"default": [], "name": [[" "], "c"]}]` — a clean flat list of `macro_formal` `{name, default}` objects. No `<invalid_sequence_access>` (a clean Category-A shape improvement, **not** the `SVPP-0001` inline-alternation corruption class).
- **Annotation count:** **66 across 28 distinct rules — unchanged.** `macro_formals` is still one rule / one annotation; only its `annotation_type` changed `return_object` → `return_array` and `normalized_text` `{first: $2, rest: $3}` → `[$2, $3::2*]`. The surface is now **65 `return_object` + 1 `return_array`** (was all 66 `return_object`).
- **Accept set:** unchanged — same accepted inputs; only the `macro_formals` annotation form changed.
- **Breaking:** yes — `pp_define.formals` changed shape in a consumer-visible way (schema `2 → 3`). A consumer that walked `formals.first` + `formals.rest[][1]` must repin to schema `3` and treat `formals` as a flat `macro_formal[]`.
- **Not a released-parser bug:** this is a deliberate audit-driven shape correction tracked via `docs/POST_SV_AUDIT_LEDGER.md` (`PGEN-POST-SV-AUDIT-0002`), **not** logged in `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` (that ledger is reserved for the `<invalid_sequence_access>` corruption/crash class).
- **Contract section:** `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md` → "AST-Shape Corrections — 1.0.3 (POST-SV-AUDIT) — `macro_formals` Category-A raw-envelope → clean list".
- **Machine-checkable inventory:** `generated/systemverilog_preprocessor_return_annotations.json` (66 entries) and its content-identical embedded mirror `rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json` (new `macro_with_formals` sample; `macro_formals` now `return_array` / `[$2, $3::2*]`).
- **Per-rule shapes:** the macro-formals section of [Top-Level Rules](rules-top-level.md); the `macro_formals` iteration in [Walking the AST](walking-the-ast.md#iterating-the-macro_formal_list-list); the schema-`3` row in [Schema Versioning](schema-versioning.md).

### Schema 2 / release 1.0.2 — SVPP-0001 correctness fix (pp_if_branch.keyword; 66 annotations / 28 rules)

The single follow-up correctness fix after SVPP-Slice-1 (landed 2026-05-16).

- **Schema-version milestone:** integer `2` (first parser release: `1.0.2`).
- **AST-dump schema version:** `2` — the integer consumers **pin** from `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md` § "Contract Identity" as a compile-time constant (still **not** a field of `AstDumpPayload`; re-validate the pin against the contract's "Schema Versioning" table when bumping PGEN).
- **What changed:** `SVPP-0001` fixed. `pp_if_branch.keyword` no longer emits the malformed `<invalid_sequence_access>` object for `` `ifdef`` / `` `ifndef`` conditional input. The inline alternation `(kw_ifdef | kw_ifndef)` that was the lead element of `pp_if_branch` is lifted into a **named** rule `pp_if_keyword := kw_ifdef -> {kind: "ifdef"} | kw_ifndef -> {kind: "ifndef"}` (the proven `rtl_const_expr` RTL-CE-Slice-2 / `systemverilog.ebnf` op-chain idiom). `pp_if_branch`'s annotation is unchanged (`{keyword: $1, …}`); only `$1` now binds the clean named rule, so `if_branch.keyword` is now the typed polarity object `{kind: "ifdef"}` (or `{kind: "ifndef"}`). Read the conditional polarity from `if_branch.keyword.kind`.
- **Annotation count:** **64 → 66** across **27 → 28** distinct rules (the +2 = the new `pp_if_keyword` `{kind: "ifdef"}` / `{kind: "ifndef"}` `return_object` branches; +1 distinct rule = `pp_if_keyword`). All 66 remain `annotation_type: "return_object"`.
- **Accept set:** unchanged — same accepted inputs; only the `pp_if_branch.keyword` shape changed (purely the alternation lift + its 2 branch annotations).
- **Breaking:** yes — `pp_if_branch.keyword` changed shape in a consumer-visible way (schema `1 → 2`). Consumers written against the pre-fix schema-`1` shape must repin to schema `2` and switch to the `keyword.kind` discriminator.
- **Contract section:** `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md` → "Release 1.0.2 / Contract 1.0.2 Highlights — SVPP-0001 correctness fix".
- **Machine-checkable inventory:** `generated/systemverilog_preprocessor_return_annotations.json` (66 entries) and its content-identical embedded mirror `rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json`.
- **Worked example / per-rule shapes:** the schema-`2` transition in [Conditional Compilation](examples-conditional.md); [Top-Level Rules](rules-top-level.md); the schema-`2` row in [Schema Versioning](schema-versioning.md).

### Schema 1.0.0 / release 1.0.1 — SVPP-Slice-1: full grammar typed (64 annotations / 27 rules)

The initial typing slice, covering the entire `grammars/systemverilog_preprocessor.ebnf` directive surface in **one batch** (landed 2026-05-14).

- **Schema-version milestone:** `1.0.0` (first parser release: `1.0.1`).
- **AST-dump schema version:** `1` — the integer consumers **pin** from `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md` § "Contract Identity" as a compile-time constant. It is **not** a field of `AstDumpPayload` (that struct exposes only `dump_json`/`truncated`/`full_bytes`/`emitted_bytes`); re-validate the pin against the contract's "Schema Versioning" table when bumping PGEN.
- **Annotation count:** **64** across **27 distinct rules** (on top of the pre-typing baseline of one root annotation). All 64 are `annotation_type: "return_object"`. Coverage: the `systemverilog_preprocessor_file` root; the 10-kind `pp_item` dispatch; the 7 per-directive shapes (`define` / `undef` / `include` / `timescale` / `default_nettype` / `celldefine` / `endcelldefine`); `include_path` / `nettype_value` / `time_literal`; the 5-node conditional-compilation tree (`pp_conditional` / `pp_if_branch` / `pp_elsif_branch` / `pp_else_branch` / `pp_endif`); `condition_expr` / `condition_atom` (12 kinds); `macro_formals` / `macro_formal` / `macro_default_value` / `macro_default_atom` (8 kinds); `macro_body` / `macro_body_fragment` (9 kinds); and the passthrough lines (`pp_non_directive_line` / `pp_blank_line`).
- **Accept set:** unchanged — same accepted inputs as the pre-typing baseline; only the AST shape became typed.
- **Known defect shipped (since fixed):** `SVPP-0001` — at this `1.0.1` baseline `pp_if_branch.keyword` emitted `<invalid_sequence_access>` for `` `ifdef`` / `` `ifndef`` conditional input. **Fixed in release `1.0.2` / schema `2`** (see the schema-`2` entry above and "Resolved defects" below). The `` `define`` / non-conditional surface was always unaffected.
- **Contract section:** `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md` → "Release 1.0.1 / Contract 1.0.1 Highlights — SVPP-Slice-1".
- **Machine-checkable inventory:** `generated/systemverilog_preprocessor_return_annotations.json` (64 entries) and its content-identical embedded mirror `rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json` (the contract-embedded copy omits only the cosmetic `raw_text` field).
- **Per-rule shapes:** [Top-Level Rules](rules-top-level.md); the schema-`1` row in [Schema Versioning](schema-versioning.md).

### Schema 0.1.0 / release 1.0.0 — foundation baseline

The pre-typing baseline.

- **Schema-version milestone:** `0.1.0` (first parser release: `1.0.0`).
- **State:** `grammars/systemverilog_preprocessor.ebnf` un-annotated except for the `systemverilog_preprocessor_file -> {type, items}` root. The AST dump was the recursive-envelope shape across all other rules (see [AST Envelope Structure](ast-envelope.md)).
- **Contract section:** the `0.1.0` row of the "Schema Versioning" table in `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md`.

## Resolved defects

`SVPP-0001` — `pp_if_branch.keyword` `<invalid_sequence_access>` (status `Released`; **fixed in parser release `1.0.2` / schema `2`**). *Historical (release `1.0.1`, schema `1`):* for `` `ifdef`` / `` `ifndef`` conditional input the `items[].body.if_branch.keyword` field was a malformed nested object containing three `"<invalid_sequence_access>"` strings instead of the keyword token — a bare positional `$1` bound to the inline `(kw_ifdef | kw_ifndef)` alternation group, the same emit-time defect class fixed for `rtl_const_expr` in RTL-CE-Slice-2. **Fix:** the inline alternation is lifted into the named rule `pp_if_keyword := kw_ifdef -> {kind: "ifdef"} | kw_ifndef -> {kind: "ifndef"}`; `pp_if_branch`'s bare `keyword: $1` now binds the clean named rule, so `if_branch.keyword` is the typed polarity object `{kind: "ifdef"}` / `{kind: "ifndef"}` with no `<invalid_sequence_access>` anywhere. The guard macro was always correct at the sibling `if_branch.macro`; the `` `define`` / non-conditional surface was always unaffected. Recorded (status `Released`) in `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` (`SVPP-0001`) and `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md` § "Resolved Defects — `SVPP-0001`"; the schema-`1`→`2` transition is shown with the pre-fix history kept honestly in the [Conditional Compilation](examples-conditional.md) worked example and the schema-`2` row of [Schema Versioning](schema-versioning.md).

## AST-shape corrections (audit-driven, not parser bugs)

`macro_formals` raw `{first, rest}` envelope (POST-SV-AUDIT.2.1, `PGEN-POST-SV-AUDIT-0002`; **corrected in parser release `1.0.3` / schema `3`**). *Historical (≤ release `1.0.2`, schema `2`):* `macro_formals := lparen macro_formal (comma macro_formal)* rparen -> {first: $2, rest: $3}` exposed the raw `[[comma, macro_formal], …]` iteration envelope at `pp_define.formals.rest`, a static-conclusive Category-A raw-envelope misuse (the `comma` carries no payload a consumer needs). **Correction:** the annotation was changed to the canonical extraction-spread `[$2, $3::2*]`, so `pp_define.formals` is now a clean flat `macro_formal[]` list (the count stayed 66 / 28; only `macro_formals`'s annotation form changed `return_object` → `return_array`). This is **not** a released-parser bug — there was no `<invalid_sequence_access>` and no crash; it is a deliberate audit-driven AST-shape correction, so it is tracked in `docs/POST_SV_AUDIT_LEDGER.md` and the schema-`3` Highlights, **not** in `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`. The schema-`2`→`3` transition is shown with the pre-fix history kept honestly in [Walking the AST](walking-the-ast.md#iterating-the-macro_formal_list-list) and the schema-`3` row of [Schema Versioning](schema-versioning.md).

## Bug ledger status

`docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` is the canonical per-bug tracker. It currently carries one sv_preprocessor row — `SVPP-0001` — surfaced internally during SVPP-MDBOOK worked-example authoring (no external downstream report), now at status `Released` (fixed in parser release `1.0.2` / schema `2`). The `1.0.3` POST-SV-AUDIT `macro_formals` Category-A correction did **not** add a ledger row — it is an audit-driven shape correction, not a released-parser bug (tracked via `docs/POST_SV_AUDIT_LEDGER.md`). When a downstream sv_preprocessor bug is accepted, it gets its own ledger row recording the reproducer bundle, root cause, fix proof, and the parser release it was fixed in; this index will then point at the relevant contract Highlights section for any accompanying shape change. Reports follow `docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md`.

## How to follow per-slice changes

Each shape-affecting slice after SVPP-Slice-1 (the `1.0.2` `SVPP-0001` fix was the first such slice; the `1.0.3` POST-SV-AUDIT `macro_formals` Category-A correction the second) gets:

1. A grammar change in `grammars/systemverilog_preprocessor.ebnf` (the `-> ...` annotation or restructure).
2. A manifest update in `rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json` (and the regenerated `generated/systemverilog_preprocessor_return_annotations.json`).
3. A parser-release / contract-version bump and a Highlights section in `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md`.
4. A row in [Schema Versioning](schema-versioning.md) tagging the milestone.
5. An entry in this changelog index summarizing the slice.
6. A regression-lock test pinning the new typed shape (`cargo test --lib --features generated_parsers systemverilog_preprocessor_ast_shape_contract`).

The live-book policy bundles all six in the same commit (the `1.0.2` `SVPP-0001` fix and the `1.0.3` POST-SV-AUDIT `macro_formals` correction both landed exactly that way). Because SVPP-Slice-1 already typed the full directive grammar, the `1.0.2` fix closed `SVPP-0001`, and the `1.0.3` correction flattened the `macro_formals` `{first, rest}` list to the clean `[$2, $3::2*]` array, the realistic future driver of new entries here is further bug-ledger-driven shape fixes, any remaining POST-SV-AUDIT dispositions, and annotating the remaining un-annotated leaf/text rules — not a long rule-by-rule campaign. The sv_preprocessor parser covers only the preprocessor directive surface (`` `define`` / `` `undef`` / `` `include`` / `` `timescale`` / `` `default_nettype`` / `` `celldefine`` / `` `endcelldefine``, conditional compilation, macro formals/defaults/bodies, and passthrough lines); for the full SystemVerilog language grammar see the `systemverilog` family.
