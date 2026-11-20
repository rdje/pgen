---
name: project-strict-compliance-is-a-north-star-the-standard-is-the-judge
description: "DIRECTOR DIRECTION (2026-11-18, six messages in one morning, verbatim inside): PGEN's north star is to be the tool people use to generate parsers when they look for strict compliance with LRMs and specifications. Every PGEN parser is 100 % compliant by default, no deviation allowed by default. The standard is the judge of accepted syntax, semantics and meaning; a reference tool is a witness. A tool's deviation is reported upstream only when a recorded search shows the tool does not know it; the engineer drafts, the director sends. A witness is read at its latest version."
id: project-strict-compliance-is-a-north-star-the-standard-is-the-judge
topic: direction
title: "Strict compliance is a north star: the standard is the judge, tools are witnesses, no deviation by default"
date: 2026-11-18
evidence: "docs/tasks/SV-CORPUS-GRAD.md, release block of svpp 1.0.24 (PGEN-SV-CORPUS-GRAD-0521): ledger SVPP-0060 (Verilator 5.050 and Icarus 13.0 read one text two ways; 1800-2017 §22.5.1 decides) and SVPP-0061 (a branch kept for compatibility with no sentence behind it)"
reverify: "grep -c 'SVPP-0060\\|SVPP-0061\\|SVPP-0062' docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md; verilator --version; iverilog -V | head -1"
answers:
  - "who decides when Verilator and Icarus disagree about a construct"
  - "may a PGEN parser keep a behaviour because a simulator accepts it"
  - "is strict compliance with the standard a goal of PGEN or only of the SystemVerilog parser"
  - "when do we report a defect to Verilator, Icarus or another reference tool"
  - "what do I do when the standard is silent or ambiguous"
tags: [north-star, compliance, lrm, systemverilog, vhdl, reference-tools, upstream, director-decision]
status: current
metadata:
  node_type: memory
  type: project
  director_directive: true
  created: 2026-11-18
  owning_tree: SV-CORPUS-GRAD
  owning_leaf: SV-CORPUS-GRAD.13c.2v.64
---

**What the director said (2026-11-18), verbatim, in the order it was said.**

1. *"Isn't the SV LRM the judge, I mean the one who decides, or it doesn't work that way?"* Asked when a status line of mine set the standard and two tools side by side with no verdict.
2. *"the SV and VHDL LRMs are the judges, they decide what about the accepted syntax and semantics and meaning. so pleas use them to settle disputes or conflicting results."*
3. *"To me we should 100% stick the what the LRMs say"*, and: *"only report upstream if those defects are new to those tools, I mean if those defects are not already described by those tools documentations. … before reporting upstream we need to be 100% certain that those defects are not already known"*.
4. *"PGEN parsers shall be 100% compliant w.r.t to LRMs and specifications, no deviation allowed by default."*
5. *"One of PGEN's north star is to become the tool to use to generate parsers when people are looking for strict-compliancy to LRMs and specifications."*
6. *"Please always use the very latest versions of tools like Verilator, Icarus, ... That's important when reporting defect upstreams to be sure to do so against their latest version."*

**What it binds.** It widens [[feedback_sv_strict_lrm_compliance_default]] from the SystemVerilog parser to every PGEN parser and its specification, and makes it a north star ([[project_north_star]]).

- **The standard is the judge.** A dispute is settled by the standard's sentence, quoted from the text in this repository, with the verdict stated first. That covers two tools, two readers, a test against a tool, an old behaviour against a new one. For VHDL the text is under `docs/vhdl/`; for SystemVerilog and Verilog under `docs/systemverilog/` and `docs/verilog/`.
- **A tool is a witness.** What a tool does says how much real code may rely on a form, and what a fix may move. It never says what the form means.
- **A witness is read at its latest version,** and named with it. On 2026-11-18 Verilator went from 5.050 to 5.054, the latest release (5.050 is kept beside it under `/opt/homebrew/Cellar/verilator/`); Icarus 13.0 was the latest release. No VHDL tool is installed on the host yet. Before a report goes upstream the text is read on the tool's development head, not only on its latest release.
- **No deviation by default.** A default behaviour that departs from a quoted sentence is a defect: logged, owned, fixed. It is never written as a limit. A reading the standard does not give may exist only as a named option that is off by default ([[project_sv_opt_in_tolerance_profile]]).
- **A behaviour kept "for compatibility" needs a sentence.** With none, it is a defect. `SVPP-0061` was one: a branch whose comment called it a legacy form.
- **Where the standard is silent or ambiguous,** say so in those words, name the clause that is silent, and only then weigh tools and the corpus. The decision is recorded as a decision, not as the standard's.
- **The bounding ruling of 2026-08-10 stands.** "Not in the standard" is a citation, never an inference, and a tightening is priced first: count the corpus, read every file that would move.

**Reporting a tool's deviation upstream.**

- Two things are established first, each with evidence in the leaf:
  1. *It is a defect.* The sentence quoted, the edition named, a minimal text that reproduces it.
  2. *The tool does not know it.* A recorded search of five places: its documentation (quirks, extensions, limitations), its issue tracker, open and closed, its changelog, its own tests (a test that pins the behaviour means it is deliberate), and its latest development build.
- A hit in any of the five: no report. The link goes beside the deviation in the leaf.
- "100 % certain it is not known" is read as "a recorded search of the five places found nothing". The engineer said so to the director when the rule was given: absence cannot be shown another way.
- Nothing found: the engineer drafts the report in this repository. Sending it is the director's, or done on his order for that one report. It goes out under his name.

**First application, the same day.** `SVPP-0060` and `SVPP-0061` were found while release `1.0.24` was prepared. A count of the corpus by text found no define of the first form and two of the second, both refused at the define by another sentence of the same clause.

- The engineer first announced that both fixes would go into `1.0.24`. He then read the clause and the tools at their latest versions, and withdrew that within the hour.
- *Why.* The sentence that decides `SVPP-0060` also forbids expanding a macro inside the inner literal, and the service expands one there (Icarus keeps it, Verilator expands it: the two tools change sides inside one sentence). And for a `` `" `` that nothing closes, the clause's sentence on the token asks for no second one, the service refuses such a token, and Icarus accepts it; the engineer could not ground the service's rule, logged it as a report (`SVPP-0062`), and took the fix of `SVPP-0061` to depend on it.
- *What settled it, an hour and a half later.* The same clause, ninety lines above: "The text specified for macro text shall not be split across the following lexical tokens: ... String literals", with the standard's own example of a string that a macro's text opens and the source closes, "illegal syntax". A macro text that holds only the opening of a string literal is split across it. So the service's refusal is the standard's, `SVPP-0062` is rejected, and `SVPP-0061`'s fix is to refuse the define. Icarus accepts the standard's own illegal example; Verilator refuses it.
- *So.* What a macro string means is read sentence by sentence in the next release, with both entries. Release `1.0.24` ships what was validated: where a macro string is.
- *The lesson, which is the rule above applied to the engineer:* the whole clause is read before a decision is announced or a question is logged. Both mistakes of that morning were one search away.

**Second application, the same day: a text the standard does not decide.** For `` `define S `"a "`G" b`" `` the engineer had published, in two commits, that the standard keeps the macro `` `G `` unexpanded ("Macro substitution ... shall not occur within string literals"). The same clause also says "Such usages shall be substituted after the outer macro is substituted", and in the replaced text the usage stands outside any string literal. Icarus takes the first reading, Verilator the second.

- *What was done.* The published sentence was withdrawn in the commit of preprocessing service `1.1.7`, in every document that carried it, with the words "not decided by the standard". The service's behaviour was kept and recorded as this project's decision, with both sentences beside it (the expansion contract's entry on `SVPP-0060`).
- *The rule it adds.* Before a text is called decided, every sentence of the clause that speaks of its tokens is read against it, not the first that fits. Where two sentences give two readings, the record says so in those words, names both, and names the decision as a decision.

**Third application, 2026-11-20: a question parked for a later release, settled by reading its sentence first.** Release `1.0.25` makes the parser refuse a define split across a string literal (`SVPP-0063`).
Writing its candidate, the engineer read 1800-2023's sentence on the token `` `""" `` ("the use of \" or \"\"\" always starts a string literal and shall have a corresponding terminating delimiter"), which settled the question a later leaf held (`.13c.2v.66` item 3): between two `` `""" `` a quotation mark starts a string literal, so `` `"""5" disk`""" `` is illegal. It went into the same release (`SVPP-0064`). Verilator 5.054 agrees; Icarus 13.0 does not.
Inside a conditional block the parser cannot know whether the block is compiled: every verdict there is the standard's (an ignored block must still follow the lexical conventions, §22.6), and the clause the parser names is the compiled case's; whether it should name both is an owed question (`.13c.2v.66` item 8), recorded as one.
