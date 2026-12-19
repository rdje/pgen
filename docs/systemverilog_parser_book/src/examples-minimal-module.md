# Worked Example: Minimal Module

A "what does the AST actually look like" walkthrough for the simplest possible SystemVerilog input.

## Input

```systemverilog
module m; endmodule
```

(Note the trailing newline — the parser typically requires it for EOF handling on the final construct.)

## Reproducing the dump

```bash
printf 'module m; endmodule\n' > rust/target/minimal.sv
rust/target/release/parseability_probe \
    --parse-dump-ast-pretty systemverilog rust/target/minimal.sv rust/target/minimal.json --profile sv_2017
```

## The tree

The dump is the parser's node for the entry rule, `{content: {Json: <the tree>}, rule_name, span}`
([AST Envelope](ast-envelope.md)). The tree, under `sv_2017`:

```json
{
  "source_text": [
    {
      "body": {
        "body": {
          "end_label": [],
          "header": {
            "attributes": [],
            "imports": [],
            "keyword": {
              "kind": "module"
            },
            "lifetime": [],
            "name": {
              "body": "m"
            },
            "parameters": [],
            "ports": []
          },
          "items": [],
          "kind": "ansi",
          "timeunits": []
        },
        "kind": "module_declaration"
      },
      "kind": "description"
    }
  ],
  "type": "systemverilog_file"
}
```

Read from the outside in:

- The root, tagged `type: "systemverilog_file"`, holds `source_text`: a list with one item per top-level item of the source. Here it has one.
- The item is a `description` whose `body` is a `module_declaration`.
- Under it comes the form of the header: `ansi`, the form whose port list is part of the header. No node records the edition the rule was read under (since release `1.0.256`, schema 35; through `1.0.255` a `{kind: "sv_2017", body}` layer stood between `module_declaration` and `ansi`).
- `header` holds the keyword (`module`), the name as `{body: "m"}`, and an empty list for each thing this module does not have: attributes, imports, a lifetime, parameters, ports.
- `items` is the module's body, empty here. `end_label` and `timeunits` are empty too.

An object's fields are sorted by name, which is why `kind` comes after `body`.

> Until 2026-11-11 this page showed no tree the parser builds: a "pre-annotation" block whose values were placeholders
> (`<calibrated_after_first_run>`) and a "hypothetical post-slice shape" with fields `items`, `name` and `ports` on a
> `description`. The tree above is the release probe's, and the book's replay gate compares it with the parser's dump at
> every commit that has the probe (`SV-CORPUS-GRAD.13c.2v.38`).

## Walker code for this input

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: minimal-module -->
<!-- END DERIVED svpp_contract_reference.py -->

## Why this example is the canonical first-test

The minimal module is the canonical first-test for SV parser integration because:

- **It exercises `systemverilog_file → description → module_declaration`** — three layers of the top-level dispatch.
- **It has no statements, ports, or parameters** — so the AST tree is shallow enough to reason about by hand.
- **It is in the integration contract manifest** as `minimal_module` — drift here surfaces immediately.

If your downstream integration cannot parse this input successfully, the integration is broken upstream of any SV-specific concern. Start here when triaging.
