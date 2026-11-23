---
name: project-regex-tree-change-needs-a-valid-reason-and-a-documented-handoff
description: "DIRECTOR INSTRUCTION (2026-11-23, verbatim inside): the tree the regex parser returns for a pattern changes only for an objectively valid reason and when there is no other choice; the change is then documented thoroughly in the contract RGX reads when it integrates that release"
id: project-regex-tree-change-needs-a-valid-reason-and-a-documented-handoff
topic: ast-and-contracts
title: "A regex tree change needs an objectively valid reason, no other choice, and a thorough entry in the document RGX integrates from"
date: 2026-11-23
evidence: "The director's message of 2026-11-23, answering the plan for the extended class slice of REGEX-PCRE2-FIDELITY ROUTED-IN-5 part 3. RGX reads the body of an extended class structurally (rgx-core/src/parsing.rs, convert_typed_extended_class and collect_extended_class_ranges, read on 2026-11-22 at RGX f6e5acd). Release 1.1.108 (PGEN-REGEX-PCRE2-0055) moved four verdicts and no tree: 1,925 oracle patterns accepted before and after, every tree byte-identical."
reverify: "grep -n 'Tree changes' docs/contracts/PGEN_REGEX_PARSER_INTEGRATION_CONTRACT.md; make -C rust regex_ast_shape_contract_gate"
answers:
  - "may I change the tree the regex parser returns for a pattern"
  - "what must a regex release document when the AST of an accepted pattern changes"
  - "which document does RGX use when it integrates a new PGEN regex parser release"
  - "does an unannotated regex shape need a before and after entry when it changes"
  - "where is the migration entry for a regex shape change written"
  - "RGX reads the extended class body structurally — may its shape move"
  - "is keeping the tree more important than matching PCRE2"
tags: [regex, ast, tree-shape, contract, rgx, handoff, schema-version, director-decision]
status: current
metadata:
  node_type: memory
  type: project
  director_directive: true
  created: 2026-11-23
  owning_tree: REGEX-PCRE2-FIDELITY
---

# A regex tree change needs a valid reason, no other choice, and a documented handoff

**THE INSTRUCTION (the director, 2026-11-23, verbatim).** "in case you need to change the returned AST for the
pattern for an objectively valid reason, do so if there is no other choice, but then I would need to thoroughly
document that change in the contract or handoff document RGX will use when integrating the corresponding new PGEN
regex parser release".

It answered a plan that said the next regex slice "keeps today's tree for every pattern accepted today, because RGX
reads that tree structurally".

## What it rules

1. **Keeping the tree stays the first choice.** A release that moves verdicts and no tree needs nothing from a
   consumer's walker. Look for that form first, and measure it: every tree of the patterns accepted before and
   after is byte-identical, under each profile.
2. **A tree may change when two things hold.** The reason is objective: the present shape cannot carry what the
   reference requires, or it carries something wrong. And no form that keeps the shape exists; the forms tried and
   why each failed are part of the record. Convenience of the grammar is not a reason.
3. **Then the change is documented thoroughly, where the integrator reads.** That document is the regex contract,
   `docs/contracts/PGEN_REGEX_PARSER_INTEGRATION_CONTRACT.md`, in the section of the release that carries the change.
   The regex book's changelog note "For RGX maintainers" points to it.
4. **PCRE2 fidelity is not traded for a stable tree.** The default profile reads what PCRE2 reads
   (`project_regex_pcre2_faithful_by_default_relaxed_optout.md`). If the two conflict, the tree changes under this
   rule; the verdict does not stay wrong.

## What "thoroughly" holds (my reading of the instruction, to be applied as written until the director corrects it)

For each shape that changes, the release section of the contract has an entry "Tree changes" with:

- the construct and the rule, and one pattern that shows it;
- the tree before and the tree after, as JSON, for that pattern;
- which patterns are touched and which are not (a new acceptance alone, or patterns accepted before too);
- the reason, and the shape-preserving forms that were tried with the measurement that ruled each out;
- what a walker must change, in the consumer's terms, and whether the `relaxed` profile keeps the old tree;
- the schema-version consequence under the regex book's "Schema Versioning" page, for annotated and for
  unannotated shapes alike: an unannotated shape that a consumer is known to read gets the same entry;
- the check that holds it: a lock test on the new shape and the shape manifest's entry.

A new acceptance with a new shape is not a change to an existing tree. It gets the same entry without the "before".

## Where the migration entry lives

The regex book's "Schema Versioning" page asked for a `MIGRATION.md` entry; no such file exists in this repository.
The contract's release section is the migration entry. The page says so since this record.

## Related

- `project_regex_pcre2_faithful_by_default_relaxed_optout.md`: the default profile is PCRE2's, `relaxed` is the opt-out.
- `docs/knowledge/a-narrowing-with-an-opt-out-profile-gate-a-positive-alternative-and-give-the-gate-the-other-profile.md`:
  how a narrowing keeps the old reading, and the old tree, under `relaxed`.
- PGEN never writes in RGX or LINKEDSPEC; RGX decides when it moves its pin.
