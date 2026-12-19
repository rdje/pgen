# Walking the AST

This chapter shows how to walk the tree the SystemVerilog parser dumps. Every Rust block on this page is copied from
`rust/src/families/systemverilog/sv_book_calls.rs`, a test module the family's tests compile and run.

## What the tree is made of

The tree is JSON. Four things appear in it:

- **An object with a `kind` field** is a *typed shape*: a rule's return annotation built it and named its fields. `kind` says which alternative of the rule was read.
- **The root** is the one object tagged `type` instead: `{type: "systemverilog_file", source_text: [...]}`.
- **An array** is a list (a module's items, a header's ports) or an *untyped sequence*: the children of a rule that has no annotation, in the order of the source. An optional element that matched nothing is `[]`.
- **A string** is text the parser matched. A bool, a number or null is a value an annotation wrote.

An object's fields come sorted by name, so their order says nothing about the source. An array keeps the order of the source.

The generic walk visits everything and needs to know no rule:

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-generic -->
<!-- END DERIVED svpp_contract_reference.py -->

A walker written for one purpose opens the shapes it knows and falls back to this walk for the rest. The fallback matters: a release may add a `kind`, and a walker that stops on a kind it does not know breaks on every such release. Stop on an unknown kind only where you compare schemas first ([Schema-version-aware walking](#schema-version-aware-walking)).

## Wrappers

Many shapes hold one field, `body`, around the shape that carries the content:

- `description` around each design unit at the top level;
- `package_item` and `declaration` around a class or a function declared at the top level.

In the source used below, the path from the root's list to the module's header is `description` → `module_declaration` → `ansi` → `header`.

No node records the edition it was read under. A rule the editions define differently gives the same node under each, and a field one edition lacks is `[]` there (since release `1.0.256`, schema 35). Through `1.0.255` such a rule wrapped its node in `{kind: "sv_2017" | "sv_2023" | "verilog_2005", body}`, and the path above read `description` → `module_declaration` → `sv_2017` → `ansi` → `header`.

Follow `body` until the kind you want:

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-wrappers -->
<!-- END DERIVED svpp_contract_reference.py -->

## Names

A name is an object, `{body: "<identifier>"}`, in a field called `name`. A declaration's own name is the `name` field nearest its root. Names further down belong to what it contains: its parameters, its ports, its items.

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-name -->
<!-- END DERIVED svpp_contract_reference.py -->

## Putting it together

The design units a source declares:

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-units -->
<!-- END DERIVED svpp_contract_reference.py -->

On this source:

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-fixture -->
<!-- END DERIVED svpp_contract_reference.py -->

the call, and what it reads:

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-entry -->
<!-- END DERIVED svpp_contract_reference.py -->

> Until 2026-11-11 this page showed a walker that dispatched on `type` values `"module"`, `"interface"` and `"class"`,
> and an `extract_identifier` that walked "to the matched terminal text". The tree has neither: `type` is on the root
> alone, and a name is `{body: "<identifier>"}`. The code above is run by the family's tests on the source shown
> (`SV-CORPUS-GRAD.13c.2v.38`).

## Operators and their order

{{#include ../../contracts/PGEN_SYSTEMVERILOG_PARSER_INTEGRATION_CONTRACT.md:grouping-a-chain}}

## Schema-version-aware walking

`AstDumpPayload` has **no** `schema_version` (or `root`) field — the real struct is `dump_json`/`truncated`/`full_bytes`/`emitted_bytes`. The AST-dump schema version is not in the payload. You **pin** it from `docs/contracts/PGEN_SYSTEMVERILOG_PARSER_INTEGRATION_CONTRACT.md` § "Contract Identity" as a constant in your consumer. Since embedding API `2.4.0` the library says which schema its parser writes, `parser_embedding_api_contract().family_contracts["systemverilog"].ast_dump_schema_version`: compare the two before you walk, and when they differ read the contract's "Schema Versioning" table for what changed. The shape-contract manifest (`rust/test_data/ast_shape_contract/systemverilog_v1.json`) is the machine-checkable lock that fails CI if the parser drifts from the pinned schema.

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: schema-pin -->
<!-- END DERIVED svpp_contract_reference.py -->

See [Schema Versioning](schema-versioning.md) for what triggers a schema bump and what stays stable within a single schema version.
