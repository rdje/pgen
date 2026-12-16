# Status and Distance to `Done`

**One question, answered by measurement: how far is this parser from `Done`, and how much of the
corpus passes today?**

A status label — `Mostly Done`, `In Progress` — says where a family sits on a ladder. It does not
say how far it still has to climb, and a reader who only sees the label has no way to tell whether
the remaining work is a week or a year. This page publishes the **distance** behind the label.

> This page is **DERIVED BY MEASUREMENT**. The block below is produced by
> [`scripts/report_family_status.sh`](../../../scripts/report_family_status.sh), which reads the
> done-bar audit, the task-tree index and — where one is wired — the family's corpus census, rather
> than any hand-maintained note. It is not kept in the page: the page's source holds the block's two
> marker lines, and the block is rendered each time this book is built (`systemverilog_preprocessor
> --markdown`). Where the family's corpus outputs are absent (a checkout that has not run the
> corpus), the built page shows a notice in its place. `--check
> docs/systemverilog_preprocessor_parser_book/src/status-and-distance.md` holds the block empty in
> the source and renderable. Every field, and the producer that answers it, is declared in
> `rust/test_data/grammar_quality/family_status_block_v0.json`.

## The three-leg bar, and what it takes to clear it

`Done` here is not a feeling about maturity. It is a three-leg bar, defined in the main book's
[Quality and Closure Model](../../book/src/quality-and-closure-model.md) and audited by
`scripts/audit_done_bar.sh`:

1. **Stimuli-generator proof** — the family's own generated samples close the loop with zero
   residual actionable-target debt.
2. **All our gates** — every gate covering the family is green *now* and is actually invoked by
   something. A gate nothing invokes is indistinguishable from a gate that does not exist.
3. **All the external test corpus, passing** — and a *triage* gate is not a conformance gate, a
   characterization is not a pass, and the **absence** of a corpus is an unmet leg, never an
   inapplicable one.

## Where `systemverilog_preprocessor` stands

<!-- BEGIN DERIVED: scripts/report_family_status.sh systemverilog_preprocessor --markdown -->
<!-- END DERIVED -->

## Why the label reads `Mostly Done` after release `1.0.28`

Release `1.0.28`, with preprocessing service `1.1.12`, closes the entry on white space (`SVPP-0072`): a form feed is read as a space
wherever white space may stand inside a line, by this parser and both readers of the service, and the service's older reader no
longer takes a vertical tab or a no-break space for white space. The release's own test found three more entries, none about
white space, and they are open (leaf `SV-CORPUS-GRAD.13c.2v.72`, the next release):

- the service's older reader accepts a condition that is no name, `` `ifdef +X ``, with a warning, and under the 2023 edition never
  evaluates a legal `` `ifdef ( ZERO ) ``, so it drops a group the default reader keeps (`SVPP-0073`);
- this parser takes a control character into an escaped name, where the standard admits the printable characters alone (`SVPP-0074`);
- the service's older reader reads no `` `define `` that follows other text on its line (`SVPP-0075`).

Two more were found on 2026-12-16 (leaf `SV-CORPUS-GRAD.13c.2v.73`, the same release), in the service's two readers alike:

- a block comment before a directive on its line makes the line text (`SVPP-0077`):

  ```text
  /* width */ `define W 7
  wire [`W:0] a;             // refused: `W is not defined
  ```

  This parser reads the directive. Until the release, put the comment on a line of its own or after the directive;
- `` `undefineall `` undefines nothing (`SVPP-0078`). Until the release, write one `` `undef `` for each macro.

The reproducers are `docs/tasks/artifacts/sv_corpus_grad/what_the_readers_read_apart/`. Leg 2 of the bar counts open entries, so
the label stays one step down.

## Why the label read `Mostly Done` from 2026-11-21 to release `1.0.28`

One entry was opened on 2026-11-21, read on release `1.0.27` (`SVPP-0072`). A form feed is white space: "White space shall contain
the characters for spaces, tabs, newlines, and formfeeds" (1800-2017 §5.3; 1364-2005 §3.2 the same). This parser takes a space and a
tab between a directive's word and what follows it, and no form feed:

- `` `define ``, a form feed, then `M 1` is refused by this parser and by the service's default reader, under every edition. So are
  `` `ifdef `` and `` `timescale `` with a form feed inside. The service's older reader passes them.
- In a block the compiler ignores, `` `\ `` followed by a form feed and `x` is accepted as an escaped name. With a space in the
  form feed's place it is refused, as it should be: an escaped name ends with white space and holds a character before it.

No file of the corpus holds a form feed, which is why no measurement showed it. The reproducers are
`docs/tasks/artifacts/sv_corpus_grad/a_form_feed_is_white_space/`; the leaf is `SV-CORPUS-GRAD.13c.2v.71`, the next release.
The SystemVerilog parser refuses a form feed between tokens too (`SV-0139`, the engine's layout skipper, leaf
`ENGINE-UNIVERSAL-SERVICES.129`), so a source that holds one passes the pipeline only when both are released.
Leg 2 of the bar counts open entries, so the label is one step down until then.

## Why the label read `Provisional (corpus pending)` at release `1.0.27`

Release `1.0.27`, with preprocessing service `1.1.11`, closes the four entries open since release `1.0.26` and one more found
while it was prepared (`SVPP-0067` to `SVPP-0071`; [the changelog](changelog-index.md) says what each was). A string literal
now continues over a line end only where the edition lets it: under the 1800 editions an odd run of backslashes before the
line end continues it, two are one escaped backslash; under 1364-2005 nothing does, since there a string "is contained on a
single line". The escaped quote `` `\`" `` is a token of a define's text wherever it stands under the 1800 editions, in a
conditional's group as outside one, and no token at all under 1364-2005. This parser and both readers of the service read
all of it alike, by the edition. No entry of this family's ledger is open, so leg 2 of the bar holds and the label returns to
`Provisional (corpus pending)`; leg 3, the external corpus with every refusal adjudicated, is what remains.

## Why the label read `Mostly Done` from release `1.0.26` to release `1.0.27`

One entry was found while release `1.0.26` was prepared and logged (`SVPP-0067`). It is in the preprocessing service, under the
1364-2005 edition only. That edition has none of the three special tokens IEEE 1800 gives a macro's text (`` `" ``, `` `\`" ``
and ```` `` ````). So under it `` `define M `\`"abc" `` defines `M` as a use of a macro whose escaped name is `` \`"abc" ``: a
grave accent, then a backslash, then every character up to the white space. Both readers of the service read the four bytes
`` `\`" `` as IEEE 1800's escaped quote, find a string literal that nothing closes, and refuse the define. This parser reads the
define right since `1.0.26`. Leg 2 of the bar counts open entries, so the label is one step down until the service's fix (leaf
`SV-CORPUS-GRAD.13c.2v.69`, the next release).

Two more entries were found on 2026-11-21, in this parser itself, while the release's chain ran. Both were read on the release
(`SVPP-0068`, `SVPP-0069`). Each is a string literal that this parser carries onto the next line where the edition ends it:

- Under the 2023 edition, `` `define M "a\\ `` with `b"` on the next line is accepted. The edition reads the two backslashes
  as one escaped backslash, so the line end is bare and the string has no end: "a line continuation sequence requires a third
  backslash" (1800-2023 §5.9.1). Both readers of the service accept it too (leaf `SV-CORPUS-GRAD.13c.2v.70`).
- Under 1364-2005, a string continued by a backslash before the line end is accepted. That edition's string is "contained on
  a single line", with no continuation at all (1364-2005 §3.6). Through the service the SystemVerilog parser refuses the text
  (leaf `SV-CORPUS-GRAD.13c.2v.69`).

A fourth was found while the next release was prepared (`SVPP-0070`). Under the 1800 editions a define's text may hold
the token `` `\`" ``, the escaped quote, wherever it stands (1800 §22.5.1: "The `` `define `` macro text can also include
`` `" ``, `` `\`" ``, and ```` `` ````."). Outside a conditional this parser reads the token. Inside a conditional's group,
since `1.0.26`, it reads a grave accent and an escaped name instead, so `` `define M `\`"/* `` is refused outside a group and
accepted inside one. Both readers of the service accept it in a block the compiler ignores. Under 1364-2005, which has no
such token, the escaped name is right.

The label stays one step down until those two leaves are released, together, in the next release.

- **What `1.0.26` settled.** How a define is read in a block the compiler ignores, because its condition is false. Such a block
  need only follow the language's lexical rules, and the standard does not say whether a define's own rules count there. The
  decision, from the standard's sentences: a define extends as it would compiled, so a backslash at the end of its line still
  carries it onto the next line; and its text is read by the lexical rules and by the edition's macro tokens. The example that
  moves: `` `ifdef X `` / `` `define M `\\ `` / `` `endif ``, `X` undefined. The last backslash carries the define onto the
  `` `endif `` line, the grave accent before it begins nothing, and the block has no end. Through `1.0.25` this parser and the
  default reader accepted it; both refuse it now, as the older reader did. Three texts move the other way: a define holding
  `` `\`"/* `` under the 2023 edition (one escaped name, which holds the comment opener), a 2017 define whose comment closes on a
  later line (`` `define M a /* b `` / `` `endif */ `` / `` `endif ``: the comment is an ordinary comment there), and a define
  with three grave accents in a row before an escaped name. Of the 29,524 short texts the readers' test reads in such a block
  under each edition, both readers now judge every one alike, but eleven under each IEEE 1800 edition: a macro string whose line
  ends in two backslashes, which the two readers read apart in a compiled block too (leaf `SV-CORPUS-GRAD.13c.2v.70`).
- **Two entries found and closed in the same release** (`SVPP-0066`), both in the older reader's reading of an ignored define:
  inside a macro string a backslash takes the character after it (`` `define M `"\p`" `` was refused), and a backslash that
  ends a define's line continues it and is no part of a name.
- **What the parser names in a conditional.** It cannot know whether a group is compiled, so a refusal there names a rule
  that holds either way, or both rules: a define split across a string literal (`macro_text_split_across_string_in_a_conditional`)
  and a grave accent that begins nothing (`backtick_outside_macro_in_a_conditional`). See [Top-Level Rules](rules-top-level.md).

## Why the label read `Provisional (corpus pending)` once more, from service `1.1.9` to release `1.0.26`

The entry found earlier the same day (`SVPP-0065`) is closed by preprocessing service `1.1.9`; this parser's release `1.0.25` is unchanged. The service's older reader now holds a block the compiler ignores to the lexical rules, as the default reader does. No entry of this family's ledger is open, so leg 2 of the bar holds and the label returns to `Provisional (corpus pending)`; leg 3, the external corpus, is what keeps it from going higher.

## Why the label read `Mostly Done` for part of 2026-11-20

One entry was found the same day and logged (`SVPP-0065`). It is in the preprocessing service, in its older reader (`expander=stage`, not the default): a block the compiler ignores, because its condition is false, may still hold only text that follows the language's lexical rules, and a string literal must end on its line. The older reader does not look at the strings of an ignored block, so `` `ifdef X `` / `` `define first_half "start of string `` / `` `endif `` passes it when `X` is not defined. The default reader refuses it. Leg 2 of the bar counts open entries, so the label is one step down until the fix (leaf `SV-CORPUS-GRAD.13c.2v.67`, release `1.0.26` with service `1.1.9`).

## Why the label read `Provisional (corpus pending)` again on 2026-11-20

Release `1.0.25` closed the last open entry of this family's ledger (`SVPP-0063`) and one more found while it was prepared (`SVPP-0064`). Leg 2 of the bar counts open entries, and with none open the label returns to the one it held before 2026-11-12. It cannot go higher yet: leg 3, the external corpus passing, is still pending (the status block above says why).

- **What `1.0.25` fixed.** Used without the preprocessing service, the parser accepted a define whose text opens a string literal and does not close it: `` `define first_half "start of string ``, the standard's own example of illegal syntax (a macro's text "shall not be split across ... String literals"). The service refused it; the parser refuses it now, at the define, and names the rule when asked. Under the 2023 edition a quotation mark between two `` `""" `` tokens starts a string literal, as the standard says, where both the parser and the service read it as a character.
- **How they were found:** the first by the texts written for two of the service's entries (`SVPP-0060`, `SVPP-0061`); the second by reading the 2023 edition's sentence on the token `` `""" `` before the release's grammar was frozen. A reference tool is a witness, read at its latest version: Verilator 5.054 refuses both texts, Icarus 13.0 accepts both.

## Why the label read `Mostly Done` from 2026-11-12 to 2026-11-20

The label read `Provisional (corpus pending)` when release `1.0.18` shipped. It moved one step down the same day, because two defects were found in that release and logged. Leg 2 of the bar counts the open entries of the released-parser bug ledger (`docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`), and a family with one cannot hold the higher label.

- **Release `1.0.19` closed those two and a third found while closing them** (`SVPP-0035`, `SVPP-0036`, `SVPP-0037`): the parser's tree closes a macro's argument list where the preprocessing service closes it.
- **Release `1.0.20` closed two more** (`SVPP-0038`, `SVPP-0039`): a quotation mark is read by the edition. A string that crosses a line end with no backslash closes no argument list, and under the 2023 profiles three quotation marks open a triple-quoted string in passthrough text, in an argument list and in a default value. See the [changelog](changelog-index.md).
- **Release `1.0.21` closed eight more** (`SVPP-0040`, `SVPP-0041`, `SVPP-0043` to `SVPP-0048`): a macro's text is read by its tokens. Under the 2023 edition a [triple-quoted string](glossary.md#triple-quoted-string) is one string wherever it stands, and the standard's own multi-line example is accepted. A [macro string](glossary.md#macro-string) is the string it builds: a comment after it is cut, and `//` inside it is part of the string. Five of the eight were open before the release; three were found by a test the release built. See the [changelog](changelog-index.md).
- **Release `1.0.22` closed four more** (`SVPP-0049`, `SVPP-0050`, `SVPP-0053`, `SVPP-0054`). A backslash in a macro's text is read as the standard's sentences read it: immediately before a line end it continues the line, wherever it stands; before anything else it begins an [escaped name](glossary.md#escaped-name-in-macro-text), in which a quotation mark or a comment opener is a character. A string continued over a line in a macro is one piece of the tree. And the preprocessing service reads an escaped identifier as one name in ordinary source and in a macro's arguments; before, a legal file with a quotation mark inside such a name could be refused. See the [changelog](changelog-index.md).
- **Release `1.0.23` closed four more** (`SVPP-0055`, `SVPP-0051`, `SVPP-0056`, `SVPP-0057`). An [escaped name](glossary.md#escaped-name-in-macro-text) in a define ends before a backslash that continues the line. Inside a macro string a macro with an escaped name is expanded. A backslash at a line's end inside a formal list is kept. And a position after a cut line maps to the column it stands at. Two of the four were found while the release was prepared, and one count was corrected: the first entry said three short texts per edition, and reading the rows found nineteen.
- **Release `1.0.24` closed three more** (`SVPP-0052`, `SVPP-0058`, `SVPP-0059`). A [macro string](glossary.md#macro-string) closes on its [logical line](glossary.md#logical-line-of-a-macros-text): the service reads the macro strings of a define once, and each `` `" `` carries what it is. Under the 2005 and 2017 editions a define whose line ends inside a block comment is refused. And generated test texts hold white space after an escaped name. The second was found by a control text for the first; the third by the release's own generation screen.
- **Preprocessing service `1.1.7` closed two more** (`SVPP-0060`, `SVPP-0061`), with no release of this parser. Both were about what a [macro string](glossary.md#macro-string) means, and the standard's sentences decided both.
- **One entry stayed open, so the label stayed** (`SVPP-0063`, until release `1.0.25`). It is in this parser. The standard is the judge of each; a reference tool is a witness, read at its latest version.
- **The first one closed.** Inside a string literal that itself stands inside a macro string, a macro argument was replaced. `` `define F(p) `"a "p" b`" `` makes `` `F(1) `` the text `"a "1" b"`. The standard says a quotation mark inside a macro string starts a string literal, and that nothing is substituted within a string literal, so the `p` stays. It stays now, and an option of the service selects the other reading. By text, no corpus define names an argument in such a literal. (This page also said that a macro used in such a literal must not be expanded. The standard leaves two readings of that, and the service's is unchanged: the [service chapter](preprocessing-service.md) says why.)
- **The second one closed.** `` `define F(p) `"p `` opens a macro string that nothing closes. The standard says a macro's text shall not be split across a string literal, and gives an example of exactly that as illegal syntax. The service accepted the define and wrote `"q"` for `` `F(q) ``: a closing quotation mark of its own. It refuses the define now, with that sentence. Two corpus defines have the form, both refused already for another quotation mark they leave open.
- **A third question, rejected.** Any other `` `" `` that nothing closes is refused by the service. One reference tool accepts such text, so the refusal was logged as a report (`SVPP-0062`). The same sentence of the standard settles it: the refusal is right, and that tool accepts what the standard calls illegal.
- **How they were found:** the first by the [readers' differential](glossary.md#readers-differential), with a population release `1.0.24` gave it (a quotation mark, a continuation, a `` `" `` and a formal, at up to seven symbols); the second by reading the service against the clause.
- **The open one, found by the texts written for those two.** This parser, used without the service, accepts a define whose text opens a string literal and does not close it: `` `define first_half "start of string ``. That is the standard's own example of illegal syntax. The service refused it; the parser's tree held the quotation mark as a character. The parser refuses it too since release `1.0.25`.
- **Who closed it:** leaf `SV-CORPUS-GRAD.13c.2v.65`, svpp release `1.0.25` (2026-11-20). The label returned to `Provisional (corpus pending)` in that commit.
- **A correction to the bar itself, made with release `1.0.19`:** the check that counts a family's open entries had not counted an entry whose ledger row names a component of the family beside the family's name (`DONE-BAR.5j`). Of the ledger's 300 rows, two had been invisible to it.

## How to read this block

The **corpus** line does not print a pass rate, and it says why rather than leaving a blank: a blank
reads as *nothing to see* and a zero reads as *done*. The reason is one of a small set of classes
derived from the done-bar register — whether the language has a third-party corpus at all, whether
one is wired here, and whether the corpus question for a subset language has been ruled on — and
where a count is genuinely owed, the block names the leaf that owes it.

The **remaining-work** line counts the task trees still open whose work is attributed to this
family, plus the cross-cutting trees that can gate any family. The item is a *tree*, not a leaf,
because a leaf's status is free prose; the block says so in place rather than implying a precision
it does not have. Where the two prose arms — the tree index and the tree file's own metadata —
disagree, the tree is counted **open** and flagged: over-reporting is the only safe direction for a
list that says how much is left.

## How this page stays true

- One producer emits both renderings — the brief form reported in the engineer's completion
  messages and the thorough block above — so the two cannot tell different stories.
- `--check` re-derives the block and diffs it against what is published here, refusing on any
  difference. Republishing is the only way to change a number on this page.
- The block is derived from the **tracked tree alone**. Legs 1 and the *green-now* half of leg 2
  rest on gate artifacts under `rust/target/`, which is never tracked, so publishing this machine's
  reading of them would make the check fail on a fresh clone. Run
  `bash scripts/audit_done_bar.sh` to see what the gate artifacts in *your* tree say.

## The expansion stage is a sibling deliverable

The parser this book documents reads compiler directives into an AST. Executing them — expanding a file
so the SystemVerilog parser reads text with IEEE 1800-2017 clause 22 already applied — is the
**expansion stage** (`rust/src/families/systemverilog/preprocessor.rs`, the SystemVerilog family's own component behind the engine's neutral preprocessing stage since `ENGINE-UNIVERSAL-SERVICES.113`), a sibling deliverable owned by the `SVPP-EXPANSION`
tree listed above, not a leg of this family's `Done` bar. Its contract is the SV integration contract's
*"Front End — the preprocess→parse pipeline"* section; its live measurement — the corpus parsed through
`parseability_probe --preprocess` under a derived context and library, read twice against the raw lane —
is the SV parser book's chapter
[*The preprocess→parse pipeline*](../../systemverilog_parser_book/src/preprocess-parse-pipeline.md).
The corpus line above stays NOT MEASURED for exactly that reason: no corpus of directive *files* is wired;
the expansion's corpus is the SystemVerilog family's, and it is measured there. The next section is the
first reading of THIS parser over that corpus; it is not yet the family's leg-3 assertion (wiring it is
`SV-CORPUS-GRAD.13c.2v.10`).

## The SystemVerilog corpus, read by this parser (2026-10-17)

Every file a SystemVerilog tool compiles is input to the preprocessor, whatever its SystemVerilog verdict.
So the corpus the SystemVerilog lanes read — 16,336 files, the path column of
`stimuli/sv/characterization/results.tsv` — asks this parser one question per file: does the directive
structure parse? The census
(`docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/census.py`) runs the **generated** parser inside the
release `parseability_probe` (`--parse systemverilog_preprocessor`), never the interpreter, and classes every
rejection by the backtick word that opens the line where the parse stopped.

**Release `1.0.7`: 4,477 of the 16,336 files are rejected** (`census.md` beside the script):

| what opens the line where the parse stops | files |
|---|---:|
| a text macro usage (§22.5.1) — `` `uvm_object_utils(c) ``, `` `ASSERT(…) `` | 4,182 |
| a clause-22 directive the grammar does not derive — `` `begin_keywords `` 93, `` `resetall `` 69, `` `line ``, `` `pragma ``, … | 243 |
| no backtick word (a string or comment inside macro text, a one-line conditional, …) | 52 |

The dominant class is a grammar gap, not a corpus property: a passthrough line could not *begin* with a
backtick, so any line that opens with a macro usage — most UVM and OpenTitan code — was refused. Five more
defects surfaced beside it, two of them wrong trees for input the parser accepted:

- a backslash-continued `` `define `` body was cut at its first line (`"a + \"`, the continuation read as a
  separate line) — 38 corpus files;
- `` `define M (x) y `` was read as a function-like macro; §22.5.1 makes it object-like, because the
  parenthesis does not follow the name immediately;
- `` `include "a.sv" x `` was accepted, where §22.4 allows only white space or a comment on the line;
- `` `\`" ``, and a backtick inside a plain string or a `//` comment in macro text, were refused;
- `` `include `home(myfile) `` was refused, which §22.5.1 licenses in both editions.

All of them are fixed together in release `1.0.8` (task leaves `SV-CORPUS-GRAD.13c.2v.1` – `.7`). **Release `1.0.8`,
measured with the same census on the generated parser, against the `1.0.7` probe:**

| reading | files |
|---|---:|
| rejected at `1.0.7`, accepted at `1.0.8` | 4,413 |
| rejected by both | 64 |
| accepted by both | 11,859 |
| accepted at `1.0.7`, rejected at `1.0.8` | **0** |

Of the 11,859 files both releases accept, **11,790** produce a byte-identical tree; the **69** whose tree moved are each
explained — 38 by the continuation fix (the `1.0.7` define body ended in a `\`), 31 by the string-literal atom (a plain
string in macro text is no longer split at its punctuation). The 64 files `1.0.8` still rejects are each read and
written down in `residual_dispositions.tsv`, which the census refuses to run without:

| disposition | files | what it means |
|---|---:|---|
| the suite's own error test | 34 | sv2v `test/error/*`, sv-tests `*-illegal` / `*-invalid`, verilator `*_bad`, iverilog `CE` — refused at the construct the suite names |
| refused by a clause | 16 | a Verilog-AMS `begin_keywords` specifier (§22.14), a directive spread over lines (IEEE 1800-2023 §22.2: *"compiler directives shall be all on one line"*), a directive with a missing argument, a `pragma` whose expressions lack Syntax 22-8's comma |
| valid text the parser must accept — ordered fixed | 12 | IEEE 1800-2023's `` `ifdef ( expr ) `` and a macro inside `` `line `` / `` `timescale `` (licensed in every edition: a defined macro *"can be used anywhere"*) — `.13c.2v.9`; an escaped-identifier macro name (`.8`); a conditional on one line (`.10`) |
| a malformed directive inside a skipped group | 2 | §22.6 asks only lexical validity there: the directive must be SKIPPED, not rejected — a gap ordered fixed by the director (2026-10-18), `.10` |

The census is not yet this family's leg-3 assertion (the derived block above still reads NOT MEASURED); wiring it is
`SV-CORPUS-GRAD.13c.2v.10`.

### Wrong verdicts the census of refusals could not see (found 2026-10-18; FIXED in release `1.0.9`)

The census above reads the files this parser REFUSES. A file it wrongly ACCEPTS never reaches the disposition table, and
designing the next release found five such defects in `1.0.8` (the last two by measuring its first prototype over the
corpus, which compares every accepted tree):

| defect | what `1.0.8` does | measured |
|---|---|---|
| `SVPP-0010` — a block comment spanning lines is not opaque when it opens after code | reads a directive keyword on a line inside the comment as a directive | 1 corpus file accepted with a wrong tree: Surelog `tests/PPComment/dut.sv` gets an `else_branch` its source comments out (first counted as 4 — a comment opening at a line's start was already read correctly) |
| `SVPP-0012` — text after a conditional directive on its line | records `` `ifdef X  code `` 's code as the directive's `tail`, and after `` `elsif X `` as part of the condition | verilator `t_preproc_ifdef.v` accepted with a wrong tree; the same root refuses a one-line conditional |
| `SVPP-0014` — a define body that runs on | `` `define X a `` then a line `(b) more` is ONE define whose body holds `(b) more`, and `` `define M(a /* c */, b) `` takes two formals | 0 corpus files take the shape; found reading the grammar's punctuation terminals |
| `SVPP-0013` — a formal list over several lines | reads `` `define EXHAUST(typ, `` / `left1, …) \` as an object-like macro with text `(typ,` | sv2v `test/core/dimensions.v`, OpenTitan `cip_base_vseq__tl_errors.svh` |
| `SVPP-0011` — a passthrough line is not lexed | accepts a string literal left open at its line end | 7 suite error tests accepted (sv2v `test/error/string_literal_eof.sv`, verilator `t_parse_eof_str_bad.v`, …) |

An example of the first — the release's tree for this input has an `else` branch:

```systemverilog
`define USE_BOOTMODE_TEST
`ifdef USE_BOOTMODE_TEST
   assign c= d;/*
`else
   assign c= 1'b0;*/
`endif
```

IEEE 1800-2023 §22.2: *"Directives are not recognized within comments or string literals"* — the `` `else `` is comment text,
so the conditional has one branch. All five are fixed in release `1.0.9` (below), whose census reads the other half too: the corpus's preprocessor-themed
suite error tests, every one the parser accepts given a written reason.

## Release `1.0.9`, measured (2026-10-18)

Release `1.0.9` reads each IEEE edition through a profile ([Editions and Profiles](profiles.md)), lexes passthrough
text, lets a directive begin anywhere on a line, and records a conditional group's line that does not parse instead
of refusing it. The same census, on the GENERATED parser, against the `1.0.8` probe — one reading per edition:

| reading | files | accepted | refused | fail → pass | pass → fail | trees moved |
|---|---:|---:|---:|---:|---:|---:|
| default — IEEE 1800-2017 | 16,336 | 16,248 | 88 | 14 | 38 | 82 |
| `sv_2023` — IEEE 1800-2023 | 16,336 | 16,241 | 95 | 11 | 42 | 77 |
| `verilog_2005` — IEEE 1364-2005, over its own lane | 2,943 | 2,887 | 56 | 3 | 55 | 4 |

Every refusal of every reading has a written disposition (`residual_dispositions.tsv`, `…_sv_2023.tsv`,
`…_verilog_2005.tsv`), and no reading carries a "gap to fix" any more:

| disposition | default | `sv_2023` | `verilog_2005` | what it means |
|---|---:|---:|---:|---|
| the suite's own error test | 53 | 53 | 1 | refused at the construct the suite names |
| refused by a clause | 32 | 32 | 8 | a Verilog-AMS `begin_keywords` specifier, a string split between a macro and its usage, `` `" `` outside macro text, a comment between formals, an empty formal list, … |
| an edition contrast | 3 | 10 | 47 | valid under another edition and refused under this one (`"1800-2023"` under 1800-2017; a directive over several lines under 1800-2023; `` `" `` under 1364-2005) |

**The over-acceptance half.** The census now also selects the corpus's preprocessor-themed suite error tests by each
suite's naming convention — 82 files — and requires a written reason for every one the parser accepts. The default
reading refuses 47 and accepts 35: 19 are errors of the expansion stage (macro arity, undefined or recursive macros,
include loops, unpaired `` `end_keywords ``), 14 are SystemVerilog's (elaboration, a stray token, following text, placement
inside a module), 2 are tool lints, not LRM errors (a third, verilator's `PREPROCZERO` warning, is accepted under `sv_2023` only). None is an error of the directive structure.

**The certificate.** The grammar's generated samples reach forms no corpus file holds. The first `1.0.9` build was not
fully certified (4 rules UNKNOWN, 101 refused samples over 32 seeds); each refused sample was read, three were parser
defects (fixed — a define ending the file after white space, a comment-only formal default, macro actuals read
without lexing, ledger `SVPP-0015`) and the rest token boundaries now declared for generation. On the `1.0.11` grammar the certificate is clean at its bar — seed 0, 40 samples: **222 rules · 210 witness · 12 proof · 0 unknown, fully certified, 0 refused samples** — and the union of the three profiles is fully certified, as it is at each of 32 seeds. Generated text the parser refuses is read, never discounted. `1.0.9`'s seed 21 read as a macro usage's actual list one `)` short; that was a stray `{` and a later stray `}` read as a pair, and `1.0.11` closes it (*Generation sample* in the [Glossary](glossary.md)). One generation hazard was still open at `1.0.11`, once in about 16,000 samples: a macro text's `//` comment composed with a block comment continued by a backslash, inside one regex, which the parser rightly reads as the comment reaching the continuation. Release `1.0.12` closed it where it was found, inside a text run (`SV-CORPUS-GRAD.13c.2v.18`). It was still open in one other place, found on 2026-11-10 after release `1.0.15`: the same pair with the block comment in the white space between two fragments, which the generator wrote about once in 16,000 samples under `verilog_2005`. Release `1.0.16` closed it (`SV-CORPUS-GRAD.13c.2v.32`, ledger `SVPP-0030`). Two more have been found and closed since `1.0.14`. Under `sv_2023`, an empty string written directly before another quotation mark, which IEEE 1800-2023 §5.9 reads as the opening of a triple-quoted string (about once in 32,000 samples; closed by `1.0.15`). Under `sv_2023_tolerant`, two spaces written between an escaped macro name and its parameter list, which the parser reads as a macro without parameters (about once in 200 samples; found the first time that profile was stress-tested, closed by `1.0.16`, `SV-CORPUS-GRAD.13c.2v.33`, ledger `SVPP-0031`). In each the parser was right, and no text a user writes was affected. The release's stress test reads 48,000 samples under each of four profiles (twelve seeds; through `1.0.14` it read 16,000 under three), with 0 refused at `1.0.16`. No generation hazard is known to be open. The 2023 form of the pair above was checked after `1.0.16` (`SV-CORPUS-GRAD.13c.2v.34`): under the two 2023 profiles a block comment may hold a newline with no backslash, and one written between two fragments after a `//` comment would be refused, rightly. The generator cannot write it. It draws a pattern's characters from printable ASCII only, so that comment never holds a newline (7,691 written in 48,000 samples under `sv_2023`, none holding one). A stress test is a sample of that size and not a proof.

The census is still not this family's leg-3 assertion (the derived block above reads NOT MEASURED); wiring it is
`SV-CORPUS-GRAD.13c.2v.10`'s remaining item.
