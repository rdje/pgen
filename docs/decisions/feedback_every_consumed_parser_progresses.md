---
name: feedback-every-consumed-parser-progresses
description: "STANDING DIRECTIVE (director, 2026-12-16): SystemVerilog and VHDL for Nexsim, rtl_frontend and rtl_const_expr for RTLSyn, regex for RGX and the full JSON standard all have to progress; the agent sets the order. Replaces the exclusivity of the SystemVerilog lane lock of 2026-08-08 and 2026-08-10; its quality bar stays."
metadata:
  node_type: memory
  type: feedback
id: feedback-every-consumed-parser-progresses
topic: direction
title: Every parser a project waits for progresses; the order is the agent's
date: 2026-12-16
answers:
  - "is the SystemVerilog lane lock still in force"
  - "may I work on VHDL, JSON, rtl_frontend or rtl_const_expr before SystemVerilog ships"
  - "which parser goes to which project"
  - "who decides the order between the parsers"
  - "what does RTLSyn need from PGEN"
  - "how do I keep one parser family from starving the others"
reverify: grep -n 'Do not overlook' docs/decisions/feedback_every_consumed_parser_progresses.md
---

# Every parser a project waits for progresses; the order is the agent's (director, 2026-12-16)

**Status:** standing directive.

Director, verbatim, 2026-12-16 about 23:10: *"Do not overlook, systemverilog.ebnf, vhdl.ebnf to release to NEXSIM and rtl_frontend.ebnf and rtl_const_expr.ebnf to RTLSYN if I am not mistaken. I know I am asking a lot from you with my HDL parsers, my regex parser and now a fully compliant json parser. You handle the priorities but they all need to progress."*

| Parser | Goes to | Owner of the work |
| --- | --- | --- |
| `systemverilog`, `systemverilog_preprocessor` | Nexsim | `SV-CORPUS-GRAD` |
| `vhdl` | Nexsim | `CORPUS-GRAD-ALL.2` |
| `rtl_const_expr`, `rtl_frontend` | RTLSyn | `RTL-CE-REQUIREMENTS`, `RTL-FE-REQUIREMENTS` |
| `regex` | RGX | `REGEX-PCRE2-FIDELITY` |
| `json` | no project named yet; the whole standard | `JSON-RFC8259` |

## What it changes

- The lane lock of 2026-08-08 and 2026-08-10 (*"Do not depart from this until the SV parser is shipped"*, [[project_nexsim_sv_signoff_delivery_focus]]) no longer keeps work out of the other families. **Its bar stays**: the SystemVerilog parser ships with 100 % confidence and no waiver.
- The rule "never pivot to another tree while the repository is dirty" stays. The families take turns between commits, not within one.

## Talking to the two projects

Director, the same evening, verbatim: *"You'll be able to directly exchange, talk to both NEXSIM and RTLSYN when their agents will be online and reasonbraid back online. You'll able at that time to clarify things with them in person."* Until then their written lists are the source: RTLSyn's of 2026-03-28 (`RTL-CE-REQUIREMENTS`, `RTL-FE-REQUIREMENTS`) and Nexsim's of 2026-03-22 ([[project_nexsim_first_slice_list_read_2026_11_06]]). Both may be out of date, which is the first question to each. Reasonbraid is not used before the director says that it is back. ANVIL, the director's generator of synthesizable SystemVerilog, is the source of complex RTL for the RTLSyn pair; RTLSyn's agent will talk to ANVIL's itself.

## How the order is set

1. A defect that a consumer reports, or a wrong answer in a released parser, goes first ([[feedback_fix_parser_bugs_asap_highest_priority]]).
2. **One release train.** An emission chain costs about six hours, whether it carries one family or five. So a shared release carries what is ready in every family, and no family of the table goes two shared releases in a row without a slice of its own.
3. Between equals, the small step that unblocks a consumer goes before the large one.

**Why:** the director has three projects waiting for five parsers. One lane at a time left `rtl_frontend` and `rtl_const_expr` labelled `Mostly Done` since June, while constructs that RTLSyn asks for, `case` among them, are refused (measured the same evening).
