# RTL-FE-REQUIREMENTS: `rtl_frontend` accepts what RTLSyn needs

## Metadata

- Tree ID: `RTL-FE-REQUIREMENTS`
- Status: `active` (opened 2026-12-16 on the director's word, [[feedback_every_consumed_parser_progresses]])
- Roadmap lane: released parser `rtl_frontend`, for RTLSyn
- Created: `2026-12-16`
- Owner: repo-local workflow

## Goal

`rtl_frontend` accepts every construct of section 1.1 of RTLSyn's requirement list, refuses the constructs it names as non-goals with a diagnostic, and is released with its contract and book.

The list is `../rtlsyn/docs/PGEN_DELIVERABLE_REQUIREMENTS.md`, RTLSyn's own document (last updated 2026-03-28; read-only from here). Its wanted order: constant expressions first, then the synthesizable RTL parser, then Liberty (`PNR-LIBERTY`) and SDC (`PNR-SDC`).

## Measured on 2026-12-16 (`parseability_probe --parse`, the parsers of the shared release `PGEN-REGEX-PCRE2-0103`)

**`rtl_frontend`** against section 1.1. Accepted: ANSI ports and parameters, instances (named, positional, `.*`, arrays), packed and unpacked dimensions, `enum`, packed and unpacked `struct`, `union`, `typedef`, packages with constants and types, imports, `always_comb`, `always_ff`, `always_latch`, `always @(*)`, generate regions, concatenation and replication on both sides, the ternary, `<<` and `>>`. **Refused though listed:**

| Construct | Text |
| --- | --- |
| `case`, `casez`, `casex` | `case (a) 8'h00: y = a; default: y = a; endcase` |
| `for` in a procedure | `for (int i = 0; i < 8; i = i + 1) begin y = a; end` |
| arithmetic shifts | `a <<< 1`, `a >>> 1` |
| reductions | `&a`, `\|a`, `~^a` |
| `===`, `!==`, `~^` | `a === a` |
| indexed part-select | `a[3+:4]` |
| a based literal without a width | `'h1F` |
| functions in a package | `function int f(input int x); f = x; endfunction` |

Refused and not on the list, but common in synthesizable RTL: `always @(posedge clk)`, `always @*`, `'0`, `signed`, casts, non-ANSI ports, a function in a module.

The label `Mostly Done` is the closure of the grammar against itself (`RTL-FE-CLOSURE`): it parses what its own rules say. It does not say that the rules hold what RTLSyn asked for.

## Leaves

### `.1` — DECISION: grow `rtl_frontend.ebnf`, or a synthesizable profile of `systemverilog.ebnf` (`todo`)

- The SystemVerilog grammar is held to the IEEE text by its corpora. A second, smaller grammar repeats that work and its faults. Against it: its tree is larger, its parser is 85 MB of source, and RTLSyn asks that the non-goals be refused.
- **Both ways are judged on the same inputs:** the texts of section 1.1 and modules written by ANVIL (see `.3`), each read by `rtl_frontend` and by the SystemVerilog parser.
- **First reading, 2026-12-16** (the debug probe of the shared release; ANVIL's own checkout at its `2026-12-10` build, seeds 0 to 29 of each lane, default settings):

  | Input | `rtl_frontend` | `systemverilog`, `sv_2017` |
  | --- | --- | --- |
  | 59 small texts: section 1.1, its neighbours, and three non-goals | 27 | 59 |
  | ANVIL `dut`, the rich lane, 2.2 MB | 2 of 30 | 30 of 30 |
  | ANVIL `frontend` | 30 of 30 | 30 of 30 |
  | ANVIL `microdesign` | 0 of 30 | 30 of 30 |

  All 30 `microdesign` files stop at the same two characters, `'0`. The `dut` files stop at a reduction operator most often.
  So the SystemVerilog parser reads all that was asked of it, and the three non-goals too, which a profile would have to refuse. It speaks for the profile; the measurements below decide.
- To measure before deciding: the size and compile time of a parser with a synthesizable profile, its tree on ten constructs beside `rtl_frontend`'s, and the time on 10,000 lines (the list asks for under one second).

### `.2` — the constructs of section 1.1 (`todo`, after `.1`)

### `.3` — representative RTL (`todo`)

- **ANVIL**, the director's generator of random synthesizable SystemVerilog. His word of 2026-12-16: *"For complex synthesizable SV we can leverage ANVIL, one of my other HDL related project, it is offline at the moment. RTLSYN can talk to it once it is back online"*. It is a submodule here since 2026-07-29 (`stimuli/generators/anvil`, `DONE-BAR.3a`), it runs
  without its agent, and equal seeds give equal files. It knows no grammar of ours, so what it finds is not a blind spot that we share. A refused module is read by the SystemVerilog parser too: accepted there, it is a gap here.
- The open cores that RTLSyn's list names (VeeR, SCR1), then the non-goals, each refused with a diagnostic.
- ANVIL's modules are written again from their seeds and are never committed; a seed and its settings are the record.
- ⛔ **Only the pinned ANVIL.** The director, 2026-12-17: *"Future work with ANVIL shall be done using the pinned version, but that's ok for your tonight's test run, but that's exceptional"*. Every run uses a binary built from `stimuli/generators/anvil` at its pin, with the build output under `rust/target/`; never the checkout beside this repository.
  The table above is the one exception. `docs/tasks/artifacts/done_bar/run_anvil_first_contact.sh` may use that checkout's binary when it stands at the identical revision and the submodule is not built; that goes too, with the pin commit, and the script refuses instead.
- **The pin moves once**, on the director's word of 2026-12-17: *"Sortly I will ask ANVIL to do a git push so that you can refresh your ANVIL submodule."* It stands at `ecda0e78` (July). When he says that the push is done: `git submodule update --remote` for this one path, a commit of its own after the shared release, its binary built from the submodule, and the
  90 modules of the reading above written and read again.

### `.4` — the reading with RTLSyn (`todo`)

- Its list is of March 2026. The director, 2026-12-16: its agent and Nexsim's can be asked directly once they and Reasonbraid are online again. To ask: what of the list still holds, and the tier-1 corpus that it leaves open.

### `.5` — a token is its text in `rtl_frontend` (`todo`, after `.1`; found 2026-12-23)

- **Found 2026-12-23**, reading the trees of `ENGINE-UNIVERSAL-SERVICES.189`'s repair through the interpreter
  (`ast_pipeline --interpret-parse … --interpret-parse-ast-json`, `grammars/rtl_frontend.ebnf`). On
  `module m; import p::*; import p::X; endmodule`:
  - `package` is a list of 41 entries: 40 empty ones, then `[[], "p"]`. `non_keyword_identifier` is 40 negative lookaheads
    (`!kw_always` … ) and `simple_identifier`, with no template, so its value is its raw sequence: an empty entry for
    each lookahead, then the token as its layout and its text.
  - `member` is `[[], "*"]` for the wildcard and the same 41 entries for `X`.
  - The SystemVerilog parser gives the text, `"p"` (since `1.0.256`, "a token is its text").
- **Not `.189`'s class.** The repair made the wildcard a token instead of `{member: "<invalid_sequence_access>", package:
  "<invalid_sequence_access>"}` (ledger `RTL-FE-0003`); the raw shape is the family's own, in every rule that names an
  identifier.
- **Waits for `.1`.** If `rtl_frontend.ebnf` grows, its templates give each token its text, as SystemVerilog's do, in one
  release with a schema step. If a synthesizable profile of the SystemVerilog grammar replaces it, this leaf closes with it.
- **Consumer:** RTLSyn, which has no session on this host; the rtl_frontend book's `import_declaration` row records the shape.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `RTL-FE-REQUIREMENTS.1` | `todo` | Decides what `.2` is written in; after `RTL-CE-REQUIREMENTS.1`. |
| 2 | `.2`, `.3`, `.4` | `todo` | In that order. |
| 3 | `.5` | `todo` | A token is its text; decided by `.1`'s outcome. |

## Log

- `2026-12-16` (`PGEN-REGEX-PCRE2-0103`): opened with the measurement above. No parser byte.
- `2026-12-23`: `.5` opened (a token is its text), found reading `ENGINE-UNIVERSAL-SERVICES.189`'s trees. Documents only.
