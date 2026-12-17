# Preprocessing as a Service — the Expander over the svpp AST

> **Status (2026-12-17): contract `1.1`, service release `1.1.13`.** `1.1.13` (`SV-CORPUS-GRAD.13c.2v.72`, `.73`; with svpp `1.0.29`) reads a directive wherever it stands on its line: after a block comment, which is passed on as text, and after other text. `` `undefineall `` undefines every macro the source defined, and keeps one given from outside. The older reader refuses a condition that is no name and evaluates the expressions of 1800-2023 §22.6, as the default reader did. `` `include `` after other text and `` `line `` after anything are refused in a compiled group (§22.4, §22.12), and an escaped name holds printable ASCII characters alone (§5.6.1). Nothing of the service is open in the ledger. Before it, `1.1.12` (`SV-CORPUS-GRAD.13c.2v.71`; with svpp `1.0.28`) reads white space as the standard lists it ("White space shall contain the characters for spaces, tabs, newlines, and formfeeds", 1800-2017 §5.3, 1364-2005 §3.2): a form feed separates a directive's word from what follows it, stands before a directive on its line and in a formal or an actual list, and ends an escaped name, in both readers; the older reader no longer takes a vertical tab, a no-break space or another character of Unicode's white space for white space. Before it, `1.1.11` (`SV-CORPUS-GRAD.13c.2v.70`, `.13c.2v.69`; with svpp `1.0.27`) reads a
> string literal, a macro string and the escaped quote by the edition, in both readers. Inside a string literal or a macro string a backslash takes the
> character after it, so of a run of backslashes before a define's line end only an odd one continues it: `` `define M "a\\ `` with `b"` on the next line
> is refused (1800-2023 §5.9.1, ledger `SVPP-0068`). Under 1364-2005 no backslash continues a string literal (§3.6, `SVPP-0069`), and IEEE 1800's tokens
> `` `" ``, `` `\`" `` and ```` `` ```` are none: `` `define M `\`"abc" `` is a usage of an escaped name, accepted (`SVPP-0067`). Under IEEE 1800 the escaped quote
> is a token wherever it stands in a define's text, in a block the compiler ignores too (`SVPP-0070`). The older reader refuses a grave accent that begins
> no token at the define, and under 1800-2023 a define whose block comment never closes (`SVPP-0071`). Nothing of the service is open in the ledger.
> Before it, `1.1.10` (`SV-CORPUS-GRAD.13c.2v.68`; with svpp `1.0.26`) reads a define in a block
> the compiler ignores as it would extend compiled, by the lexical conventions and the edition's macro-text tokens, in both readers: `` `define M `\\ `` before
> an `` `endif `` is refused by both (the backslash carries the define onto the `` `endif `` line), `` `define M `\`"/* `` is accepted under every edition (one
> escaped name), and a 1800-2017 define whose comment closes on a later line is accepted. Inside a macro string a backslash takes the character after it
> (ledger `SVPP-0066`, the older reader). The default reader names a stray grave accent in a conditional's group as such. One entry of the service is open:
> under the 1364-2005 profile both readers read IEEE 1800's `` `\`" `` token (ledger `SVPP-0067`, the next release).
> Before it, `1.1.9` (`SV-CORPUS-GRAD.13c.2v.67`; no release of the parser) holds a block the compiler
> ignores to the lexical conventions in the older reader too (1800 §22.6, 1364-2005 §19.4): through `1.1.8` that reader passed a string literal that nothing
> closes in an ignored block, and nothing after it reads such a line (ledger `SVPP-0065`). Nothing of the service is open in the ledger.
> Before it, `1.1.8` (`SV-CORPUS-GRAD.13c.2v.65`; with svpp `1.0.25`) reads a quotation mark between the two
> tokens of a `` `""" `` macro string as the start of a string literal, as it reads one between two `` `" `` (1800-2023: "the use of \" or \"\"\" always starts a string
> literal"), so a define whose `` `""" `` macro string holds one that nothing else closes is refused where it is read. Nothing of the service is open in the ledger.
> Before it, `1.1.7` (`SV-CORPUS-GRAD.13c.2v.64`; no release of the parser) read a string literal inside a macro string as a string
> literal: a macro argument named in it stays as written unless the option `plain_string_substitution` asks otherwise. And it refuses a define whose text opens a macro
> string that nothing closes. Before it, `1.1.6` (`SV-CORPUS-GRAD.13c.2v.56`, `.13c.2v.62`; with svpp `1.0.24`) closed a macro string on its logical line:
> it reads the macro strings of a define once, with what the joiner of the define's lines knows, and each `` `" `` carries what it is into every expansion. Under the
> 2005 and 2017 editions its default reader refuses a define whose line ends inside a block comment, as its older reader does.
> Before it, `1.1.5` (`SV-CORPUS-GRAD.13c.2v.55`, `.13c.2v.60`, `.13c.2v.61`; with svpp `1.0.23`) expanded a macro with an
> escaped name inside a macro string, keeps a backslash that ends a line inside a formal list, and maps the rest of a cut line to the columns it stands at.
> Before it, `1.1.4` (`SV-CORPUS-GRAD.13c.2v.54`; with svpp `1.0.22`) read an escaped identifier as one name
> wherever it stands: in a macro's text, where a quotation mark, `//` or `/*` inside the name opens nothing and a backslash before a line end continues the
> line; in a macro's arguments; and in ordinary source. Before it, `1.1.3` (`SV-CORPUS-GRAD.13c.2v.50`, `.13c.2v.52`, `.13c.2v.53`; with svpp `1.0.21`) read a macro's
> text by its tokens. Under 1800-2023 a triple-quoted string is one literal wherever it stands. A [macro string](glossary.md#macro-string) is the string it
> builds, from its `` `" `` to the `` `" `` that closes it: `//` inside it is part of the string, and a comment after it is cut. A
> [paste](glossary.md#paste) is one token. After a usage over several lines both readers ask the joined line what is open. Four things found on the way are
> open (ledger `SVPP-0049`, `SVPP-0050`, `SVPP-0051`, `SVPP-0052`; see [Status and distance](status-and-distance.md)). Before it, `1.1.2` (`SV-CORPUS-GRAD.13c.2v.51`) closed a crash: a
> character outside ASCII that stands outside a comment and a string, such as the `é` of `module m; wire é; endmodule`,
> ended the process under both readers. The service now returns on every text, and a test holds that. Release `1.1.1`
> (2026-11-13, `SV-CORPUS-GRAD.13c.2v.48`) was a correction
> of the older reader: a string that crosses a line end with no backslash before it no longer closes a macro's argument
> list, and under 1800-2023 three quotation marks open a triple-quoted string. The default reader already refused such a
> text, and no corpus reading moves. **Open, found the same day:** outside an argument list the service still reads a
> triple-quoted string one quotation mark at a time (closed by `1.1.3`). Under the 2023 profiles an argument could be substituted, and a macro
> usage expanded, inside such a string when it holds a quotation mark of its own, and the standard's example of a
> multi-line one in a macro definition is refused (ledger `SVPP-0041`, release `1.0.21`; the texts are in
> `docs/tasks/artifacts/sv_corpus_grad/triple_quoted_string_outside_lists/`). Release `1.1.0` (2026-11-11,
> `SVPP-EXPANSION.9.3`(d) part 3) was the switch: the
> directives are read by this grammar's own parser: the *tree reader*, the expander over the svpp AST, is the reader
> nobody has to name. The line-oriented *stage* stays selectable (`expander=stage`, `--expander stage`,
> `Engine::Stage`), and a build without this grammar's parser carries the stage alone. The three corpus readings moved by
> 39, 47 and 39 rows of 16,336, every one to a refusal at the preprocessor held to a clause: *What the switch moved*.
>
> **Before the switch (the status of 2026-11-07, kept as written; in it and in the dated lines below "the default
> reader" is the stage):** contract `1.0` (`SVPP-EXPANSION.9.2`). The expander over this grammar's AST exists behind
> `expander=tree` for every item kind the grammar yields (`.9.3`(a) – (d)); a line the grammar rejects is refused with the
> clause the stage names; the three pipeline-lane readings under the tree are read and adjudicated row by row
> (sv_2017, sv_2023, sv_2023_tolerant) and were re-read on `1.0.13`'s pinned probe on 2026-11-07 (`PGEN-SVPP-EXPANSION-0070`:
> sv_2017 `files=16336 pass=12706 fail=3098 pp_fail=532`, sv_2023 `pass=12740 fail=3056 pp_fail=540`, sv_2023_tolerant `pass=12762 fail=3042 pp_fail=532`; see *What the switch will move*). On the pinned probe of 2026-10-28, after the `.121` levers, the tree's per-file seconds
> summed 46–48 % lower, 3.0–4.9× the stage's (`PGEN-SVPP-EXPANSION-0069`). The stage stays the default reader until the tree's
> per-file cost — 11× the stage's on the debug probe the lanes pinned until `1.0.14`, the svpp parse of every unit file, routed
> `ENGINE-UNIVERSAL-SERVICES.121` — has a measured mitigation (its first two levers landed 2026-10-27, `PGEN-ENGINE-UNIVERSAL-SERVICES-0198`: the svpp debug bare parse of `uvm_component.svh` 1.20 s → 0.85 / 0.79 s; the third, the expander's item parses under the fused twin, landed the same day as L0 (`PGEN-ENGINE-UNIVERSAL-SERVICES-0199`: the chain's debug whole-pipeline clock does not resolve L0 (tree 107.75 / 113.96 → 75.52 / 80.34 → 90.64 / 79.39 s user, while the stage reader L0 cannot touch read 86.16 / 85.69 → 63.38 / 63.95 → 71.29 / 70.18 s — the instrument's noise is above L0's share); the RELEASE clock on the two pinned probes of one build profile (`0f689f8afb22` = B1, `14323e77c004` = L0, five runs each at a quiet host): tree 7.46–7.79 s → 6.94–7.50 s user, the stage control 6.40–6.71 → 6.65–6.78 s, the svpp phase being ~1.3 s of that pipeline; the DIRECT witness, `sample` over the whole preprocessing phase: under B1 the svpp parser's 1,166 sampled frames carry 0 `cascade_<rule>` frames (the protocol graph only), under L0 the 1,201 frames carry 184 `cascade_<rule>` frames — the fused twin runs on the expander's path); the lane's per-file cost re-reads on the `1.0.10` ceremony's rebuilt pinned probe).** This chapter describes a service whose contract
> (`docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_EXPANSION_CONTRACT.md`) is at `1.0`: the typed Rust API, the file
> provider, the typed refusal and the probe's emit flags are live, and a currency gate
> (`scripts/check_svpp_expansion_contract_currency.sh`) holds the contract's every vocabulary and version equal to the
> code at every commit. The remaining surfaces land in two measured steps (`.9.3`, `.9.4`). Every paragraph below says
> which of its statements is **live today** and which is **contracted for** a named step. Nothing here is a promise
> without a step.
>
> **Measured so far, newest first** (each line is one commit; its leaf in `docs/tasks/SVPP-EXPANSION.md` holds every number):
> - 2026-12-17, `PGEN-REGEX-PCRE2-0103`, service `1.1.13` with svpp `1.0.29`: a directive is read after a comment and after text; `` `undefineall ``
>   undefines; the older reader reads conditions by the parser's rule; five entries closed (`SVPP-0073` to `SVPP-0075`, `SVPP-0077`,
>   `SVPP-0078`). Both readers over the 16,336 corpus files, against service `1.1.12`, under `sv_2017`, `sv_2023` and `verilog_2005`: 26 readings of ten files move, and the readers differ on no reading on which they agreed before. Five more agree (one, three and one under the three editions), and two that the older reader passed are now refused by both, as the default reader did: in each the older reader now judges a condition by the parser's rule. In ten that both refuse, only the older reader's words move. In the other nine, of Icarus Verilog's `br_gh782` files, a directive behind a comment is now read by both readers, so each records more places and events; the readers differed on those files before.
> - 2026-11-22, `PGEN-SV-CORPUS-GRAD-0536`, service `1.1.12` with svpp `1.0.28`: white space read as the standard lists it, in both readers; one entry closed
>   (`SVPP-0072`), three opened (`SVPP-0073` to `SVPP-0075`). The readers' test of white space over 22 places and three editions: a form feed and a tab
>   read as a space in every one (88 readings per edition), the readers agree on every other character but in 37 pinned places. Both readers over the 16,336 corpus files, against service `1.1.11`, under `sv_2017`, `sv_2023` and `verilog_2005`: no row of the replay differs, in its class or in either reader's words. No file of the corpus holds a form feed, a vertical tab, a no-break space or another character whose reading moved.
> - 2026-11-21, `PGEN-SV-CORPUS-GRAD-0534`, service `1.1.11` with svpp `1.0.27`: a string literal, a macro string and the escaped quote read by the
>   edition, in both readers; five entries closed (`SVPP-0067` to `SVPP-0071`). The readers' standing differential compared on both builds, every text: 10,542
>   readings of the older reader move to the default reader's, none the other way; the readers' test of an ignored block 0 in every class. Both readers over the 16,336 corpus files, against service `1.1.10`: under the 1800 profiles no verdict and no message moves. Under `verilog_2005` the older reader refuses 585 files it passed and the default reader already refused (IEEE 1800's macro tokens in a define, a grave accent that begins nothing under 1364-2005; the default reader's message unchanged), and the default reader refuses 7 files both readers passed, whose string literal a backslash carries over a line (one in the 2005 lane, iverilog `string12.v`; the older reader does not refuse them: it hands an open string literal in compiled text to the parser after it, under every edition). In 86 files both builds refuse, a message moves: the older reader's in 84 (it now refuses at the define), the default reader's in 3 (two refused at the continued literal before the file's other defect, one define no longer read as split across a string). No file moves to accepted.
> - 2026-11-21, `PGEN-SV-CORPUS-GRAD-0531`, service `1.1.10` with svpp `1.0.26`: how a define in an ignored block is read, decided from the standard's
>   sentences (an item's extent does not depend on whether its block is compiled); one defect found and closed (`SVPP-0066`), one found and left open (`SVPP-0067`).
>   The readers' test of an ignored block, two forms more (29,524 short texts per edition): both readers judge every text alike but eleven under each 1800
>   edition, a macro string whose line ends in two backslashes (leaf `SV-CORPUS-GRAD.13c.2v.70`).
> - 2026-11-20, `PGEN-SV-CORPUS-GRAD-0529`, service `1.1.9`: one defect closed (`SVPP-0065`), decided by the standard's sentence on an ignored block.
>   The older reader passed 6,390 of 14,762 short texts in an ignored block (one population, 1800-2017) that the default reader refuses; it passes none now.
>   The default reader's output was not touched; both readers over every corpus file under three profiles: no file refused by the older reader alone.
> - 2026-11-20, `PGEN-SV-CORPUS-GRAD-0524`, service `1.1.8` with svpp `1.0.25`: one defect closed (`SVPP-0064`), decided by 1800-2023's sentence.
>   Between the two tokens of a `` `""" `` macro string a quotation mark was a character: `` `define T `"""5" disk`""" `` expanded `` `T `` to `"""5" disk"""`.
>   The standard: "the use of \" or \"\"\" always starts a string literal and shall have a corresponding terminating delimiter". The define is refused.
>   The service's output was compared for every corpus file under three profiles: the same text or the same refusal on every file, and the same
>   source map; one refusal's message moves (a define inside a conditional block, refused at its own line now).
> - 2026-11-18, `PGEN-SV-CORPUS-GRAD-0523`, service `1.1.7`: two defects closed (`SVPP-0060`, `SVPP-0061`), both decided by the standard's sentences.
>   A macro argument named in a string literal that stands inside a macro string was replaced: `` `define F(p) `"a "p" b`" `` gave `"a "1" b"` for `` `F(1) ``.
>   The standard: "the use of \" always starts a string literal", and no argument is substituted within one. It gives `"a "p" b"` now.
>   And a define whose text opens a macro string that nothing closes was accepted; for `` `define F(p) `"p `` the service even wrote the closing
>   quotation mark itself. The standard: a macro's text "shall not be split across" a string literal. The define is refused where it is read.
>   The service's output was compared for every corpus file under three profiles, release `1.0.24`'s code against this one: the same text or the
>   same refusal on every file, and the same source map.
>   *What the standard does not decide, and stays as it was:* a MACRO used in such an inner literal (`` `define S `"a "`G" b`" ``). On the macro's text it
>   stands inside a string literal; "Such usages shall be substituted after the outer macro is substituted", and in the replaced text it stands outside one.
>   Icarus reads it the first way, Verilator the second. The service reads replaced text again, everywhere, so `` `S `` is `"a "5" b"`. The entry of
>   `-0521` below, and two documents of that commit, said the standard decides this; they were corrected with this release.
> - 2026-11-18, `PGEN-SV-CORPUS-GRAD-0521`, service `1.1.6`: two defects closed (`SVPP-0052`, `SVPP-0058`). The service looked for a macro string in text it had already joined,
>   cut or substituted, six times between a macro's definition and its use; it paired a `` `" `` with one on a line that no backslash had joined. It reads the
>   macro strings once now, and each token carries what it is. A refusal's code moves for a text that holds an escaped quote outside a macro string. The service's output was
>   compared for every corpus file under three profiles, the released code against this one: the same text or the same refusal on every file, and the same
>   source map.
>   Two entries were opened on the way, both about what a macro string means (`SVPP-0060`, `SVPP-0061`, closed by `1.1.7`); a third question was
>   raised and rejected by the standard's own sentence the same day (`SVPP-0062`).
> - 2026-11-18, `PGEN-SV-CORPUS-GRAD-0519`, service `1.1.5`: three defects closed (`SVPP-0051`, `SVPP-0056`, `SVPP-0057`), two of them found by writing the texts of a fourth,
>   which is the parser's (`SVPP-0055`). A macro with an escaped name inside a macro string was written into the string unexpanded, by both readers, and the
>   parser read a string: nothing failed. The default reader dropped a backslash that ends a line inside a formal list. The source map counted the columns of
>   the rest of a cut line from 1. The service's output was compared for every corpus file under three profiles: the same text or the same refusal on every
>   file. The source map differs for the files that hold text after a cut, and every lane cell that moved with it was read after the release chain.
> - 2026-11-17, `PGEN-SV-CORPUS-GRAD-0518`, service `1.1.4`: an escaped identifier is one name to every scanner. Four ledger entries closed (`SVPP-0049`, `SVPP-0050`, `SVPP-0053`,
>   `SVPP-0054`). Two were open differences between the readers; two were found by reading the service's scanners and are released defects: a legal source line
>   with a quotation mark inside an escaped identifier was refused as an internal gap, and an argument that is such a name with `//` in it was cut there. The
>   [readers' differential](glossary.md#readers-differential) reads 0 in the classes they held (222 and 108 texts under the 2017 edition before). The service's
>   output was compared for every corpus file, the released code against this one, under three profiles: the same refusals everywhere, and the same text on
>   every file but one (Surelog's `tests/TestMacros/macros.v` lost a backslash that the service had written after cutting a comment). Corrected on 2026-11-18: this
>   line said "the same text and the same refusals everywhere".
> - 2026-11-17, `PGEN-SV-CORPUS-GRAD-0516`, service `1.1.3`: a macro's text is read by its tokens. Eight ledger entries closed (`SVPP-0040`, `SVPP-0041`, `SVPP-0043` to
>   `SVPP-0048`). A test that reads every short text with both readers and the parser's tree (the
>   [readers' differential](glossary.md#readers-differential)) failed on the released code in four ways and passes: the older reader refused 27 of 44,444
>   texts the default reader accepts, the two readers expanded 4 to two texts, and an argument was put in the wrong place in 56 and 28. Before the chain the
>   service's output was compared for every corpus file, the released code against this one: the same text everywhere but inside block comments (214 files
>   under the 2017 edition), no refusal message moved, and one verdict, declared: a define that leaves a string open is refused at the define. Three of
>   those 214 files are refused by the parser after such a comment, so at another byte of the expanded text and at the same source position.
> - 2026-11-16, `PGEN-SV-CORPUS-GRAD-0515`, service `1.1.2`: the service returns on every text. Two of its scanners stepped
>   through a text one byte at a time and cut it at every byte; a character of more than one byte made that cut a panic.
>   Found by running the standard's own examples: 1800-2023 prints an en dash in a macro's text. Before the fix, of 29,524
>   short texts with such a character 7,200 ended the stage reader and 6,618 the tree reader (`sv_2017`). After it, none
>   of 190,256 does, as source text, macro text, an actual, a default, a macro string, a condition and each directive's
>   argument. No file of the corpus reached the panic (165 of 16,336 hold such a character, in comments and strings). In
>   the same commit the stage reader refuses an `` `undef `` whose argument is no identifier and keeps the text after an
>   `` `undef ``'s name on its line, as the tree reader does (7 of the corpus's 547 `` `undef `` lines hold such text).
>   Found while this release's chain ran, and open (leaf `SV-CORPUS-GRAD.13c.2v.52`, release `1.0.21`): a `//` comment after a
>   [macro string](glossary.md#macro-string) that spans two lines of a macro's text stays in the text (`SVPP-0043`); the
>   parser's tree and the service read `//` inside a macro string two ways (`SVPP-0044`). And (leaf `.13c.2v.53`, `SVPP-0045`)
>   after a usage that runs over several lines, the wrong text is asked whether a block comment is open: the stage reader
>   reads the following lines as comment text, and both readers can expand a usage written inside a comment.
> - 2026-11-13, `PGEN-SV-CORPUS-GRAD-0513`, service `1.1.1`: the scanner that finds the end of a macro's argument list reads a
>   quotation mark by the edition. A string that meets a line end with no backslash before it closes no list, and the
>   older reader refuses the usage with that cause (`the string literal … is not closed on its line`, §5.9) where it
>   expanded it. Under 1800-2023 three quotation marks open a triple-quoted string. No corpus list moves: 0 of 54,273
>   under `sv_2017` and `sv_2023`, 0 of 768 under `verilog_2005`. In the same commit the reader of conditionals was held
>   to the grammar: at each of its decisions from the text ahead, a test asks the grammar's own rule. One of its four
>   copies was wrong, where a keyword ends before a character outside ASCII (5,053 of 130,701 enumerated decisions, no
>   text on disk, and each such text was read rightly by the grammar's whole reading). Fixed. Reading those pieces
>   through the grammar was built and clocked beside the prediction in one binary: 11.7 %, 6.3 % and 11.1 % more parse
>   time on the three lists, 9.7 %, 6.4 % and 10.2 % more instructions, against 0.2 % between rounds. The prediction
>   stays; the test stays.
> - 2026-11-11, the switch: before the default moved, the three corpus readings were taken under the tree on the
>   released binary (svpp `1.0.16`): sv_2017 `pass=12706 fail=3098 pp_fail=532`, sv_2023 `pass=12740 fail=3056
>   pp_fail=540`, sv_2023_tolerant `pass=12762 fail=3042 pp_fail=532`, of 16,336 files each. Against the stage's
>   readings 39, 47 and 39 rows differ, the same rows as on `1.0.13`, and the table of expected movers was re-derived on
>   them. A whole reading (the library pass and every row, three jobs) took 947 to 1,164 s. The family's 247 tests then
>   found one thing the tree did not do: under the opt-in `undefined_macro_policy=keep` it refused a backtick that begins
>   no directive and no usage, which that option promises to keep. It keeps it now (*What the switch moved*).
> - 2026-11-11, `PGEN-SV-CORPUS-GRAD-0497`: **decided: the default reader will move to the tree.** The director handed
>   the decision to the engineer. The reasons: the direction of 2026-10-19 already makes the grammar's tree the one reader
>   of directives; in the three corpus readings 125 rows move, every one to a preprocessor refusal held to a clause, and
>   13 of them are texts the stage passes on to the parser as accepted; the cost in the line below stays owed as speed
>   work and is not treated as a price paid. The default is still `stage` until the switch's own release step lands,
>   and `expander=stage` stays selectable after it.
> - 2026-11-10, `PGEN-SV-CORPUS-GRAD-0486`: release `1.0.15` shipped, and the rows below it are now measured, not estimated. The two
>   changes of the next two lines are in the parser, with a third: the engine no longer slows a rule down because the
>   grammar tells the sample generator what may not follow it. The parser builds the same trees (0 trees and 0
>   verdicts moved in the corpus sweeps under three profiles) and does 59 % less work on a 42,192-line file,
>   53 % less on the UVM macro headers and 56 % less on the UVM library's sources. In the whole pipeline, where the
>   SystemVerilog parse is most of the work, the tree reader now costs this much more cpu than the default reader
>   (median of five rounds on a loaded host): +2.7 % on `uvm_pkg.sv`, +5.8 % on `pinmux_reg_top.sv`, +2.2 % on
>   `otbn_env_pkg.sv`, +8.6 % on `csrng_env_pkg.sv`; before the release these read +8.0 %, +13.5 %, +5.3 % and
>   +13.3 %. A 15 KB testbench top takes 0.06 s against the default reader's 0.02 s (it was 0.10 s). Counted in
>   instructions, which do not depend on the host's load, the tree reader's extra work over the default reader is
>   51 % to 65 % smaller on every row. The estimates in the next two lines were off by up to 8 points, in both
>   directions; they stay as written, as estimates. The default reader is still `stage`: changing it was put to
>   the director on these rows, and decided on 2026-11-11 (the line above).
> - 2026-11-10, `PGEN-SV-CORPUS-GRAD-0485`: the term the line below ends on, priced. A macro's text is read as a list of
>   *fragments* (a word, a parenthesis, a ``` `` ``` paste and so on), each holding the white space and comments in front
>   of it. Today every one of the twelve fragment alternatives reads that white space for itself. In the trial it is
>   read once and the fragment is built with the same two parts, so no tree changes: every item of every file read,
>   macro texts included, has the same kind and body as today, under all four profiles. A simpler remedy, one pattern
>   for the white space, was not taken because it would have changed the tree wherever a comment sits between two
>   fragments. With this change and the one in the line below, the parse of the UVM macro headers does 50 % less work
>   (it was 11 % with the first change alone), the UVM library's sources 51 % less and a 42,192-line file 54 % less.
>   The tree reader on its own does 41 % less work on `uvm_pkg.sv`, 40 % less on `pinmux_reg_top.sv`, 20 % to 25 %
>   less on the three OpenTitan DV units, and 40 % less on the corpus sample (12.5 s down to 7.8 s). Carried to the
>   pipeline rows, again as an estimate: the tree reader over the default reader at about +0.1 % on `uvm_pkg.sv`,
>   +8.7 % on `pinmux_reg_top.sv`, +2.3 % on `otbn_env_pkg.sv` and +9.5 % on `csrng_env_pkg.sv`. Both changes are for
>   release `1.0.15`; nothing has shipped.
> - 2026-11-10, `PGEN-ENGINE-UNIVERSAL-SERVICES-0205`: the larger term of the line below, priced in a trial grammar.
>   Today `pp_item` tries each of its sixteen directive alternatives on every line. In the trial they sit behind one
>   look-ahead: white space and comments, then a backtick. A line that does not start that way enters none of them.
>   Nothing else changes: every item of every file read (three file lists and a 12,308-file sample of the corpus,
>   under each of the four profiles) has the same kind and the same body under both grammars, and the tree reader's
>   outputs on the 236 fixtures and a 196-file corpus sample are identical. The parse of a 42,192-line file with no
>   directive does 54 % less work, the UVM library's sources 45 % less, its macro headers 11 % less. The tree reader on
>   its own does 37 % less work on `uvm_pkg.sv`, 34 % less on `pinmux_reg_top.sv` and 25 % less on the corpus sample.
>   Carried to the pipeline rows two lines below, as an estimate and not yet a measurement: the tree reader over the
>   default reader at about +0.2 % on `uvm_pkg.sv`, +9.4 % on `pinmux_reg_top.sv`, +3.0 % on `otbn_env_pkg.sv` and
>   +11.6 % on `csrng_env_pkg.sv`. The change is to this parser's grammar, so it ships as a release of this parser
>   (`1.0.15`, leaf `SV-CORPUS-GRAD.13c.2v.30`); no tree and no verdict is meant to move, and the release's identity
>   sweeps are what will say so. The same reading named the next term: inside a macro's text, the white space and
>   comments between fragments are read again by each fragment alternative, which is 56 % of the rule entries on the
>   UVM macro headers. It is measured next.
> - 2026-11-10, `PGEN-ENGINE-UNIVERSAL-SERVICES-0204`: the second cause, priced. The tree reader calls the grammar's
>   `pp_item` rule once per item. The engine runs that call in its instrumented form, because its plan treats `pp_item`
>   as a rule only other rules reach ([Bare parse](glossary.md#bare-parse-the-fused-cascade-twin-of-the-generated-parser)
>   has the mechanism). Reading the same bytes item by item costs 6.5 % to 26.1 % more work than reading them through
>   the entry rule once. In the whole pipeline that is about two points of `pinmux_reg_top.sv`'s +14.6 % and under one
>   point on the other rows (an estimate from a clock on the reader alone). The simple remedy was measured and set
>   aside: it removes the per-item cost, but it makes an ordinary whole-file parse 0.7 % to 3.3 % slower. A larger
>   term was found on the way. A line with no directive costs the grammar 165 rule entries, and 44 % of them are the
>   line's leading white space, read again by each of sixteen directive alternatives before each fails on the missing
>   backtick. That is measured next, in a trial grammar; changing the grammar is a release of this parser. Nothing was
>   built in this step and no reading moved.
> - 2026-11-10, `PGEN-SVPP-EXPANSION-0074`: the whole preprocess → parse pipeline after the change in the line below,
>   measured on a release build of the probe made from that commit. It is a separate build: the probe the published
>   readings use is untouched. The tree reader against the default reader, in seconds: `uvm_pkg.sv` 6.93 → 7.04 s
>   (+1.6 %; it was +9.7 %), `pinmux_reg_top.sv` 3.22 → 3.69 s (+14.6 %; was +18.0 %), `otbn_env_pkg.sv` 3.49 → 3.64 s
>   (+4.3 %; was +9.7 %), `csrng_env_pkg.sv` 0.75 → 0.85 s (+13.3 %; was +32.5 %), and the small testbench behind the
>   UVM macro headers 0.02 → 0.10 s (was 0.25 s). The host was loaded again. The `uvm_pkg.sv` seconds scatter between
>   +2 % and +8 % from round to round; in instructions retired the tree does 13.4 % more work on that row. The rows
>   the change cannot touch (the default reader, and the parse with no preprocessing in front) read the same on both
>   builds to within 0.5 %. That is the control: it says the difference between the two builds is the change, not
>   the build. Both readers wrote the same preprocessed bytes on every run. The row the change moved least,
>   `pinmux_reg_top.sv`, has no conditional of its own; what it still pays is the second cause named two lines below.
> - 2026-11-10, `PGEN-SVPP-EXPANSION-0073`: the tree reader reads a conditional once. Before, it parsed an
>   `` `ifdef `` … `` `endif `` whole and then read the body again, once more for every level of nesting; an include
>   guard is a conditional, so every guarded header was read at least twice. Now the reader walks the conditional's
>   pieces itself, in the grammar's own order, with the grammar's own rules. Measured on the reader alone, old reading
>   against new in one binary: 42 % less work on a 196-file sample of the corpus (21.44 → 12.47 s), and the same cost at
>   every nesting depth where the old reading grew with each level. The two readings give identical text, source map,
>   events, diagnostics and refusals on the 236 fixtures, the 2,943 Verilog-2005 rows and a 12,308-row corpus sample.
>   No verdict and no output moved. The effect on the whole preprocess → parse pipeline is the line above.
> - 2026-11-10, `PGEN-SVPP-EXPANSION-0072`: what the tree reader costs in a whole compile unit, on the release probe — the
>   preprocess → parse pipeline of one file with its lane context, both readers writing the same preprocessed bytes. It
>   depends on the unit's shape: `uvm_pkg.sv` 7.03 → 7.71 s (+9.7 %), OpenTitan's `pinmux_reg_top.sv` 3.33 → 3.93 s
>   (+18.0 %), `otbn_env_pkg.sv` 3.60 → 3.95 s (+9.7 %), `csrng_env_pkg.sv` 0.77 → 1.02 s (+32.5 %), and a small testbench
>   behind the UVM macro headers 0.02 → 0.25 s. Measured on a loaded host, so each run is also read in *cycles* and in
>   *instructions retired* (the count of machine instructions the process executed, which repeats to about 2 % whatever
>   else the host is doing; it counts work, not time). Two causes were found. A conditional's text is read again at every
>   nesting level, and an include guard is a conditional, so every guarded header is read at least twice; the next slice
>   reads it once. And the reader enters the grammar once per item by its slower path, which is the engine's to fix for
>   every grammar (`ENGINE-UNIVERSAL-SERVICES.121`, lever L5; priced on release `1.0.18` at about two thirds of a percent of a whole run, and not built, 2026-11-12). No reader and no verdict moved.
> - 2026-10-26, `PGEN-SVPP-EXPANSION-0068`: `.5`(ad) — a usage whose actual list never closes is refused with its cause under both
>   readers (an open string, comment or pair, the escaped identifier that holds the `)`, or the end of the input); sv2v's
>   `` `PRINT(\\) `` now names the escaped identifier, where it ends, and the conforming `` `PRINT(\\ ) ``; no verdict moved.
> - 2026-10-26, `PGEN-SVPP-EXPANSION-0067`: the three sampled identity sweeps — 12,308 corpus rows under sv_2017, sv_2023
>   and sv_2023_tolerant, both readers in-process: 11,887–11,889 rows identical in all five outputs, 360–361 refused
>   alike, the two 2023 lines byte-identical; the 64 rows that differ somewhere are each a recorded adjudication (the
>   clause-bearing refusals, the 2023 line discipline, §22.6's parenthesized condition read by the edition, the
>   `` `include `` reading, the sixth spelling's five sampled rows awaiting `1.0.10`) — no new finding.
> - 2026-10-26, `PGEN-SVPP-EXPANSION-0066`: the sv_2023_tolerant reading on the `1.0.9` grammar — 50 of 16,336 verdicts
>   moved, every one a refusal; the eight rows of the sixth tolerated spelling refused as the ruling predicted (they return
>   with `1.0.10`); one row new to any reading, sv2v's `` `PRINT(\\) ``, where `\\)` is an escaped identifier by §5.6.1
>   and the list never closes — the LRM's verdict under every profile (the reference tools apply no escaped-identifier
>   rule inside an actual, which is a different lexer, not a spelling to tolerate); its message owed (`.5`(ad), delivered by
>   `PGEN-SVPP-EXPANSION-0068`).
> - 2026-10-26, `PGEN-SVPP-EXPANSION-0063`: the six OpenTitan rows the sv_2023 reading had refused were the tree's own — a
>   usage whose actual held a continued string, read line by line without the continuation question — and read identically
>   to the stage now; the 13 other adjudicated rows of that reading hold their clause (§22.2's one-line discipline under the
>   2023 profiles, for a directive and for a `define`'s formal list; §5.9 Syntax 5-3 for an open triple-quoted string); the
>   eight define rows are one class, whose `sv_2023_tolerant` reading is the director's open question.
> - 2026-10-26, `PGEN-SVPP-EXPANSION-0062`: `.5`(ac) — one scanner delimits a usage's actuals, a `define`'s formal list with
>   its defaults and the continuation question to §22.5.1's sentence (matched `()` `[]` `{}`, strings, comments, escaped
>   identifiers), both readers alike.
> - 2026-10-22, `PGEN-SVPP-EXPANSION-0061`: the sv_2023 reading — 55 of 16,336 verdicts moved, every one a refusal; the 2023
>   edition's define production and line discipline are the classes the 2017 reading did not have.
> - 2026-10-21, `PGEN-SVPP-EXPANSION-0059` / `-0060`: the sv_2017 reading — 42 of 16,336 verdicts moved, every one a refusal
>   held to a clause; the per-file cost measured and routed; the director's reading of an `` `include `` an expansion
>   produced — it ends at its filename, and the rest of the line is the next logical line.

## Why this chapter exists

The `systemverilog_preprocessor` parser (svpp) reads IEEE 1800 clause-22 **directives** into an AST. It does not execute
them: it decides nothing about which conditional groups are live, substitutes no macro, resolves no `` `include ``. A
downstream project whose goal is *"give me the preprocessed SystemVerilog, so I can work on that"* therefore needs a
second thing, the **expander**, and until 2026-10-19 PGEN offered it only as the SystemVerilog parser's own front end,
reachable through one CLI and never emitting the text. The director's direction of 2026-10-19 (recorded verbatim in
`docs/decisions/project_svpp_expansion_is_a_service_over_the_svpp_ast.md`) makes the expander a **service**: usable
in-process and in-memory, usable as a tool, consuming svpp's AST, and used by PGEN's own SystemVerilog parser — one
engine, so a downstream project receives exactly what PGEN's parser consumed.

## Terms

- **svpp** — the `systemverilog_preprocessor` parser family: text → the directive AST (`pp_item`s). Release `1.0.9`,
  AST-dump schema `8`. Layer 1.
- **The expander** — the service that takes the svpp AST plus a **context** and produces the **preprocessed output**.
  Layer 2. Today its substantive logic lives in `rust/src/families/systemverilog/preprocessor.rs` as a hand-written
  directive scanner (the *expansion stage*); `.9.3` re-points that logic at the AST — its sub-slices (a) – (d part 2) landed 2026-10-21:
  `expander=tree` reads every item kind this grammar yields from its tree with the stage's own macro engine, events,
  source map and refusals; a line the grammar rejects is refused with the CLAUSE the stage names — the define reader,
  every directive's production (§22.4 – §22.14), under the 2023 profiles §22.2's one-line discipline (a directive whose
  line carries none of its arguments; a `define` whose formal list continues on the next line), a string, block comment
  or 1800-2023 triple-quoted string left open (§5.9, §5.4), the stage's
  post-pass — in the stage's own spellings. The first of the three lane readings under the tree (sv_2017) is read: 42 of
  16,336 verdicts moved, every one a refusal held to a clause (38 the parser's rejection of the same line, now the
  preprocessor's; 4 the `.5`(x) / (ab) readings and one macro-expanded line holding two `` `include `` directives —
  decided by the director 2026-10-21: a directive an expansion produced ends where its own syntax ends and the rest
  of the line is the next logical line, as the stage read it, while §22.4's "only white space or a comment" governs
  a source line), the expanded text identical on every failing row; the tree's per-file time is 11× the stage's on the lane's debug probe, because every file of a unit is
  parsed by this grammar before it is expanded (10 rule entries per byte; the generated runtime's per-entry cost —
  routed `ENGINE-UNIVERSAL-SERVICES.121`; measured 2026-10-22: the generated parser's
  [bare parse](glossary.md#bare-parse-the-fused-cascade-twin-of-the-generated-parser), which the expander's item-by-item
  parses do not take, is worth about a fifth of that time, so the mitigation owed is the runtime body's cost, not its
  per-rule frame's; landed 2026-10-27, `PGEN-ENGINE-UNIVERSAL-SERVICES-0198`: a regex per call site and a cheap failure path in every grammar's emission — the svpp debug bare parse 1.20 s → 0.85 / 0.79 s, the release 1.9 MB parse 3.13 / 3.13 s → 1.28 / 1.24 s, nothing about what is parsed moved; the expander's item parses under the fused twin are the next lever). The stage stays the default reader until the lane's per-file cost has been re-read on the ceremony's rebuilt pinned probe.
- **The context** — a value, never an implicit filesystem (`PreprocessContext`): the edition profile, the predefined
  macros, the include search directories, the compilation unit's earlier files, the declared policy options, the
  reader (`engine`: the stage, or the expander over this grammar's AST), and a
  **file provider** (`FileProvider`, the engine's neutral trait) that answers *path → bytes* — plus *does this path
  exist* for the include search and *what is this path's canonical spelling* for every output that names a file. The
  default (`DiskFileProvider`) reads the disk; `MemoryFileProvider` serves memory over an optional fallback; a
  consumer's own implementation serves anything (a virtual filesystem, a build cache, an editor's unsaved buffers).
- **A refusal** — the expansion did not complete and the parser never sees the text. Typed (`PreprocessRefusal`): a
  **kind** (`RefusalKind`, eighteen of them: an include not found, nesting too deep, an undefined macro, a recursive
  macro, a redefinition under `error`, an unterminated conditional, an unreadable source, an invalid context, …), a
  **code** in the same `E_SVPP_…` vocabulary as the diagnostics, the **file** and **line** the refusing site knew, and
  the **message** — byte-for-byte the text the probe prints after `preprocess_failed`. The kind is attached at the
  refusing site, never parsed back out of the message. A message cites the standard the profile reads, and a release may reword it, so match the kind and the code.
- **The preprocessed output** — five things: the expanded `text`; a `source_map` (every expanded byte range → the
  file, line and columns it came from); the `events` (one per directive outcome, each saying whether it fired in a
  live group); the `diagnostics` (coded, with severity); and the `included_files`.
- **A consumption mode** — one of the three ways a project uses the service (next section). Each is first-class: none is
  the "real" one with the others as fallbacks.
- **Schema axis** — the preprocessed output has its own schema version, independent of svpp's AST-dump schema, so a
  change to one never silently changes the other.

## The three consumption modes

| Mode | What the consumer gets | What the consumer does | Live today? |
|---|---|---|---|
| **AST only** | svpp's directive AST | expands itself, or never expands (a linter that must see both arms of a conditional; an editor) | **Yes** — the embedding API's generic parse / AST-dump entry points with grammar `systemverilog_preprocessor` and an edition profile (see [Public API Surface](public-api.md)). |
| **PGEN expands** | the preprocessed output | compiles against the text and the source map | **Yes** — in-process through the typed API (`preprocess` over paths, `preprocess_str` over text in memory, both over a `FileProvider`) or the neutral stage socket, and as a tool (`ast_pipeline`, or `parseability_probe … --preprocess --emit-preprocessed`). Below. |
| **Intercept** | the AST, then the output | walks or edits the AST (injects a define, serves an include from its own store), then hands it to the expander | **Contracted for `.9.3`** (the expander over the AST). Today's nearest: the context — a consumer's own `FileProvider` serves any include from its own store, and predefined macros (`defines` / `--symbol`) inject definitions — not AST edits. |

## PGEN expands — what works today

As a tool, the expansion alone, with every output as a file:

```bash
ast_pipeline INPUT.sv --preprocess systemverilog \
  [--profile sv_2017|sv_2023|verilog_2005] \
  [--include-dir DIR]... [--symbol NAME[=VALUE]]... [--unit-file FILE]... [--stage-opt KEY=VALUE]... \
  --output OUT.sv --source-map-json MAP.json --event-log-json EVENTS.json --diagnostics-json DIAG.json
```

Expand-then-parse in one process (the SystemVerilog parser's front end; exit `3` = the expander refused, `1` = the parser
rejected the expanded text, `0` = accepted), and — since `.9.2` — emit what was expanded: `--emit-preprocessed` writes the
expanded text, `--emit-source-map` writes the versioned JSON carrier of the other four outputs (`preprocessed_output_schema`,
`service`, `service_version`, then `source_map`, `events`, `diagnostics`, `included_files`). Both are written **before**
the parser runs, so a parse rejection still leaves them; a refusal writes nothing; either flag without `--preprocess` is
refused. The text is byte-identical to `ast_pipeline --output`'s.

```bash
parseability_probe --parse systemverilog INPUT.sv --profile sv_2017 --preprocess [the same context flags] \
    --emit-preprocessed OUT.sv --emit-source-map MAP.json
```

In-process, through the **typed API** (`pgen::families::systemverilog::preprocessing_service`; the contract's `1.0`
surface — its names are the contract, its module path may gain a second spelling with the director's placement answer):

```rust
use pgen::families::systemverilog::preprocessing_service::{preprocess, preprocess_str, MemoryFileProvider, PreprocessContext};
use std::sync::Arc;

// over paths: the unit's files and their `include`s come from the disk (the default provider)
let ctx = PreprocessContext { profile: Some("sv_2017".into()), defines: vec!["SYNTHESIS".into(), "WIDTH=8".into()], ..Default::default() };
let outputs = preprocess(&[Path::new("pkg.sv"), Path::new("top.sv")], &ctx)?;   // Vec<PreprocessedOutput>, index-aligned
let top = &outputs[1];

// in memory: the text is the one file of the unit, its `include`s come from the consumer's own store
let store = MemoryFileProvider::new().with_file("inc.svh", b"`define FROM_STORE 1\n".to_vec());
let ctx = PreprocessContext::default().with_file_provider(Arc::new(store));
let output = preprocess_str("top.sv", "`include \"inc.svh\"\nlogic [`FROM_STORE:0] a;\n", &ctx)?;
assert_eq!(output.text, "logic [1:0] a;\n");

// a refusal is typed: match on it, or print it — the message is what the probe prints after `preprocess_failed`
match preprocess_str("u.sv", "initial `NOT_DEFINED;\n", &ctx) {
    Err(refusal) => eprintln!("{} {} at {:?}:{:?}: {}", refusal.code, format!("{:?}", refusal.kind), refusal.file, refusal.line, refusal.message),
    Ok(_) => unreachable!(),
}
```

`preprocess` runs exactly the code path the socket and PGEN's own SystemVerilog front end run — the same option table,
the same configuration derivation, the same per-file / per-unit entry — so its five outputs are byte-identical to the
socket's for the same unit and context (a test pins it). Two constants carry the service's stability axes:
`PREPROCESSING_SERVICE_VERSION` (`1.0.0`) and `PREPROCESSED_OUTPUT_SCHEMA_VERSION` (`1`).

In-process, through the engine's neutral stage socket (one output per file of the unit, in order; `Err` is a refusal —
the same code path, for a host that names families by string):

```rust
use pgen::preprocessing_stage::{stage_for, StageRequest};

let stage = stage_for("systemverilog").expect("the SystemVerilog family declares a preprocessing stage");
let request = StageRequest {
    unit: vec!["pkg.sv".into(), "top.sv".into()],   // earlier files first; macro tables carry forward (§22.5.1)
    include_dirs: vec!["include".into()],
    symbols: vec!["SYNTHESIS".into(), "WIDTH=8".into()],
    parse_profile: Some("sv_2017".into()),
    options: vec![("undefined_macro_policy".into(), "error".into())],
};
let outputs = stage.execute(&request)?;           // Vec<StageOutput>
let top = &outputs[1];
let origin = top.origin_of_position(1234);        // Option<&SourceLocation> — the file/line/columns of expanded byte 1234
```

The declared option keys (`ast_pipeline --preprocess systemverilog --list-stage-options <file>` prints them with their
defaults) are the contract's: `include_max_depth`, `include_path_policy`, `macro_redefine_policy`,
`conditional_symbol_policy`, `conditional_expr_policy`, `plain_string_substitution`, `strict_warning_codes`,
`undefined_macro_policy`, `expander`. An undeclared key is refused by name. `expander=tree` (the typed context's
`engine: Engine::Tree`, the probe's `--expander tree`) selects the expander over this grammar's AST
(`SVPP-EXPANSION.9.3`): one reader of the directives — the generated parser, by the profile's edition — in front of the
same macro engine; a kind the current sub-slice does not read is a refusal naming the sub-slice, never a silent skip.

## What the output means

- **`text`** — the expanded compilation-unit file. Under the default `undefined_macro_policy=error`, no backtick survives
  outside a comment or a string: an undefined macro, a function-like macro without its actuals, a stray macro-string token
  or an unknown directive is a refusal with its clause, so the text handed to a parser never carries a directive it would
  silently accept. `keep` is the passthrough for a consumer that resolves the rest itself.
- **`source_map`** — entries `{output_start, output_end, source: {file, line, column_start, column_end}}`, sorted by
  `output_start`; `origin_of_position` is the binary search a diagnostic needs. Inside a `` `begin_keywords `` region a
  token the profile reserves and the region does not is emitted as an *escaped identifier*, and the map points back to
  the unescaped bytes the author wrote. **Contracted for `.9.3` (schema `2`)**: each entry also carries the
  **macro-expansion chain** (`M at f.sv:12` → `N at g.svh:3`), so a downstream message can read *"in the expansion of
  `M` at f.sv:12"*.
- **`events`** — one per directive outcome: `define`, `undef`, `include`, `ifdef`, `ifndef`, `elsif`, `else`, `endif`,
  `passthrough_line`, `skipped_line`, `macro_expand`, `line_directive`, `protected_envelope`, `keywords_region`; each
  with `file`, `line`, `active` (did it fire in a live group) and a `detail`. Coverage and lint tools ask this stream
  first: *which groups were live for this compilation.*
- **`diagnostics`** — `{code, severity, file, line, message, detail}`; `severity` is `warning` or `error`. The codes are
  listed in the contract; `strict_warning_codes=all|none|CODE[,CODE…]` promotes warnings to errors.
- **`included_files`** — every file the expansion read: the unit file first, then each include in order of first
  inclusion, each spelled as the file provider canonicalizes it.
- **A refusal** is not one of the five: it is the `Err` — typed in the API (`PreprocessRefusal`: kind, code, file, line,
  message), a chain in the socket, exit `3` and `preprocess_failed …` on the probe — with one message in all three. The
  eighteen refusal codes are listed in the contract beside the diagnostic codes; a refusal that *is* a coded diagnostic
  (a redefinition under `error`, a missing macro argument, a recursive macro) reuses that diagnostic's code.

## One engine, and what it buys

PGEN's SystemVerilog parser does not use a different preprocessor behind the scenes: its `--preprocess` front end and
the service are the same code. Since service `1.1.0` the directives are read by the expander over svpp's AST, in the
service and in the SystemVerilog front end alike; what executes them (the macro table, the substitution, the events, the
source map) is the code the stage always had. The consequence a downstream project relies on: the text and
the verdict it receives are the ones PGEN's own corpus lanes measure
(`docs/systemverilog_parser_book/src/preprocess-parse-pipeline.md`), and a disagreement between the directive parser and
the expander, the class `SVPP-EXPANSION.5`(w) – (ad) named, is closed by construction: there is one reader.

## What the switch moved

The switch made the tree reader the default (service `1.1.0`, 2026-11-11). The rows it moves were named before it ran,
each with its ruling, in `docs/tasks/artifacts/svpp_expansion/tree_switch_movers.tsv`. `scripts/svpp_tree_switch_movers.py`
derives that table from the tree readings and the stage's readings and refuses a row no ruling names; the release's
re-key (`scripts/sv_rekey_movers.py --declared-movers`) accepted those rows and would have refused any other.

Read on the `1.0.16` release binary, 16,336 rows per profile: 39 rows moved under sv_2017, 47 under sv_2023 and 39 under
sv_2023_tolerant. Each move is into `pp_fail`, a refusal at the preprocessor. Most of them were already refused later,
by the parser (`fail`). The tree refuses them earlier and names the clause.

| what the tree refuses | the clause | example |
|---|---|---|
| a string or block comment left open | IEEE 1800 §5.9, §5.4; IEEE 1364-2005 §3.6, §3.3 | `$display("no end` |
| a directive's malformed arguments | §22.7, §22.8, §22.9, §22.11, §22.12 | `` `line 0 "f.sv" 0 `` |
| a `` `begin_keywords `` specifier the edition does not list | §22.14 | `` `begin_keywords "VAMS-2.3" `` |
| a directive whose line carries none of its arguments, under 1800-2023 | 1800-2023 §22.2 | `` `timescale `` with `1 s` on the next line |
| a formal list over several lines, under sv_2023 alone | 1800-2023 §22.2 | `` `define M(a, `` with `b) a` on the next line |
| an open string inside a dead `` `ifdef `` group | §22.6; IEEE 1364-2005 §19.4 | `` `define first_half "start of string `` |

Thirteen rows passed before and are refused now (1 under sv_2017, 8 under sv_2023, 4 under sv_2023_tolerant). Each is a
place where the stage accepted more than its edition allows.

**An edition contrast, measured.** Seven files pass under sv_2017 and are refused under sv_2023, each by IEEE 1800-2023
§22.2, which puts a directive on one line where the older editions do not. The corpus census of the two editions counts
them in a cell of their own (`2017_only_pass_by_edition_clause`); a file that passed under sv_2017 alone for any other
reason would still be counted as a regression candidate, and there is none.

**What the release run found, beyond the rows above** (2026-11-11, `PGEN-SVPP-EXPANSION-0075`).

- **A file both readers refuse can be refused for another reason.** The tree reads a whole file through the grammar
  before it expands a name, so a directive line the grammar does not derive is refused first, wherever it is. The stage
  read line by line and stopped at the first thing it could not do. Three corpus files show the difference: the stage
  stopped on a name it could not expand (`` `protected `` in one), and the tree stops on a directive line further down
  (a `` `pragma `` whose expressions are not separated by commas). No verdict moves. A consumer that reads
  `PreprocessRefusal.code` or the message sees the directive's refusal where it saw the undefined name. The movers
  table names these files too, with their two statuses equal: 134 rows, of which 125 are rows whose verdict moves.
- **One file the answer key expects rejected is now rejected for its own error.** `t_pp_defnettype_bad.v` holds
  `` `default_nettype bad_none_such ``. The stage stopped earlier on an undefined name, which says nothing about the
  directive; the tree refuses the directive by §22.8. The corpus count of rows with a verdict under the pipeline moved
  from 11,583 to 11,584.
- **A pinned example had to be read per edition.** A macro whose formal list continues on the next line is accepted
  under `sv_2017`, refused under `sv_2023` (1800-2023 §22.2) and accepted under `sv_2023_tolerant`. The pipeline's pin
  listed all three profiles as accepting, which was true only while the reader ignored the edition. It is three pins
  now, one per reading (`stimuli/sv/adjudication_repros/`, the files `*macro_formal_list_newline*`).
- **The edition census reads whole messages.** The lane's result file cuts a refusal message at 200 bytes, after a
  path, so a clause it cites could be cut off. The lane and the library pass now write each whole message beside
  their result file (`<file>.pp_messages`), and the census reads the clause there.

**The answer key.** Eleven rows across the profiles carry an expectation of *accept* that the clause contradicts under
that profile (the 2023 key inherits them from the 2017 key; one is a `` `pragma `` with no name). Their key rows are not
re-read yet: `SVPP-EXPANSION.9.3`(d) owns it, as a change of its own.

`sv_2023_tolerant` admits the formal list over several lines, which is why it moves fewer rows than `sv_2023`.

`verilog_2005` has no pipeline lane, so both readers were replayed in-process over the 2,943 rows its census reads (on
2026-11-07): 2,880 agree, and the tree alone refuses 57. In 56 of those, macro text holds `` `" `` or ``` `` ```, tokens
IEEE 1364-2005 clause 19 does not have, so `` `define S(x) `"x`" `` is refused under that profile and read under the 1800
profiles.

**`undefined_macro_policy=keep` keeps what it kept.** The option asks that a backtick the preprocessor cannot resolve
stays as written, for a consumer that resolves the rest itself. The grammar does not read a backtick that begins no
directive and no usage (`` `+ ``, a lone `` ` ``), nor `` `" `` outside macro text. Under `keep`, a file the grammar
refuses for that reason is read by the line-oriented reader, which keeps the token. A refusal of any other kind stands
under `keep` too.

**The cost.** On whole compilation units the tree reader costs 2 % to 9 % more CPU than the stage (the line of
2026-11-10 above, release `1.0.15`), and a 15 KB file takes 0.06 s against 0.02 s. That cost is owed work, not an
accepted price: `ENGINE-UNIVERSAL-SERVICES.121` L5 holds the next two levers.

## What is not yet true, said plainly

- There is no public `expand(ast, ctx)` and no AST-level intercept yet (`.9.3`(e)): a consumer intercepts through the
  context (its own `FileProvider`, its predefines).
- The source map has no expansion chain yet (schema `1`); schema `2` adds it (`.9.3`).
- A by-name / JSON in-process form is not offered: the typed Rust API and the stage socket are the in-process surfaces,
  and the tool's `--emit-preprocessed` / `--emit-source-map` files are what a consumer in another language reads.
- Eleven answer-key rows await their re-reading (above).

## Where the authority is

The contract `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_EXPANSION_CONTRACT.md` is authoritative for the service's
surfaces, context, outputs and stability axes; the SystemVerilog integration contract's *"Front End — the
preprocess→parse pipeline"* section stays authoritative for the pipeline command's verdict semantics and the corpus lane
that derives its context; this family's contract stays authoritative for the directive AST. Report a disagreement as a
documentation bug rather than code to the lower-precedence surface.
