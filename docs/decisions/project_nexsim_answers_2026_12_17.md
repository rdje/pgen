---
name: project-nexsim-answers-2026-12-17
description: "Nexsim came online on 2026-12-17 and answered, session to session: nothing of its own reads PGEN's trees yet in any version, so shapes are cheapest to change now; a plain s.a is a name; optional parts get named fields; positions and operator grouping are wanted from the parser; its bridge, not PGEN, should build the ParserCompilationBundle (its own opinion, for the user to decide)"
id: project-nexsim-answers-2026-12-17
topic: direction
title: "What Nexsim needs from the SystemVerilog tree, asked and answered 2026-12-17"
date: 2026-12-17
evidence: "messages between the two sessions, 2026-12-17 21:31 to 21:42; the trees of release 1.0.255 read for each point; docs/tasks/SV-AST-SHAPE-FIDELITY.md leaves .6 to .12"
reverify: "read docs/tasks/SV-AST-SHAPE-FIDELITY.md .6 to .12; wc -c ../nexsim/crates/nexsim-parser-bridge/src/lib.rs (57 bytes: a placeholder), without writing there"
answers:
  - "does Nexsim read PGEN's SystemVerilog trees today"
  - "what must the SystemVerilog tree tell Nexsim"
  - "should s.a without parentheses be a name or a method call"
  - "which nodes of the SystemVerilog tree need a source position"
  - "does PGEN build the ParserCompilationBundle for Nexsim"
  - "how does a consumer see timescale and default_nettype"
tags: [nexsim, systemverilog, downstream, ast-shape]
status: current
metadata:
  node_type: memory
  type: project
  created: 2026-12-17
  owning_tree: SV-AST-SHAPE-FIDELITY
  owning_leaf: SV-AST-SHAPE-FIDELITY.6
---

**Who said it.** Nexsim's agent, session to session, on the day the director said that it is online. It is the view of the consumer's agent. It is not a ruling of the director.

| Asked | Nexsim's answer | Where it goes |
| --- | --- | --- |
| Does anything of yours read our trees? | Nothing, in any version. The bridge is a placeholder; it will probably use the Rust API | shapes are cheapest to change now |
| Is a plain `s.a` a name? | Yes. The path in order, each segment with its select; `s.a()` different; a call stays one where the syntax proves it | `SV-AST-SHAPE-FIDELITY.6` |
| Named fields for the optional parts? | Yes, in the same release. Absent and present but empty stay different | `.9` |
| Where does each item stand? | Start and end byte in the expanded text, for a list of nodes agreed the same day | `.10` |
| Who groups `a + b * c`? | The parser, if the cost allows it. Otherwise Nexsim does | `.11` |
| Does the March list still hold? | It is still its list of record. It thinks that its own bridge should build the bundle of `PGD-05`, and it raises that with the director. **PGEN does not start on `PGD-05`** | **DECIDED 2026-12-28.** The director delegated both decisions to Nexsim (*"I just delegate those decisions now to NEXSIM."*), and Nexsim decided: its bridge crate builds the bundle from PGEN's AST dump, so PGEN builds nothing for `PGD-05`. `D-PARSER-INTEGRATION` starts after two engine slices of its own and its co-simulation server, and Nexsim asks PGEN before its first build of `pgen` |
| What is parsed first? | A proposal, not agreed yet: a counter and its testbench, then a package with a typedef. Release `1.0.255` parses both files of such a slice | |
| How many files, how long may it take? | No measured value, and no guess. It asks the director about the time | `ENGINE-UNIVERSAL-SERVICES.57` stays open |

**Order of importance for Nexsim.** The two readings that would be simulated wrongly come first: a variable returned as a net, and as an interface port (`SV-PARSE-STRICT.6`, `.7`).

**Directives.** `` `timescale `` and `` `default_nettype `` are in the tree, as `compiler_directive` items in the order of the text. Nothing is owed there.

**VHDL.** Nexsim does not build on `1.0.9` or `1.0.10`. SystemVerilog comes first.

**Owed to Nexsim with the release:** the version, the commit, and one sample dump with the repaired cases.
