# Welcome — PGEN SystemVerilog Parser Integration Reference

This book is the **canonical AST reference** for downstream consumers of PGEN's `systemverilog` parser family. The intended primary audience is Nexsim and any other tool embedding the PGEN-generated SystemVerilog parser through the `pgen::embedding_api` host surface.

## What this book covers

- **How to build the generated parser and wire it into your project.** See [Build Recipe](build-recipe.md) and [Public API Surface](public-api.md).
- **What the AST envelope looks like.** See [AST Envelope Structure](ast-envelope.md), [ParseContent Variants](parse-content-variants.md), and [Walking the AST](walking-the-ast.md).
- **The shape every grammar rule produces in the AST dump.** [Grammar Reference](grammar-reference.md) lists every rule with its profiles and the shape it builds; it is derived from the grammar at every commit. [Top-Level Rules](rules-top-level.md) explains the root and the top-level items, and [Json Carrier](json-carrier.md) explains shapes by topic.
- **A worked example and a walker.** [Minimal Module](examples-minimal-module.md) shows the tree the parser builds for the smallest module, and a gate compares the page with the parser. [Walking the AST](walking-the-ast.md) reads the kind and name of each design unit of a six-declaration source; the family's tests run its code. (This line promised example chapters for an interface and a class until 2026-11-11; the book has the one example page.)
- **Schema versioning policy.** See [Schema Versioning](schema-versioning.md). ⛔ The live schema version is **not restated here** — it is held in `docs/contracts/PGEN_SYSTEMVERILOG_PARSER_INTEGRATION_CONTRACT.md` § *SystemVerilog AST-dump schema version*, which is authoritative. This sentence used to carry the number and published `13` while the contract carried `26`.
- **A release-by-release index of what changed and why.** See [Changelog Index](changelog-index.md).

## What this book is NOT

- It is **not** a substitute for the integration contract `docs/contracts/PGEN_SYSTEMVERILOG_PARSER_INTEGRATION_CONTRACT.md`. The contract is the authoritative source of truth; this book documents what the contract describes. **Where the book and the contract disagree, the contract wins.** Please report any disagreement as a documentation bug.
- It is **not** the IEEE 1800 LRM. The LRM is the authoritative SystemVerilog language reference; this book documents PGEN's parser-side AST shape for the LRM-conformant inputs the parser accepts.
- It is **not** a tutorial on SystemVerilog. It assumes you are already an embedded user of the language and need to walk PGEN's AST output programmatically.

## How to use this book

1. **First-time integrators**: read [Quickstart](quickstart.md), then [Build Recipe](build-recipe.md), then [Public API Surface](public-api.md).
2. **Walking the AST**: read [AST Envelope Structure](ast-envelope.md) and [Walking the AST](walking-the-ast.md), then look up the rules you consume in [Grammar Reference](grammar-reference.md).
3. **Pinning to a known shape**: read [Schema Versioning](schema-versioning.md) for the policy and [Changelog Index](changelog-index.md) for the per-release shape changes.
4. **Reporting issues**: follow `docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md` for the bug-report protocol; accepted released-parser bugs land in `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` under the `SV-NNNN` ID family.

## Status

⭐ **The live answer is [Status and Distance to `Done`](status-and-distance.md)** — where this family stands against the three-leg `Done` bar, how much of its corpus passes, and against which denominator. Every figure on that page is derived by `scripts/report_family_status.sh` and held equal to the tree by its `--check` mode, so it cannot quietly go stale.

⛔ **This section deliberately restates none of it, and the reason is measured.** Until 2026-08-30 it carried three hand-written figures and every one of them was wrong: the AST-dump schema was published as `10` here and as `13` two paragraphs above while the contract carried `26`, and the parser was described as *"validated each release by the … external-corpus (14/14) … gates"* while `scripts/audit_done_bar.sh` records the only gate reading that corpus as a **triage** gate — which is not a conformance gate, and leaves leg 3 of the bar unmet. A hand-maintained status paragraph rots (`LIVE-MEANS-LIVE.1a` measured 25 of 61 such fields simply wrong), so this one is now a pointer to a derived surface.

The formal trust statement remains `docs/contracts/PGEN_SYSTEMVERILOG_PARSER_INTEGRATION_CONTRACT.md`: it is authoritative for the shipped parser release, the AST-dump schema version, and what a consumer may rely on. Each shape-affecting change gets its own [Schema Versioning](schema-versioning.md) row, a released-parser bug-ledger entry where it is a genuine bug, and an entry in the [Changelog Index](changelog-index.md).
