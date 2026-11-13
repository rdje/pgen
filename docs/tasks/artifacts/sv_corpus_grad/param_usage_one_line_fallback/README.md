# A parameter usage's list: the one-line fallback, and an opener that nothing closes

Leaves `SV-CORPUS-GRAD.13c.2v.45` (ledger `SVPP-0035`) and `.13c.2v.46` (ledger `SVPP-0036`), in
`docs/tasks/SV-CORPUS-GRAD.md`. Both closed with svpp release `1.0.19` (`PGEN-SV-CORPUS-GRAD-0512`, 2026-11-13).

**These files are the readings on release `1.0.18`.** `readings.txt` and `enumeration.txt` were printed by the `1.0.18` release
probe (`9068f31332dc`), and `run.sh` and `enumerate.py released` read whatever probe is on disk. On the `1.0.19` probe
`run.sh` prints the same twenty `PIPELINE:` lines and other `TREE:` lines (`param_bracket_unclosed` reads `arguments=[]`
under the four profiles), and `enumerate.py released` no longer reproduces `enumeration.txt`: the differences it counted
are gone. `candidate_1019.patch` is what the release started from; the release added two things the patch does not hold
(a quote and a comment opener in a default; a string continued by a backslash, `.13c.2v.47`). What holds the two readers
together since the release is the family's test `the_grammar_and_the_scanner_close_a_list_at_the_same_byte`, in process,
with its instrument `pairs_census` (`TOOLBOX.md` §1.5k).

## The terms

| Term | What it is |
|---|---|
| parameter usage | a macro usage written where a directive takes a parameter, as in `` `timescale `T(1ns, 1ps) `` or `` `ifdef `M(X) ``; grammar rule `p_macro_usage` |
| the list | the usage's actual arguments in parentheses; grammar rule `p_macro_usage_arguments`, whose tree value is the list's text |
| the form that may cross lines | `macro_usage_arguments_lines`, live under `verilog_2005` and `sv_2017`, whose layout between tokens includes a newline |
| the one-line form | `macro_usage_arguments`, the second alternative of the same rule and the only one live under the 1800-2023 profiles |
| opener, closer | `(`, `[`, `{` and `)`, `]`, `}` |
| a pair that shields | 1800 §22.5.1: a `)` or a comma inside a matched pair does not end the list or an argument |
| the service | PGEN's SystemVerilog preprocessing service, which expands the text; its own scanner delimits a usage's list |
| reader | which of the service's two readers runs: `tree` (the default, over this grammar's tree) or `stage` |

## What is here

| File | What it is |
|---|---|
| `texts/` | ten small texts: five read by the preprocessor parser alone (`param_*`, `corpus_two_usages`), five read by the whole pipeline and by the reference tools (`pipe_*`) |
| `run.sh` | every reading of the two leaves, with no build: the release probe's tree, the grammar interpreter on the released grammar, on a copy without the second alternative and on the candidate, the pipeline under both readers, Verilator and Icarus where the host has them, a text census of the two corpus lanes, and fourteen shapes of a list read by the tree, the service and Verilator |
| `readings.txt` | what `run.sh` printed on 2026-11-12, on the release probe `9068f31332dc` and the grammar svpp `1.0.18` shipped |
| `candidate_45.patch` | the change `.13c.2v.45` proposes to the grammar, as a patch. Not applied: it rides release `1.0.19` |
| `enumerate.py` | every string up to a length over `( ) [ ] { } , a`, as a list and as a default, read by a model of the service's scanner and by a grammar: the release probe's tree, or the interpreter on the released grammar with a patch applied. It first holds its model to the real service |
| `enumeration.txt` | what `enumerate.py all candidate_1019.patch` printed on 2026-11-12 |
| `candidate_1019.patch` | the change both leaves propose together (28 changed lines): `candidate_45.patch`, and an opener that always opens its pair, in a list and in a default. Not applied |

## How to read `readings.txt`

- `TREE:` the `arguments` the released parser's tree holds for each text and profile. `[]` means the usage has no list.
- `INTERPRETED:` the same value from the interpreter, for three grammars side by side. `candidate_tree=MOVED` marks
  the one text and the two profiles where the candidate's whole tree differs from the released grammar's.
- `PIPELINE:` whether the service and then the SystemVerilog parser accept the text, per profile and reader.
- `REFERENCE:` what Verilator and Icarus do with the same text. They are a second opinion, not the requirement.
- `SHAPE:` one list read three ways. `tree_sv_2023` and `tree_sv_2017` are the parser's tree with the list as a
  directive's parameter (`closed:` and the list's text, or `none`). `service` is PGEN's preprocessing service with
  the same list in a line of text (`closed:` and the arguments it took, or `unclosed` and what was still open).
  `verilator` is Verilator on that text. The closing `SHAPES:` line counts the agreements.
- `ENUMERATED:` (in `enumeration.txt`) one line per reader, kind and profile: how many strings were read, how many
  the grammar and the model of the scanner read alike, and the differences in three classes. `MODEL-CHECK:` says
  how the model itself compares with the real service.
- `CORPUS:` how many texts of each kind the two corpus lanes hold, and how many of them have unequal counts of
  brackets or braces. It reads the files as text, on one line per list: it is a census of candidates, not a parse.
