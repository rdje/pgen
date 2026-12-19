# SV-PARSE-STRICT: the SV parser rejects provably-undeclared type/nettype identifiers at parse time (sound, context-aware store-gating)

## Metadata

- Tree ID: `SV-PARSE-STRICT`
- Status: `active`
- Roadmap lane: SystemVerilog main-parser correctness — parser/elaborator boundary enforcement
- Created: `2026-06-09`
- Owner: repo-local workflow

## Provenance (how this was found)

Found **by the stimuli generator**, as the director immediately recognized. The
`GRAMMAR-WELLFORMED` Phase-H certificate-coverage **diverse pass** (which *is* the
stimuli generator) emitted, for `sv_2017`, samples that fuse a closing keyword with the
next top-level item's opening keyword across the `source_text_item*` boundary —
`endprogram`+`module` → `endprogrammodule`, `endmodule`+`module` → `endmodulemodule`,
`endmodule`+`config` → `endmoduleconfig` (a *generator* faithfulness bug, see "Defect A"
below). The witness round-trip re-parse flagged the `endprogram` variants as
`sample_parse_failures=3`. Chasing *why those fail but the `endmodule` variant passes*
exposed a latent **parser over-acceptance** (this tree's subject). The generator did its
job as a **bug-finding oracle**: it produced an input no human would hand-write, which
then exposed the parser bug.

## The two distinct defects

| | Defect | Effect | Owner |
| --- | --- | --- | --- |
| **A** | The stimuli generator fuses a `\b`-tailed closing keyword with the next item's opening keyword across the `source_text_item*` boundary — the LEXICAL-ANNOTATIONS.5 deferred word-boundary space is dropped because the boundary items are emitted via the whole-rule `@sample` literal-override path (`generate_rule` 5196–5214), which returns the hint **without** updating `last_terminal_word_shaped`. | The `GRAMMAR-WELLFORMED` SV cert-coverage `sample_parse_failures=3`. | `GRAMMAR-WELLFORMED` (generator-faithfulness; deferred behind this tree per the director: "no point on cert-cover if a clearly identifiable parser bug shows up — fix parser bugs ASAP"). **FIXED 2026-06-10 by `GRAMMAR-WELLFORMED.H.8` (`PGEN-GRAMMAR-WELLFORMED-0057`)** — hint renders now record their tail word-shape; SV cert-coverage spf 6→0 (spf had risen 3→6 once this tree's `.2` sound gating correctly rejected the fused forms). |
| **B** | **This tree.** The SV `net_declaration` `nt a;` branch (`systemverilog.ebnf:3279`) accepts a bare **undeclared** identifier as a user-defined nettype — it is the one type-position identifier rule that does NOT consult the store. | `module a; endmodulemodule b; endmodule` parses (to a wrong-but-syntactically-legal structure) instead of being rejected. | This tree. |

## Tools-proven root cause (Defect B)

Decisive A/B + AST + `--trace debug` (`parseability_probe --parse systemverilog … --profile
sv_2017`):

- `module a; endmodulex b; endmodule` → **accept** — proves a fused/odd identifier
  (`endmodulex`, `endmodulemodule`) is parsed as an ordinary identifier. The `\b` in
  `kw_endmodule := trivia /endmodule\b/` correctly prevents `endmodule` from matching
  inside `endmodulemodule`, so it is a *legal identifier*, not the keyword. (Correct.)
- AST dump of `endmodulemodule b;` → `net_declaration` with `net_type_id:
  "endmodulemodule"`, net name `b`. The `--trace debug` smoking gun: every real net-type
  keyword (`wire`/`tri`/`supply`/…) fails, then `net_type_identifier_sv_2017`
  *successfully* consumes `endmodulemodule` (a bare `declaration_identifier`).
- `program p; endprogrammodule m; endprogram` → **accept** (proper closer) and
  `module a; endmodulemodule b; endprogram` → **reject** (wrong closer) — proving the
  program-vs-module asymmetry is only about the *trailing closer*, not the parser
  mishandling the identifier.

Root cause: `net_declaration_sv_2017`'s second branch
(`net_type_identifier ( delay_control )? list_of_net_decl_assignments semi`) has **no
`@predicate`**, and `net_type_identifier := … := declaration_identifier` is a bare
identifier. So it optimistically accepts ANY identifier as a user-defined net type. This
is the exact provisional/ungated identifier-categorization class that
[[feedback_grammar_rules_must_consult_store]] calls "defective by design" and that the
`docs/book/src/grammar-wellformedness.md` chapter flags as the "honest residual" needing
**semantic store-gating** — and it is the concrete instance of the
`GRAMMAR-WELLFORMED.A2.1` deferred residual "(4b) port-header/net-type family needs
nettype/interface STORE-GATING."

## The parser/elaborator boundary (director-confirmed 2026-06-09)

SystemVerilog's grammar is **not context-free** — `a b;`, `a (b);`, `a #(b) c;` parse
differently depending on whether `a` is a type/module/value (the classic type-name
feedback / "lexer hack" problem). So a correct SV parser is *necessarily* context-aware;
PGEN does this via the semantic store. The director **confirmed** the boundary
("Context-aware, sound gating"):

- **Parse phase (PGEN):** lexical + syntactic recognition → AST; plus **sound,
  single-translation-unit name categorization** (type / class / package / nettype …) via
  the store, using only facts establishable *within this parse* — the current TU plus any
  explicitly linked library facts (`--lib-in`). It commits to "is/isn't a type" **only
  when it can prove it**. It **rejects** a *provably*-undeclared type identifier at parse
  time, and **accepts** when it cannot prove (an unresolved `import pkg::*` is in scope) —
  the same *sound-not-complete* discipline the grammar linter uses.
- **Elaborate phase (later):** cross-unit binding (unresolved external `import pkg::*`,
  hierarchy, libraries); type/width/parameter checking; generate unrolling — anything
  needing the *whole design* or value-level semantics.

Under this boundary: `endmodulemodule b;` (no declaration, no `import ::*` escape in
scope) → the parser *can prove* it is undeclared → **reject** (the bug); but
`import foo_pkg::*; foo_type b;` (external, unlinked) → the parser *cannot prove*
`foo_type` is not from `foo_pkg` → **accept**, defer to the elaborator.

## The fix design (sound gating with the wildcard-import escape)

Critical mechanism finding: the *current* ungated `nt a;` branch is **also** the de-facto
escape-hatch that lets an unresolved-import type (`import foo_pkg::*; foo_type b;`) parse
today — because the parallel `data_declaration` type path is already a HARD store-gate
(`checked_type_identifier` → `@predicate has_fact(type_name, $body)`, no escape), so an
unresolved-import type currently falls through to the ungated net branch. Therefore a
naive hard gate on the net branch would fix `endmodulemodule b;` but **unsoundly reject**
`import foo_pkg::*; foo_type b;`. The sound gate must be:

> accept the `nt a;` declaration iff `has_fact(type_name, $1)` **OR** a wildcard import is
> in scope.

Concrete grammar changes (engine untouched — [[feedback_prefer_grammar_leave_engine_alone]]):

1. **Emit a "wildcard import in scope" fact** on the wildcard `package_import_item`
   branch (`package_identifier scope_resolution star`, `systemverilog.ebnf:3593`) — e.g.
   `@emit_fact: { kind: wildcard_import_open, … }` with a `@fact_kind` declaration. (Today
   `pkg::*` only does `@import_from_library` — a fact *merge*, no "open" marker.)
2. **Gate the `nt a;` net-declaration branch** so it matches only when the identifier is a
   known type/nettype OR a wildcard import is open. Two sound implementations to evaluate
   in `.2`: (a) two single-`has_fact` branches (known-type branch + wildcard-escape
   branch) reusing the proven single-predicate idiom; or (b) one composed `@predicate_def`
   disjunction (would be the first `@predicate_def` in the SV grammar).
3. **Emit `type_name {declaration_family: nettype}` from `nettype_declaration`** (today it
   emits nothing) so a *genuinely declared* nettype (`nettype int nt; nt a;`) still parses
   via the known-type branch (binding-before-use; mirrors class/interface/covergroup).

## Non-Goals

- Defect A (the generator fusion / cert-coverage faithfulness) — owned by
  `GRAMMAR-WELLFORMED`, deferred behind this parser bug per the director.
- Full elaboration semantics (type/width/parameter checking, generate unrolling,
  cross-unit binding of unprovided units) — out of the parse-phase boundary by design.
- The *other* ungated identifier-categorization siblings (port-header/net-type family,
  the broader `A2.1` residual) — captured as `.3` (deferred) so the first fix stays a
  reviewable slice.

## Acceptance Criteria

- `module a; endmodulemodule b; endmodule` and `module a; zzqq yy; endmodule` are
  **rejected** at parse (no `import ::*` in scope).
- `nettype int nt; nt a;` (declared nettype) and `import pkg::*; foo_type b;` (wildcard in
  scope) are **accepted** (soundness preserved).
- The SV external corpus stays **14/14** (`sv_external_corpus_triage_gate`,
  incl. uvm_pkg ×2 / scr1 / friscv / veer) — the decisive regression oracle.
- Realistic corpus + `cargo test --features generated_parsers --lib` stay green; SV
  shape-contract gate green (manifest updated if `net_type_id`'s captured shape changes).
- Books ↔ code lockstep (the SV parser book + grammar-wellformedness chapter note the new
  parse-time rejection); release/schema bump decided per the AST-shape delta.

## Task Tree

- ID: `SV-PARSE-STRICT`
  Status: `active`
  Goal: the SV parser rejects provably-undeclared type/nettype identifiers at parse time, soundly.
  Children: `SV-PARSE-STRICT.1`, `SV-PARSE-STRICT.2`, `SV-PARSE-STRICT.3`, `SV-PARSE-STRICT.4`, `SV-PARSE-STRICT.5`, `SV-PARSE-STRICT.6`, `SV-PARSE-STRICT.7`, `SV-PARSE-STRICT.8`, `SV-PARSE-STRICT.9`, `SV-PARSE-STRICT.10`

- ID: `SV-PARSE-STRICT.1`
  Status: `done`
  Goal: scope + root-cause (tools-first) the generator-found parser over-acceptance; capture the director-confirmed parser/elaborator boundary + the sound-gating design.
  Acceptance: this file records the tools-proven root cause, the confirmed boundary, and the sound fix design (with the wildcard-import escape).
  Verification: A/B + AST dump + `--trace debug` (all in this file); pure-docs, no code change.
  Commit: `PGEN-SV-PARSE-STRICT-0001`

- ID: `SV-PARSE-STRICT.2`
  Status: `done`
  Goal: implement the sound gate on the `net_declaration` `nt a;` branch — known-type/nettype OR wildcard-import-open — plus the `wildcard_import_open` fact emission and the `nettype_declaration` `type_name` emit.
  Acceptance: the Acceptance Criteria above hold; SV external corpus 14/14; decisive A/B; no cross-grammar regression.
  Verification: A/B (release `parseability_probe`): all 4 reject cases REJECT (`endmodulemodule b;`, `module a; zzqq yy;`, `foo_type b;` no-import, bare `nt a;`); all 6 accept cases PASS (declared nettype file/module scope, wildcard-import file/module scope, plain `wire`, plain `logic`) + 3 net-decl sanity (wire-vec, tri/wand, multi-net). SV external corpus **14/14** (`sv_external_corpus_triage_gate`: parse_pass_total=14, parse_fail_total=0). lib `--features generated_parsers` 689/0 (shape-contract incl. the updated fact-kind registry test → 4 kinds). Grammar-only (engine untouched). One mid-implementation regression found+fixed tools-first: an inline `phase: branch` predicate is flattened rule-wide (`branch_predicates_for_rule`) and wrongly gated the `wire a;` branch → moved the wildcard gate to a `phase: post` helper rule (`wildcard_escape_nettype_identifier`), branch-local. KM card `branch-predicate-is-rule-wide`.
  Commit: `PGEN-SV-PARSE-STRICT-0002`

- ID: `SV-PARSE-STRICT.3`
  Status: `deferred`
  Goal: extend sound store-gating to the sibling ungated identifier-categorization rules (port-header / net-type family — the broader `GRAMMAR-WELLFORMED.A2.1` "(4b)" residual), each with its own corpus-verified slice.
  Acceptance: each sibling rule consults the store; corpus 14/14 preserved per slice.
  Verification: `pending`
  Commit: `pending`

- ID: `SV-PARSE-STRICT.4`
  Status: `done` (found already repaired 2026-12-17, see Verification; ROUTED + PARKED 2026-09-15 by `SV-CORPUS-GRAD.17`, `PGEN-SV-CORPUS-GRAD-0395`; found while proving the `.13w` store-gate explanations, NOT blocking the SV release — it blocks no bar row, and the row that exposed it leaves the bar by a proof that never reaches this shape)
  Goal: the unresolved-wildcard-import ESCAPE covers every declaration shape, not only the `net_declaration` alias branch — today `T x = new();` under an in-scope `import pkg::*;` of a package the unit does not declare is REJECTED although the parser cannot prove `T` undeclared, which is the one direction the `2026-06-09` director-confirmed boundary forbids ("accepts when it cannot prove").
  Measured (release `parseability_probe` `bcd1193a…`, `--profile sv_2017`, the five tracked shapes under `docs/tasks/artifacts/sv_parse_strict/wildcard_escape_shapes/`, re-derived by its `probe.sh`): with `import pkg::*;` in scope and `pkg` nowhere declared, `T x;` **PASS**, `T x = 1;` **PASS**, `T x[3];` **PASS**, `T x = new();` **FAIL** (`furthest_position=38` at module scope, `34` at compilation-unit scope); with `class T; endclass` present, `T x = new();` **PASS**. WHERE: `wildcard_escape_nettype_identifier` (`grammars/systemverilog.ebnf:5224`) is reached only from the `net_declaration` alias branch — a net cannot take a class-`new` initializer, so the class-variable reading is the only one that could accept the shape and it is store-gated with no escape.
  Acceptance: `T x = new();` under an unresolved wildcard import ACCEPTS; every `.2` reject case still REJECTS (`endmodulemodule b;`, `module a; zzqq yy;`, `foo_type b;` with NO import, bare `nt a;`); the SV corpus lanes show no `pass → fail` and the accept-set move is enumerated.
  Verification: `probe.sh` on release `1.0.255`: the six shapes **PASS**. The escapes of `SV-CORPUS-GRAD.27` to `.31` (releases `1.0.239` to `1.0.243`) brought the type positions one by one, and nobody came back to this leaf. The refusals of `.2` without an import still stand. Two positions and one whole form of import were still missing: they are `.5`.
  Commit: `PGEN-SV-PARSE-STRICT-0003` (documents only)

- ID: `SV-PARSE-STRICT.5`
  Status: `done` (2026-12-18, release `1.0.256`, `PGEN-SV-AST-SHAPE-FIDELITY-0017`; opened 2026-12-17)
  Goal: a name that an import names or may bring is accepted at every type position. The boundary above says that the parser refuses what it can prove undeclared; these it cannot prove.
  Measured (release `1.0.255`, 138 one-construct texts):
  - **Under `import pkg::*;`** 130 are right. Refused: `x = T::new;`, `class c implements T;`, `interface class c extends T;` and `import "DPI-C" function T f();`.
  - **Under `import pkg::T;`** 34 of the 138 are read, and the rest are refused, unless the exports of the package are given (`--lib-in`). Such an import proves that `T` exists (26.3: it is legal only if the package declares it), and the parser treats the name as unknown: `import pkg::T; module m; T x; endmodule` is refused.
  *Repair:* the explicit import leaves a fact, `imported_name`; each escape asks "an open wildcard import, or this name imported"; the four positions get the escape.
  *Checked on the candidate:* a text gives the same tree under both forms of import, and every tree that the release gives under a wildcard import stays, apart from what `.6` changes. An undeclared name that no import names is still refused.

- ID: `SV-PARSE-STRICT.6`
  Status: `done` (2026-12-18, release `1.0.256`, `PGEN-SV-AST-SHAPE-FIDELITY-0017`; opened 2026-12-17)
  Goal: **a variable is not read as a net.** While an `import pkg::*;` is open, `T x;` in a module is returned as `net_declaration` / `alias`, a net of the nettype `T`, also when the text itself declares `T` as a type.
  Reproducer: `module m; import pkg::*; typedef int T; T x; endmodule`. Without the import the same text gives `data_declaration` / `variable_decl`.
  Measured (release `1.0.255`): one unrelated open import, put in front of 1,424 real files that the parser reads, turns variables into nets in 80 of them (161 declarations). Of 107 files that hold such an import themselves, 35 have a declaration read that way (404 declarations), and one of the 107 has the word `nettype` in it.
  WHY + WHERE: `wildcard_escape_nettype_identifier` asks whether an import is open and not whether the text declares the name; and `package_or_generate_item_declaration` (`priority_first`) asks `net_declaration` before `data_declaration`, so an unresolved name never reaches the variable. The escape is of 2026-06-09, when no other rule could read such a declaration; the type positions got their own in `.239` and later.
  *Repair:* a name that the text declares is never unresolved. An unresolved one is a variable, and a net only where no variable can stand (`T #3 x;`), asked after `data_declaration`.
  *Who sees it:* every consumer of a module with a package import. It goes to the ledger, the contract's migration notes and the changelog, and the consumer is told.

- ID: `SV-PARSE-STRICT.7`
  Status: `done` (2026-12-18, release `1.0.256`, `PGEN-SV-AST-SHAPE-FIDELITY-0017`; opened 2026-12-17)
  Goal: an interface port is a port. In a module whose port list holds names only, `T x;` is returned as `port_declaration` / `interface`, whatever `T` and `x` are.
  Reproducer: `module m(a); input a; typedef int T; T x; endmodule`: `x` is a variable of type `T`, and no port. And `module m(a); input a; T x; endmodule` is accepted, with `T` declared nowhere and `x` not in the list.
  Measured (release `1.0.255`, the 665 files with such a list that the parser reads): 53 declarations read as interface ports, 20 of them, in 5 files, name no port (verilator's `t_trace_complex.v`, `t_trace_enum.v`, `t_trace_split_struct.v`, `t_bitsel_over32.v`, `t_unopt_bound.v`).
  *Repair:* the names of the port list are facts of a scope that ends with the body, and an interface port declaration takes only those, and no type of the text (23.2.2.1).
  *Known rest:* `output x; T x;` with a name `T` that only an import brings is read as an interface port; the direction before it says that it is a variable.
  *Certificate, 2026-12-18:* the sample generator writes no name of the port list in a module item (the fact's producer sits in the header, off its reach path), so `interface_port_declaration` and its three rules were UNKNOWN on the release's first build. They carry a declared witness, `module m(a); bus a; endmodule` (`@witness`, `ENGINE-UNIVERSAL-SERVICES.148`); the gap is `ENGINE-UNIVERSAL-SERVICES.141`'s.

- ID: `SV-PARSE-STRICT.8`
  Status: `done` (2026-12-18, release `1.0.256`, `PGEN-SV-AST-SHAPE-FIDELITY-0017`; opened 2026-12-17)
  Goal: the first port decides the style of the list. 23.2.2.3: "If the direction, port kind, and data type are all omitted for the first port in the port list, then all ports shall be assumed to be non-ANSI style".
  Reproducer: `module m(x); endmodule` is returned as `ansi`, and `module m(a, input x);` is accepted.
  *Repair:* `list_of_port_declarations` refuses a first port that is a bare name. A module of the old style is then parsed once and not twice.

- ID: `SV-PARSE-STRICT.9`
  Status: `todo` (opened 2026-12-17)
  Goal: a declared type name ends with its scope. Today it is known to the end of the text: `module a; typedef int T; endmodule module b; T x; endmodule` is accepted, and so are a type of a function, a class or a block used outside it, and an import inside one module used in the next (3.13, 23.9).
  *Why it matters for trees, not only for verdicts:* the name is then "declared" where it is not, so `.6` and `.7` decide by the wrong fact.
  *To read first:* `visibility: lexical` (`ENGINE-UNIVERSAL-SERVICES.89`) is made for this. Each scope of the language has to open and close, and the cost of an opened scope was measured once (`SV-CORPUS-GRAD.28`: 43,136 of them, entries +16 %). The exported facts of a package and `p::T` have to keep working.

- ID: `SV-PARSE-STRICT.10`
  Status: `done` (2026-12-18, release `1.0.256`, `PGEN-SV-AST-SHAPE-FIDELITY-0017`; opened 2026-12-17 while reading the ports of an ANSI list for `SV-AST-SHAPE-FIDELITY.17`)
  Goal: the restrictions that footnote 2 of Syntax 23-4 puts on an ANSI port. "A ref port shall be of a variable type and an inout port shall not be. It shall be illegal to initialize a port that is not a variable output port or to specify a default value for a port that is not an input port." The examples of 23.2.2.3 mark `module mh4 (var x);` "ERROR: direction defaults to inout, which cannot be var".
  Reproducer, release `1.0.255`, `sv_2017` and `sv_2023` alike: all of these are accepted: `module m(ref wire x);`, `module m(inout var x);`, `module m(var x);`, `module m(output b = 1);` (an output of implicit type is a net), `module m(output wire b = 1);`, `module m(inout c = 1);`. `input a = 1`, `output reg b = 1` and `output var b = 1` are legal and stay accepted.
  *Verilog-2005 already holds the half about defaults:* `ansi_port_default_governed_v2005` lets the header before a bare name decide (`@emit_fact` with `defaults: yes/no`). The SystemVerilog forms have no such rule.
  *Repair:* the header of the port decides where it is written, and the header before it decides for a bare name (`SV-AST-SHAPE-FIDELITY.17`), the same way as in Verilog-2005.
  *Certificate, 2026-12-18:* the generator writes no header that allows the default of a bare port, so `ansi_port_default_inherited_sv` was UNKNOWN on the release's first build; it carries a declared witness, `module m(input int a, b = 2); endmodule` (`ENGINE-UNIVERSAL-SERVICES.141`, `.148`).
  *Before it ships:* the operative test of `feedback_sv_strict_lrm_compliance_default`. The corpus is read for each of the six forms, and a form that real code writes is ruled on before it is refused.
  *Corpus read 2026-12-18* (`rust/target/routed_in_5/g24/sv/footnote2.py`, a reading of the text: comments stripped, each ANSI list of a module, interface or program split at its commas, the kind of each port by 23.2.2.3 with the port before; checked first on a file with the six forms, an inherited `c = 1` and eleven legal neighbours: seven found, no legal one). 16,251 files, 5,319 ANSI port lists, 4 hits, 1800-2023 has the same footnote:
  - `mh4 (var x)` in `ispras-sv-tests` 23.02.02.03_01, under `ifdef NEGATIVE_TEST`: an error test.
  - `inout [31:0] x, y = 1` in iverilog's `module_inout_port_list_def.v`, listed `CE` (compile error expected).
  - `output x = #1 1` in sv2v's `test/error/decl_delay_asgn_port.sv`: an error test.
  - `output wire out1 = 1'b1` in Verilator's `t_var_tieout.v` (bug291), which Verilator compiles and runs.
  *Ruling:* the six forms are refused under `sv_2017` and `sv_2023`. Under `sv_2023_tolerant` the initializer of an output net stays accepted, since a simulator accepts it; the other forms are refused there too. The one corpus file that moves, `t_var_tieout.v` under `sv_2017`/`sv_2023`, is named in the release's enumeration of moved verdicts.
  *Written 2026-12-18* (`rust/target/routed_in_5/g24/sv/strict10.py`; `k.ebnf` becomes `l.ebnf`; checked through the interpreter, nothing compiled). Two facts carry what the port before says:
  - `ansi_port_direction` is the latest direction written in the list. The list opener writes `inout`, and a port that writes none takes it.
  - `ansi_port_header` says whether a bare port that follows may take `= value`: yes after an input or a variable output. Every declared port writes it, and a bare port's `= value` asks for it, as Verilog-2005 already does.
  - Each declared port asks, before its header, whether it may take `= value` itself, from its direction (written or inherited) and its type (`var`, or an explicit data type without a net type).
  - `ref` with a net type is refused, `inout` with `var` too, also when the direction is inherited.
  - The tree does not move. Measured: 28 texts, the six forms and their legal neighbours (inheritance, explicit ports, `mh22`), right in `sv_2017`, `sv_2023` and `sv_2023_tolerant`. The examples of 23.2.2.3 give the standard's answer for every port, and `mh4` is refused (24 of 24). The 125 rows of the table of readings and 150 real files under `sv_2017`, before the step and after it: the same verdict for all 275, the same tree for the 219 read. The checks of the step before read the same after it: the punctuation census over 285, 245 and 245 texts under `sv_2017`, `sv_2023` and `verilog_2005`, and the comparison of the editions, 182 of 182 trees alike between `sv_2017` and `sv_2023`.

  *Corrected 2026-12-18, before the release* (`rust/target/routed_in_5/g24/sv/closedlist.py`; `n.ebnf` becomes `o.ebnf`). Two findings of the adjudication runner, on the release's first build (`rust/target/eng171/repros_debug.log`):
  - **The tolerant profile is a closed list.** The ruling above kept `= value` on an output net under `sv_2023_tolerant` on one corpus file. The director's decision `docs/decisions/project_sv_opt_in_tolerance_profile.md` makes that profile `sv_2023` plus a closed list, "Everything the strict profiles reject for another reason is rejected here too", and a spelling joins only by a ruling of the `.41` kind and the director's call. The runner's superset sweep read five rows that `sv_2023` refuses and the tolerant profile accepted. The rule `ansi_output_net_default_tolerant` is removed: all twelve forms are refused under the three profiles, and the four legal neighbours read (`verify_o.py`). Whether the list takes the initializer of an output net, the `.41` materials ready (the footnote, one corpus file `t_var_tieout.v`, the pair `invalid_output_wire_port_default.sv` and its tolerant twin to be written), is put to the director.
  - **The corpus read did not read the bank.** Three rows of `stimuli/sv/adjudication_repros/` were controls written from the syntax of A.1.3 alone (`SV-CORPUS-GRAD.3.66`, `.3.69`): `output a = 1`, `inout [31:0] x, y = 1`, `output a, b = 1`. Footnote 2 forbids each; they are `invalid` now, with the reversal in their notes (`repros_fix.py`). A reading that reverses a ruling reads the whole bank first.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `SV-PARSE-STRICT.2` | `done` | The sound-gating fix landed (`PGEN-SV-PARSE-STRICT-0002`); the generator-found `endmodulemodule b;` over-acceptance is REJECTED, corpus 14/14. |
| 3 | `SV-PARSE-STRICT.3` | `deferred` | The broader ungated identifier-categorization class (port-header / net-type family, `GRAMMAR-WELLFORMED.A2.1` "(4b)"); `.2` proved the idiom + corpus-safety. Activate on demand. |
| 1 | `SV-PARSE-STRICT.5`, `.6`, `.7`, `.8` | `done` | Released 2026-12-18 with `1.0.256` (`PGEN-SV-AST-SHAPE-FIDELITY-0017`). |
| 2 | `SV-PARSE-STRICT.9` | `todo` | The scopes of type names. After the four, with its cost measured first. |
| 1 | `SV-PARSE-STRICT.10` | `done` | Released 2026-12-18 with `1.0.256`: the six forms are refused (`PGEN-SV-AST-SHAPE-FIDELITY-0017`). |
| — | `SV-PARSE-STRICT.4` | `done` | Repaired by `SV-CORPUS-GRAD.27` to `.31`; measured 2026-12-17. |

The `.1`/`.2` parser bug is FIXED. `.5` to `.8` and `.10` are released with `1.0.256` (2026-12-18). Open are `.9` and `.3` (the sibling ungated-categorization rules), `deferred`.

## Decisions

- `2026-06-09`: **Parser/elaborator boundary = context-aware, sound gating** (director-confirmed via AskUserQuestion). The parser rejects *provably*-undeclared type identifiers at parse time and accepts when it cannot prove (unresolved wildcard import in scope). `endmodulemodule b;` IS a parser bug. Recorded as a standing principle.
- `2026-06-09`: **Highest priority = fix parser bugs ASAP** (director, emphatic): "There is no point on cert-cover if a clearly identifiable parser bug shows up." Defect A (cert-coverage generator faithfulness) is deferred behind this parser fix.
- `2026-06-09`: **Sound gate, not hard gate.** Because the ungated `nt a;` branch is today the de-facto escape for unresolved-import types, the fix must preserve acceptance under an in-scope wildcard import (`has_fact(type_name,$1) OR wildcard_import_open`). A naive hard `has_fact` gate would be unsound.
- `2026-06-09`: **Grammar-only** (engine off-limits, [[feedback_prefer_grammar_leave_engine_alone]]); reuse the proven `@predicate has_fact(type_name, …)` / `@emit_fact type_name` idioms.
- `2026-06-09`: **`.2` now depends on `INLINE-ACTIONS.2`** (director, AskUserQuestion: "Wire branch-start emit first, then fix"). Piece 1 — emit `wildcard_import_open` on the *wildcard* `package_import_item` branch — is a **branch-start** `@emit_fact`, a placement the runtime does not yet fire (tools-proven gap, owned by the new `INLINE-ACTIONS` tree). Rather than reshape the wildcard branch into a dedicated helper rule (the non-elegant workaround), the director directed wiring branch-start emit as a general parser-agnostic feature first; `.2` then expresses piece 1 as a clean inline annotation. (A helper-rule fallback remains available if ever needed.)
- `2026-06-09` (`.2`, tools-first correction): the wildcard escape uses a **`phase: post` helper rule** (`wildcard_escape_nettype_identifier`), NOT an inline `phase: branch` predicate. An inline `phase: branch` predicate is **flattened rule-wide** by `branch_predicates_for_rule` (`semantic_runtime.rs:735`) and evaluated against EVERY branch, so the content-free `fact_count_at_least(wildcard_import_open, 1)` wrongly REJECTED the sibling `wire a;` branch (decisive `--trace-rules` proof). A `phase: post` predicate on a dedicated helper used by only that branch stays branch-local. Captured as KM `branch-predicate-is-rule-wide`.

## Open Questions

- `.2` implementation choice: two single-`has_fact` branches vs. one composed `@predicate_def` disjunction. Resolved in `.2` by whichever keeps the AST shape stable and the change minimal; does not block the frontier.
- Does the SV external corpus exercise the unresolved-wildcard escape, or do its imports all resolve (so a hard gate would also pass)? Answered empirically in `.2` by running the corpus with the gate; the escape is implemented regardless for downstream single-file soundness.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-06-09` | `SV-PARSE-STRICT.1` | A/B parse (t1–t10), AST dump, `--trace debug` on the fail + pass cases, grammar read of `net_declaration`/`net_type_identifier`/`nettype_declaration`/`package_import_item` | root cause proven; pure-docs |
| `2026-06-09` | `SV-PARSE-STRICT.2` | A/B (4 reject + 6 accept + 3 net-decl sanity); `--trace-rules` root-cause of the `wire a;` regression; SV external corpus triage gate; lib `--features generated_parsers` (shape-contract incl. updated fact-kind test); grammar diff review | reject 4/4, accept 9/9; **corpus 14/14** (parse_pass 14, fail 0); lib **689/0**; pass |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `SV-PARSE-STRICT.1` | `PGEN-SV-PARSE-STRICT-0001` | scoping/design (pure docs) |
| `SV-PARSE-STRICT.2` | `PGEN-SV-PARSE-STRICT-0002` | the sound-gating implementation (grammar-only) |

## Changelog

- `2026-06-09`: Created task tree from the director dialogue; `.1` scoping/design done (tools-first root cause + confirmed parser/elaborator boundary + sound-gating fix design); `.2` (implementation) is the frontier.
- `2026-06-09`: `.2` DONE (`PGEN-SV-PARSE-STRICT-0002`) — the sound gate landed (grammar-only, consuming `INLINE-ACTIONS.2`'s branch-start `@emit_fact`). `endmodulemodule b;` / undeclared net-types REJECTED; declared nettype + in-scope `pkg::*` + plain `wire`/`logic` ACCEPTED; SV external corpus 14/14; lib 689/0. A mid-implementation `wire a;` regression was root-caused tools-first (an inline `phase: branch` predicate is flattened rule-wide by `branch_predicates_for_rule`) and fixed by moving the wildcard gate to a `phase: post` helper rule (branch-local). KM card `branch-predicate-is-rule-wide`. `.3` (sibling rules) stays deferred.
- `2026-12-17`: `.4` closed as measured; `.5` to `.9` opened (`PGEN-SV-PARSE-STRICT-0003`). Found by 163 one-construct texts, and by one question put to real files: does an unrelated open import move the tree?
