# The Json Carrier

This chapter is a flat reference table of every `systemverilog.ebnf` rule that carries a `-> ...` return annotation, and the JSON shape that annotation produces.

> **Note:** How many rules carry a return annotation is counted on [Grammar Reference](grammar-reference.md), *At a glance*. A rule without one builds its default shape, described in [AST Envelope Structure](ast-envelope.md). Until release `1.0.256` this note called the annotation campaign "in early phase"; [Schema Versioning](schema-versioning.md) withdrew that on 2026-11-11.

## Schema 35 (release `1.0.256`): what changed in every row below

Release `1.0.256` changes the tree in a few ways that hold for every rule, so they are written once here; a row below
says more only where its rule did something of its own. The trees are those of the compiled parser.

- **A token is its text.** A keyword or a system name that a field holds is a string: `"keyword": "enum"`,
  `"static_keyword": "static"`, `"name": "$display"`. Through `1.0.255` it was the pair `[<comment>, "enum"]`, the
  comment or layout before the token and the token, and a comment written there stood in the tree
  (`[["/* c */"], "$display"]`; `SV-AST-SHAPE-FIDELITY.8`, ledger `SV-0150`).
- **An optional part is its value, or `[]`.** A label, an end label, an initial value, the arguments of a call, the
  value of a named connection, the `else` of a constraint: the field holds the value itself and no punctuation. Through
  `1.0.255` such a field was the group as written, `[{kind: "colon"}, <name>]`, `[{kind: "assign"}, <expression>]`,
  `[{kind: "lparen"}, …, {kind: "rparen"}]` (`SV-AST-SHAPE-FIDELITY.9`). Where absent and empty differ, they stay
  apart: `.p` is `{kind: "named", name, value: []}` and `.p()` has `value: {expression: []}`; `f` and `f()` differ the
  same way.
- **No node names the edition.** 78 rules returned `{kind: "sv_2017" | "sv_2023", body}`; they return the node they
  read (`SV-AST-SHAPE-FIDELITY.14`). A rule of one reference returns that reference, not `{body: <it>}`; a name keeps
  its `{body: "x"}`.
- **One text, one tree, in both editions** (`SV-AST-SHAPE-FIDELITY.15`). A field one edition lacks is `[]` in it
  (`final_specifier` of a `sv_2017` class, `lifetime` of a `sv_2023` one, `dynamic_override` of a `sv_2017`
  prototype); one construct has one name (`nettype_id`, `nettype`, `{kind: "data_type"}` of a nettype declaration in
  both).
- **An expression is a tree by Table 11-2** (`SV-AST-SHAPE-FIDELITY.11`): `{kind: "binary", op, attributes, left,
  right}`, `{kind: "conditional", predicate, attributes, then_expr, else_expr}`, `{kind: "inside", expression,
  ranges}`, and at the leaves `{kind: "primary" | "unary" | "inc_or_dec", …}`. The `first`/`rest` chain is gone.
- **Names that said the wrong thing are renamed** (`SV-AST-SHAPE-FIDELITY.13`): the bounds of a range are `left` and
  `right` (`[7:0]` gave `lo: 7`), the queue slices `dollar_right` / `dollar_left`, `$fullskew`'s limits `limit1` /
  `limit2`, a tolerance `tolerance`.
- **A port says what is written** (`SV-AST-SHAPE-FIDELITY.17`, `.18`): its kind is `declared`, `interface`,
  `inherited` or `named_dot`, and its type `{net_type, var_keyword, data_type}`. Whether it is a net or a variable
  follows from IEEE 1800-2017 23.2.2.3; the contract gives the rules.

## Currently annotated rules

| Rule | Annotation | JSON shape produced |
|---|---|---|
| `systemverilog_file` | `-> {type: "systemverilog_file", source_text: $2}` | `{"type": "systemverilog_file", "source_text": <source_text-shape>}` — root JSON object for any `sv_2017` / `sv_2023` parse. `source_text` field is a flat array of `source_text_item` shapes (since SV-Slice-2). |
| `systemverilog_parseable_file` | `-> {type: "systemverilog_parseable_file", items: $2}` | `{"type": "systemverilog_parseable_file", "items": <parseable_source_item*-shape>}` — alternative entry rule for the parseable-source profile. `items` field carries the array of parseable source items in their raw envelope shape. |
| `source_text` | `-> [$1**]` | `[<source_text_item-typed-shape>, ...]` — flat array of typed source-text items via flatten-spread. Each item is a `{kind: "<name>", body: <envelope>}` typed object (per SV-Slice-3). |
| `source_text_item` (7 branches) | per-branch `{kind: "<name>", body: $1}` (or `{kind: "semi"}` for branch 6) | Typed object with `kind` discriminator: `"description"`, `"local_parameter_declaration"`, `"parameter_declaration"`, `"package_import_declaration"`, `"timeunits_declaration"`, `"compiler_directive"`, `"semi"`. The `body` field carries the matched sub-rule's raw envelope OR a typed sub-rule shape if that sub-rule is itself annotated. For `kind: "description"`, body is now itself typed (per SV-Slice-4). The `semi` branch carries no `body` since it's just a stray `;`. Trailing `semi` dropped in branches 1 and 2 (annotation references `$1` only). **The former 8th branch `comment_only_source_region` was removed (GRAMMAR-WELLFORMED.H.12.5.3): it was engine-shadowed-dead — the layout skipper consumes comments as leading trivia before this rule's branch is tried, so a comment-only region is always absorbed as layout and the `comment_only_source_region` kind was never emitted in any AST (a comment-only file parses to an empty `source_text`). Removing it is accept-identical — no schema/release bump — and narrows the declared union to the kinds that can actually occur. |
| `description` (8 branches) | per-branch `{kind: "<name>", body: $1}` for single-element branches; `{kind: "<name>", attributes: $1, body: $2}` for multi-element branches with `attribute_instance*` prefix | Typed object with `kind` discriminator: `"module_declaration"`, `"udp_declaration"`, `"interface_declaration"`, `"program_declaration"`, `"package_declaration"`, `"package_item"`, `"bind_directive"`, `"config_declaration"`. The `attributes` field (only on `package_item` / `bind_directive` branches) carries the leading `attribute_instance*` iteration. The `body` field carries the matched sub-rule's raw envelope (per-rule typing of `module_declaration`, etc. is a follow-up slice). |
| `compiler_directive` (2 branches; **schema 29**) | passthrough / `{kind: "opaque", text: $2}` | **Since parser release `1.0.217` (`SV-CORPUS-GRAD.3.39`) the body is a TYPED node.** Branch 1 passes through one of the thirteen `*_directive` nodes below (`{kind: "timescale", unit, precision}`, `{kind: "line", number, filename, level}`, …); branch 2 — any other backtick line at file top level (`` `include ``, `` `define ``, the conditional family, a text-macro use, a vendor directive) — is `{kind: "opaque", text: "<the line>"}`. ⚠️ Through `1.0.216` `body` was the directive LINE as one string (`` "`timescale 1ns / 1ps" ``); a consumer that read it as a string must now switch on `body.kind`, and `body.kind == "opaque"` carries the old string as `text`. The thirteen typed names are refused when their arguments do not match the clause's syntax box (`` `timescale frump `` no longer parses). See [Typed Compiler Directives](#typed-compiler-directives-schema-29). |
| `in_scope_compiler_directive` (7 branches; schema 29) | passthrough | The in-scope whitelist (`.3.14b`) as the same typed nodes: `celldefine`, `endcelldefine`, `undefineall` (SV-only), `undef`, `timescale`, `pragma`, `line`. No `opaque` branch in scope, by design. `non_port_module_item` and `class_item` wrap it as `{kind: "compiler_directive", body: <typed node>}` — the same node the top-level container carries. ⚠️ A consumer that exhaustively matches module-item or class-item kinds must carry a `compiler_directive` arm (since `1.0.178`). |
| `resetall_directive` / `celldefine_directive` / `endcelldefine_directive` / `nounconnected_drive_directive` / `end_keywords_directive` / `undefineall_directive` (schema 29) | `-> {kind: "<name>"}` | The argument-less directives (IEEE 1800-2017 §22.3, §22.10, §22.9, §22.14, §22.5.3). `undefineall_directive` is `@profiles: ["sv_2017", "sv_2023"]`; under `verilog_2005` the same text is a text-macro use and lands as `{kind: "opaque"}`. |
| `undef_directive` (schema 29) | `-> {kind: "undef", name: $2}` | `name` is an `identifier` node (`{body}`; simple or escaped — §22.5.2 Syntax 22-4). |
| `timescale_directive` (schema 29) | `-> {kind: "timescale", unit: $2, precision: $4}` | Both slots are `directive_time_literal` nodes `{value: "1" \| "10" \| "100", unit: {kind: "s" \| "ms" \| "us" \| "ns" \| "ps" \| "fs"}}` (§22.7 Syntax 22-6; the magnitude is SYNTAX here — "the valid integers are 1, 10, and 100" — while `timeunit 2ps;` stays derivable through Annex A's own production). `unit.unit` reuses the `time_unit` node kinds. The precision-ordering rule ("at least as precise", §22.7 prose) is NOT judged: `` `timescale 1ps/1ns `` parses. |
| `directive_time_literal` / `directive_time_magnitude` (schema 29) | `{value: $1, unit: $2}` / `-> $2` | `value` is the magnitude text; white space between magnitude and unit is admitted (`1 ns`, the clause's own example). |
| `default_nettype_directive` / `default_nettype_value` / `default_nettype_none_word` (schema 29) | `{kind: "default_nettype", value: $2}` / per-branch `{kind: "<value>"}` | `value.kind` is one of §22.8 Syntax 22-7's eleven: `wire tri tri0 tri1 wand triand wor trior trireg uwire none` — deliberately NOT `net_type` (no `supply0` / `supply1`). |
| `unconnected_drive_directive` / `unconnected_drive_value` (schema 29) | `{kind: "unconnected_drive", value: $2}` / `{kind: "pull0"} \| {kind: "pull1"}` | §22.9: "takes one of two arguments — pull1 or pull0". `nounconnected_drive_directive` takes none. |
| `pragma_directive` (2 branches, `@branch_policy: ordered`; schema 29) | `{kind: "pragma", name: $2, expressions: [] \| $3}` | `name` is the `pragma_name` string (a `simple_identifier`, keywords admitted — `` `pragma protect begin `` has `begin` as a pragma_keyword). Branch 1 is the bare-name form bounded to its LINE (`pragma_line_end`), so `` `pragma once `` followed by an identifier-led item on the next line does not eat that item; branch 2 is the comma-separated `pragma_expression_list` (§22.11 Syntax 22-8). Ordered choice because the grammar's default longest-match tournament would have picked branch 2 whenever the next line began with an identifier. |
| `pragma_expression_list` / `pragma_expression` / `pragma_keyword` / `pragma_name` (schema 29) | `[$1, $2::2*]` / per-branch `{kind: "assignment", keyword, value}` \| `{kind: "keyword", name}` \| `{kind: "value", value}` / passthrough strings | A bare identifier is a `keyword` (the LRM lists `pragma_keyword` first); `pragma_value`'s `identifier` arm is therefore reached only on the right of `=` (`key_method = RSA`). |
| `pragma_value` (4 branches; schema 29) | per-branch `{kind: "group", items}` \| `{kind: "number", body}` \| `{kind: "string", body}` \| `{kind: "identifier", body}` | `group.items` is a nested `pragma_expression_list`; `number.body` is the `number` node (`{kind: "integral" \| "real", body}`); `string.body` a `string_literal` node (`{kind: "double_quoted", body}` with the quotes). |
| `line_directive` / `line_number` / `line_level` / `line_end` (schema 29) | `{kind: "line", number: $2, filename: $3, level: $4}` / `-> $2` / `-> $2` / (regex, no node) | §22.12 Syntax 22-9: `number` a positive integer (`[1-9][0-9]*`, as text), `filename` a `string_literal` node, `level` `"0"` \| `"1"` \| `"2"`; `line_end` is the empty-matching regex that asserts "only white space may appear on the same line … comments are not allowed" — the one directive the clause binds to its line. |
| `begin_keywords_directive` / `keywords_version_specifier` (+ `_sv_2017` / `_sv_2023` / `_v2005`) (schema 29) | `{kind: "begin_keywords", version: $2}` / `{kind: "double_quoted", body: $2}` | `version` carries the quoted literal exactly as `string_literal` does. One profiled token per edition holds that edition's list: IEEE 1800-2017 Syntax 22-10's eight, IEEE 1800-2023's nine (adds `"1800-2023"`), IEEE 1364-2005 Syntax 19-10's four — so `` `begin_keywords "1800-2023" `` parses under `sv_2023` and REJECTS under `sv_2017` ("it shall be an error if an implementation does not recognize the version_specifier"). |
| `lrm_directive_name` / `lrm_directive_name_shared` / `lrm_directive_name_sv_only` / `opaque_directive_line` (schema 29) | (lookahead subject) / `-> $2` | `lrm_directive_name` is referenced only as `!lrm_directive_name` — the guard that keeps the thirteen typed names out of the opaque residue, so a malformed typed directive REJECTS instead of falling back to the 1.0.216 tolerance. `opaque_directive_line` is the 1.0.216 blanket token, now reachable only past that guard. |
| `kw_dir_*` (13 tokens — the count is the grammar's `^kw_dir_` rule set, re-read by the book gate's carrier-table arm; schema 29) | (raw token) | `` `resetall `` … `` `end_keywords `` and `` `undefineall `` (SV-only), each `` trivia /`<name>\b/ ``; `default_nettype_none_word` spells `none`, which is not a reserved word. |
| `expression_or_dist` | `-> {expr: $1, dist: $2::3}` (the dist group is `kw_dist lbrace dist_list rbrace`) | **Shape changed in parser release `1.0.179` (schema `19` → `20`).** `{"expr": <expression-shape>, "dist": []}` when there is no `dist` clause; otherwise `dist` is the `dist_list`, the list of its items. **Since `1.0.256` (schema 35)**; through `1.0.255` it was the four-element array `[[trivia,"dist"], {kind:"lbrace"}, <dist_list>, {kind:"rbrace"}]`. Before `1.0.179` it was a two-element array and the item list was mis-parsed; see [The `dist` Constraint Operator](#the-dist-constraint-operator). |
| `attribute_instance` | `-> [$2, $3::2*]` | Flat array `[<attr_spec shape>, <attr_spec shape>, ...]`. Drops the `attr_open` (`(*`) and `attr_close` (`*)`) delimiters and the comma separators between attr_specs. Slice 58 audit replaced the prior `{first, rest}` shape with the flat extraction-spread form per `grammars/return_annotation.ebnf` line 158's self-application. |
| `module_declaration_sv_2017` (5 branches) | per-branch typed shapes, see contract section "Release 1.0.6 / Contract 1.0.6 Highlights" for the full annotation source | Typed object with `kind` discriminator: `"ansi"` / `"nonansi"` / `"wildcard"` / `"extern_nonansi"` / `"extern_ansi"`. Single-form branches expose `header / timeunits / items / end_label`. The wildcard branch additionally exposes `attributes / keyword / lifetime / name`. Extern branches expose only `header`. |
| `module_declaration_sv_2023` (5 branches) | per-branch typed shapes (same kind set as sv_2017) | Identical kind discriminator and field names as sv_2017. Wildcard branch's positional indices shift due to `dot star` (2 tokens) vs `dot_star` (1 token); user-visible AST is identical to sv_2017. |
| `module_keyword` (2 branches) | `-> {kind: "module"}` / `-> {kind: "macromodule"}` | Typed object with `kind` discriminator. Drops the keyword token (redundant with `kind`). When referenced by parent rules (e.g. module_ansi_header.keyword), the typed shape propagates automatically. |
| `lifetime` (2 branches) | `-> {kind: "static"}` / `-> {kind: "automatic"}` | Typed object. When `(lifetime)?` is matched, consumers see `{kind: "static"}` / `{kind: "automatic"}`. When un-matched, `[]` (existing convention). |
| `module_ansi_header` | `-> {attributes, keyword, lifetime, name, imports, parameters, ports}` | 7 named fields. `keyword:` is itself typed (per `module_keyword`); `lifetime:` is itself typed when matched (per `lifetime`); `attributes`/`imports`/`parameters`/`ports` are quantified or optional (consumer handles `[]` for empty). `name:` carries raw `module_identifier` envelope. |
| `module_nonansi_header` | `-> {attributes, keyword, lifetime, name, imports, parameters, ports}` | Same field names as module_ansi_header. Only `ports:` source rule differs (`list_of_ports` vs `(list_of_port_declarations)?`); the typed shape is identical for consumers. |
| `ansi_port_header` — **retired in `1.0.256`** (`SV-AST-SHAPE-FIDELITY.18`; row kept as history) | — | **Since `1.0.256` (schema 35)** the header of a declared port is `net_port_header` or `variable_port_header` itself, `{direction, port_type}`; the rule that chose between them, and the corruption-site lock of `1.0.152` that it held, are gone (the shape contract locks `net_port_header` now). An interface port's header is `interface_port_header`, in a port of kind `interface`. |
| `ansi_port_declaration` (**schema 35**) | per-alternative typed: `{kind: "declared", header, name, dims, default}` / `{kind: "interface", header, name, dims, default}` / `{kind: "inherited", name, dims, default}` / `{kind: "named_dot", direction, name, expr}` | **Since `1.0.256` (schema 35)** (`SV-AST-SHAPE-FIDELITY.17`, `.18`; ledger `SV-0154`, `SV-0155`) a port says what is written. `declared`: a header with any of direction, net type or `var`, data type (`input wire [3:0] a`, `output reg q`, `wire x`); `header` is `{direction, port_type}`, `direction` `[]` when none is written, `port_type` `{net_type, var_keyword, data_type}`, each `[]` when not written. `interface`: `ifc`, `ifc.mp`, `interface` or `interface.mp` before the name; `header` is `interface_port_header`. `inherited`: a name alone after another port; it takes direction, kind and type from the port before. `named_dot`: `.name(expression)`, `direction` `[]` or written. `default` is the `= constant_expression` value or `[]`. Whether a port is a net or a variable is not in the tree: it follows from 23.2.2.3, and the contract's section *A port says what is written* gives the rules, held by a test on the standard's own examples `mh0` to `mh22`. Through `1.0.255` the kinds were `net_or_interface` (any header, also an empty one) and `variable` (a bare name), and `output reg q` was a `net_or_interface`. **⚠️ Schema 6 → 7 (1.0.152, ledger `SV-0014`):** at releases `1.0.0`–`1.0.151` `header:` bound an inline alternation directly and emitted three `<invalid_sequence_access>` sentinels; see [Schema Versioning](schema-versioning.md). |
| `forward_type_keyword` | `-> $1` (un-annotated named rule; `kw_enum \| kw_struct \| kw_union`) | **Since 1.0.153 (SV-0015, `SV-AST-SHAPE-FIDELITY.2.1`).** Passthrough of whichever forward-typedef keyword matched: its text, `"enum"`, `"struct"` or `"union"` (since `1.0.256`; through `1.0.255` the raw fused-token `[trivia, "enum"]` sequence). This named rule was introduced to fix an AST-shape corruption — see `type_declaration`. |
| `type_declaration_sv_2017` / `_sv_2023` (branch 6, `forward`) | `-> {kind: "forward", keyword: $2, name: $3}` | A forward typedef (`typedef enum e_t;` / `struct` / `union`, or the keyword-less `typedef e_t;`). `keyword:` is the keyword, `"enum"`, `"struct"`, `"union"` or `"interface class"`, or `[]` (bare form; through `1.0.255` the pair `[trivia, "enum"]`); `name:` is the `declared_type_identifier` `{body:…}`. **⚠️ Schema 7 → 8 (1.0.153, ledger `SV-0015`):** at releases `1.0.0`–`1.0.152` `keyword:` bound an inline alternation directly, corrupting the AST — a forward typedef with a keyword emitted **3–4 `<invalid_sequence_access>` sentinels** in its `keyword` sub-shape (branch-1's `class_alias` annotation mis-recursed onto the `keyword` slot). `1.0.153` lifts the alternation into the named `forward_type_keyword` rule; `keyword:` is now clean. See [Schema Versioning](schema-versioning.md). |
| `base_class_type_head` | `-> $1` (un-annotated named rule; `scoped_base_class_type_identifier \| known_unscoped_base_class_type_identifier \| known_unscoped_base_class_type_parameter_identifier`) | **Since 1.0.154 (SV-0016, `SV-AST-SHAPE-FIDELITY.2.2`).** Passthrough of whichever base-class-head form matched: `scoped_base_class_type_identifier` `{scope, name}` (package-scoped base, `pkg::B`) or a bare `class_identifier` `{body:…}` (declared class / type-parameter base). This named rule was introduced to fix an AST-shape corruption — see `base_class_type`. |
| `base_class_type` (`extends` base) | `-> {head: $1, params: $2, scope_chain: $3}` | The base class in a `class D extends …;` clause. `head:` is the clean `base_class_type_head` shape (`{scope, name}` for a package-scoped base, `{body:…}` for a bare base); `params:` is the optional `parameter_value_assignment` (`[]` when absent); `scope_chain:` is the optional trailing `::class` chain (`[]` when absent). **⚠️ Schema 8 → 9 (1.0.154, ledger `SV-0016`):** at releases `1.0.0`–`1.0.153` `head:` bound an inline 3-way alternation directly, corrupting the AST — a package-scoped base (`class D extends pkg::B;`, ubiquitous in SV/UVM) emitted **two `<invalid_sequence_access>` sentinels** in its `params`/`scope_chain` sub-shapes (the self-annotated scoped branch's `{scope,name}` re-recursed the rule's own annotation onto the following slots); the declared-bare `extends B;` was clean. `1.0.154` lifts the alternation into the named `base_class_type_head` rule (mirroring the already-correct sibling `class_type`); `params`/`scope_chain` are now the clean `[]`. Consumers reading a base-class extends' `params`/`scope_chain` must adopt the clean `[]` shape. See [Schema Versioning](schema-versioning.md). |
| `interface_class_type_head` | `-> $1` (un-annotated named rule; `scoped_interface_class_type_identifier \| known_unscoped_interface_class_type_identifier`) | **Since 1.0.156 (SV-0018, `SV-AST-SHAPE-FIDELITY.2.5`).** Passthrough of whichever interface-class-type-head form matched: `scoped_interface_class_type_identifier` `{scope, name}` (package-scoped interface class, `pkg::IC`) or a bare `class_identifier` `{body:…}` (declared interface class). This named rule was introduced to fix an AST-shape corruption — see `interface_class_type`. |
| `interface_class_type` (`implements`) | `-> {name: $1, params: $2}` | An interface class named in a `class C implements …;` clause (and `interface class … extends …;`). `name:` is the clean `interface_class_type_head` shape (`{scope, name}` for a package-scoped interface class, `{body:…}` for a bare one); `params:` is the optional `parameter_value_assignment` (`[]` when absent). **⚠️ Schema 10 → 11 (1.0.156, ledger `SV-0018`):** at releases `1.0.0`–`1.0.155` `name:` bound an inline 2-way alternation directly, corrupting the AST — a class implementing a package-scoped interface class (`class C implements pkg::IC;`, common in UVM) emitted **one `<invalid_sequence_access>`** in the inner `name`'s `params` sub-shape (the self-annotated `scoped_interface_class_type_identifier` branch's `{scope,name}` re-recursed the rule's own `{name, params}` annotation onto the branch result). `1.0.156` lifts the alternation into the named `interface_class_type_head` rule (mirroring `base_class_type_head`); `params` is now the clean `[]`. Consumers reading an implemented interface class' `params` must adopt the clean `[]` shape. See [Schema Versioning](schema-versioning.md). |
| `nettype_scope_prefix` | `-> $1` (un-annotated named rule; `class_scope \| non_typedef_package_scope` since `1.0.257`) | **Since 1.0.157 (SV-0019, `SV-AST-SHAPE-FIDELITY.2.6`).** Passthrough of whichever nettype scope prefix matched: `non_typedef_package_scope` `{body:{kind:package,name}}` (`pkg::`) or `class_scope` `{body:…}`. Shared by both nettype rules (both branches). This named rule was introduced to fix an AST-shape corruption — see `net_type_declaration`. Order `class_scope \| non_typedef_package_scope` since `1.0.257`, as in `scoped_type_scope_prefix`, so a tie goes to the class (through `1.0.256` the package arm came first). **Since `1.0.257`** (`SV-AST-SHAPE-FIDELITY.24`, schema 36) `non_typedef_package_scope` gives `{body: {kind: "package", name}}` only for a name the file declares as a package (and `std`, `$unit`), and `{body: {kind: "scope", name}}` for any other name; through `1.0.256` every name read `package`. A class scope here is `{body: <class_scope_type>}` without a `kind` (`SV-AST-SHAPE-FIDELITY.33`, `1.0.258`). ⚠️ Lockstep note: `1.0.243` (`SV-CORPUS-GRAD.31`) put `class_scope_plain` here and this row was not moved with it; since `1.0.246` (`ENGINE-UNIVERSAL-SERVICES.111`) it reads `class_scope` again — with the `.31` wildcard escape as `class_scope`'s ordered last arm — so the row is true again. |
| `net_type_declaration_sv_2017` / `nettype_declaration_sv_2023` (2 branches each; **schema 31**) | data-type form `-> {kind: "data_type", data_type: $3, name: $4, with_clause: $5}` (both editions since `1.0.256`; through `1.0.255` `sv_2017` had no `kind`); ALIAS form `-> {kind: "nettype", scope: $2, base: $3, name: $4}` (both editions) | A user-defined nettype declaration, IEEE 1800-2017 A.2.1.3 / §6.6.7. **Since `1.0.219` (`SV-CORPUS-GRAD.3.45`) the ALIAS form `nettype wTsum nettypeid2;` — another name for an existing nettype — wins its tie in both edition twins, typed on `sv_2017` too, with its base store-gated.** Through `1.0.218` it was SHADOWED: both alternatives succeed on the LRM's own example (a declared nettype is a `type_name` fact, so the data-type form reads `wTsum` as a `known_unscoped_data_type`) and the longest-match tie went to declaration order, so the alias alternative never won and the AST called the base nettype a data type. `1.0.219` breaks the tie in the LRM's favour by a NEGATIVE LOOKAHEAD on the data-type alternative — it refuses a text that reads as an alias head, `[ scope ] <declared nettype> <identifier> ;` — with the ORDER left as shipped, and routes the alias base `net_type_identifier` (a bare `declaration_identifier` through `1.0.218`, one ungated twin per edition) to `checked_nettype_identifier \| wildcard_escape_nettype_identifier` (a declared nettype, or an undeclared name under `import pkg::*` — how `net_declaration` reads a net of a user-defined nettype, SV-PARSE-STRICT.2 / SV-0037). Two spellings were refuted before this one: reordering the UNGATED alternative read `nettype T wT;` (T a typedef) as an alias — the two-sided corpus sweep caught it on one file — and reordering the GATED one broke the certificate's own nettype prelude (the generator renders an unplanned declaration with the first of two equally cheap alternatives, so the prelude became an alias with an undeclared base and the union certificate read `UNKNOWN=2`). The alias alternative now wins exactly the alias declarations. ⚠️ One NARROWING: `nettype undeclared_t x;` with no wildcard import in scope — accepted through `1.0.218` down the ungated alias alternative, LRM-illegal (the base must be an existing nettype) — now REJECTS on both SV profiles; the corpus census read 0 accepting files down that alternative, and the pin `invalid_nettype_alias_undeclared_base.sv` holds it. `scope` is `[]` or the `nettype_scope_prefix` node, `base` the existing nettype's identifier node, `name` the new one. The data-type form was byte-identical across that release (`kind` absent on `sv_2017` until `1.0.256`). See [Typed Partial Alternatives](#typed-partial-alternatives-schema-31). The optional `with`-clause resolution-function reference may be package/class-scoped (`with pkg::f`); its scope element is the clean `nettype_scope_prefix` shape. **⚠️ Schema 11 → 12 (1.0.157, ledger `SV-0019`):** at releases `1.0.0`–`1.0.156` the double-nested `with`-clause `( non_typedef_package_scope \| class_scope )?` corrupted the AST — `nettype logic n with pkg::f;` emitted **three `<invalid_sequence_access>`** in the `with_clause` inner scope element (the `data_type`/`name`/`with_clause` slots) when the self-annotated `non_typedef_package_scope` branch won. `1.0.157` lifts the alternation into the shared named `nettype_scope_prefix` rule; the `with_clause` inner scope is now clean. The scoped-base `nettype pkg::base nt;` (br1) form was already clean. See [Schema Versioning](schema-versioning.md). |
| `block_data_type` (18 branches — **17 since `1.0.245`**; schema 32) | branch 1 `-> {kind: "integer_vector", base: $1, signing: $2, dims: $3}` (**since `1.0.220`, `SV-CORPUS-GRAD.3.46` — `data_type`'s own template; through `1.0.219` the field set alone, no `kind`**); branches 2 / 4 / 5 / 8 `data_type`'s own templates `{kind: "integer_atom", base, signing}` / `{kind: "struct_union", header, packed_signing, members: [$4, $5*], dims}` (`members` a list (**since `1.0.257`**, `SV-AST-SHAPE-FIDELITY.25`; through `1.0.256` a `{first, rest}` pair)) / `{kind: "enum", base_type, names, dims}` / `{kind: "virtual_interface", interface_keyword, name, params, modport}`; the thirteen single-reference branches pass their child through — **since `1.0.242` (`SV-CORPUS-GRAD.30`) the LAST, `wildcard_escape_block_class_type`, is the parameterized-class wildcard escape at the block site: an unresolved class name with a parameter list under an open `import pkg::*` renders `known_unscoped_block_class_type`'s exact `{head, params, scope_chain}` (the head the bare `class_identifier` node), so an escaped block local and a declared one are byte-identical nodes; a declared class keeps the known arm (the escape ties it and loses by declaration order); a name the unit declares as a typedef is excluded** | The data type of a block-scoped variable declaration (`block_data_declaration`'s `{kind: "block_data", body}`), the block split of `data_type` (IEEE 1800-2017 A.2.2.1; A.2.8). **Since `1.0.219` (`SV-CORPUS-GRAD.3.45`) the four multi-element branches carry `data_type`'s own kinds, and since `1.0.220` (`SV-CORPUS-GRAD.3.46`, schema 32) the integer-vector branch does too** — every branch a consumer can meet on the `block_data` body now carries a `kind` or is a passed-through child, so the body is discriminated by `kind` exactly as `data_type` is. The vector form was the most common block declaration in the corpus without one: 712 nodes in 259 accepting files per SV lane, 130 in 73 on the 1364-2005 lane, every one moved by `1.0.220` and nothing else. ⛔ **Removed in `1.0.245` (`SV-CORPUS-GRAD.32`, schema 34 unchanged):** the permissive twin `provisional_unscoped_block_class_type` (branch 13, gated on `has_fact(type_name)` alone) — kept at the block site "for class-internal scoped types" since 2026-05-30, which a `--trace-rules` reading shows take `scoped_block_type_identifier` (branch 9), and whose only unique admissions were `T #(int) x;` / `T::P x;` on a typedef'd `int`; the corpus liveness census read it committing in 357 files of the `sv_2017` lane, in 72 of them alone, every one a bare typedef'd type that branch 10 wins, so no accepted tree passed through it (measured: every sweep `ast_moved=0`). The node a declared class renders is unchanged — `known_unscoped_block_class_type`'s `{head, params, scope_chain}`. |
| `class_scoped_call_prefix_head` | `-> $1` (un-annotated named rule; `scoped_class_scoped_call_prefix_identifier \| known_unscoped_class_scoped_call_class_identifier \| known_unscoped_class_scoped_call_interface_class_identifier \| known_unscoped_class_scoped_call_type_parameter_identifier`) | **Since 1.0.158 (SV-0020, `SV-AST-SHAPE-FIDELITY.2.7`).** Passthrough of whichever class-scoped-call-prefix head matched: `scoped_class_scoped_call_prefix_identifier` `{scope, name}` (a package-scoped class, `pkg::C`) or a bare class / interface-class / type-parameter identifier `{body:…}`. This named rule was introduced to fix an AST-shape corruption — see `class_scoped_call_prefix`. |
| `class_scoped_call_prefix` (`pkg::C::foo()`; **2 arms, `ordered`, since `1.0.243`**) | `-> {head: $1, params: $2, scope_chain: $4}` (both arms) | The `<pkg>::<class>::` prefix of a class-scoped static method call. **Since `1.0.243` (`SV-CORPUS-GRAD.31`) a LAST arm, tried only where the known arm fails, is the wildcard escape: an unresolved parameterized class under an open `import pkg::*` (`uvm_config_db#(T)::set(…)`) renders the same `{head, params, scope_chain}` object, the head the bare `class_identifier` node, measured byte-identical to a declared class's; the escape consumes the parameter list, so a bare `ident ::` never takes it.** `head:` is the clean `class_scoped_call_prefix_head` shape (`{scope, name}` for a package-scoped class, `{body:…}` for a bare one); `params:` the optional `parameter_value_assignment` (`[]` when absent); `scope_chain:` the further `::class` hops (`[]` when none). **⚠️ Schema 12 → 13 (1.0.158, ledger `SV-0020`):** at releases `1.0.0`–`1.0.157` `head:` bound an inline 4-way alternation directly, corrupting the AST — `pkg::C::foo()` (reachable in statement + assignment-RHS context) emitted **two `<invalid_sequence_access>`** in the `params`/`scope_chain` slots (the self-annotated `scoped_class_scoped_call_prefix_identifier` branch's `{scope,name}` re-recursed the rule's own `{head, params, scope_chain}` annotation onto the branch result). `1.0.158` lifts the alternation into the named `class_scoped_call_prefix_head` rule (mirroring the in-file `class_scope_type_head`); `params`/`scope_chain` are now the clean `[]`. `SV-0013` gated the alt's branches but did not lift it — this completes that rule. Consumers reading a class-scoped call's `params`/`scope_chain` must adopt the clean `[]` shape. See [Schema Versioning](schema-versioning.md). |
| `class_scope_type_head` | `-> $1` (un-annotated named rule; `scoped_class_scope_identifier \| known_unscoped_class_scope_class_identifier \| known_unscoped_class_scope_interface_class_identifier \| known_unscoped_class_scope_type_parameter_identifier`) | **Since 1.0.155 (SV-0017, `SV-AST-SHAPE-FIDELITY.2.3`).** Passthrough of whichever class-scope-head form matched: `scoped_class_scope_identifier` `{scope, name}` (package-scoped, `pkg::B`) or a bare `class_identifier` `{body:…}`. This named rule was introduced to fix an AST-shape corruption — see `class_scope_type`. |
| `class_scope_type` (and, since `1.0.243`, its escape twin `wildcard_escape_class_scope_type`, `class_scope`'s ordered last alternative) | `-> {head: $1, params: $2, scope_chain: $3}` | The scoped class-scope head of a `C::D::E` chain (via `class_scope`). **Since `1.0.243` (`SV-CORPUS-GRAD.31`) `class_scope` is `ordered` with the escape as its LAST alternative, tried only where the known arm fails: a declared class keeps the known arm and its tree (the same span on both arms), an unresolved parameterized class under an open wildcard import takes the escape and renders the identical `{body: {head, params, scope_chain}}` object; the four type-position prefixes (`scoped_type_scope_prefix`, `nettype_scope_prefix`, the two `ps_type_identifier_scope` twins) reference `class_scope_plain` — the first alternative alone — because at a module item's start `ident #( … )` is also an instantiation head.** `head:` is the clean `class_scope_type_head` shape; `params:` / `scope_chain:` are the optional parameter-value-assignment / trailing `::class` chain (`[]` when absent). **⚠️ Schema 9 → 10 (1.0.155, ledger `SV-0017`):** at releases `1.0.0`–`1.0.154` `head:` bound an inline 4-way alternation directly, corrupting the AST — a scoped type reference emitted **`<invalid_sequence_access>`** in `params`/`scope_chain` (when the self-annotated `scoped_class_scope_identifier` branch won). `1.0.155` lifts the alternation into the named `class_scope_type_head` rule (mirroring the in-file `class_type_head`/`base_class_type_head`); `params`/`scope_chain` are now clean. See [Schema Versioning](schema-versioning.md). |
| `scoped_type_scope_prefix` | `-> $1` (un-annotated named rule; `class_scope \| non_typedef_package_scope`) | **Since 1.0.155 (SV-0017, `SV-AST-SHAPE-FIDELITY.2.3`).** Passthrough of whichever scope prefix matched for a scoped type identifier: `class_scope` `{body:…}` (`C::D::`) or `non_typedef_package_scope` (`pkg::`). This named rule was introduced to fix an AST-shape corruption — see `scoped_data_type_identifier`. Since `1.0.246` (`ENGINE-UNIVERSAL-SERVICES.111`) it is the prefix of `scoped_data_type_identifier` and of `dpi_result_data_type`'s scoped arm ONLY, and `class_scope` carries the `.31` wildcard escape (`1.0.243` had put `class_scope_plain` here and this row lagged); the block twin below has its own prefix. **Since `1.0.257`** (`SV-AST-SHAPE-FIDELITY.24`, schema 36) `non_typedef_package_scope` gives `{body: {kind: "package", name}}` only for a name the file declares as a package (and `std`, `$unit`), and `{body: {kind: "scope", name}}` for any other name; through `1.0.256` every name read `package`. A class scope here is `{body: <class_scope_type>}` without a `kind` (`SV-AST-SHAPE-FIDELITY.33`, `1.0.258`). |
| `scoped_block_type_scope_prefix` | `-> $1` (un-annotated named rule; `class_scope_plain \| non_typedef_package_scope`) | **Since 1.0.246 (SV-0131, `ENGINE-UNIVERSAL-SERVICES.111`).** The prefix of `scoped_block_type_identifier` alone: the BLOCK site keeps the escape-free `class_scope_plain`, because `block_data_type`'s own last arm (the `.30` block escape) already renders an unresolved parameterized or scoped class under a wildcard import as `{head, params, scope_chain}`, and a prefix with the escape let the scoped arm (branch 9) win that text first and move the tree (`{scope, type, dims}`) — caught by the release's interpreter A/B. Renders exactly what `scoped_type_scope_prefix` renders for a declared class scope or a package scope. |
| `scoped_data_type_identifier` / `scoped_block_type_identifier` | `-> {scope: $1, type: $2, dims: $3}` | A package/class-scoped type reference (`C::D::E`), in `data_type` (`scoped_data_type`) and `block_data_type` contexts respectively (since `1.0.246` through `scoped_type_scope_prefix` and `scoped_block_type_scope_prefix` respectively). `scope:` is the clean prefix shape; `type:` is the trailing `type_identifier` `{body:…}`; `dims:` is the (possibly empty) packed-dimension list. **⚠️ Schema 9 → 10 (1.0.155, ledger `SV-0017`):** at releases `1.0.0`–`1.0.154` `scope:` bound the inline alt `( class_scope \| non_typedef_package_scope )` directly, corrupting the AST — a scoped type reference emitted **`<invalid_sequence_access>`** in `type`/`dims` (when the self-annotated `class_scope` branch won). `1.0.155` lifts the alternation into the shared named `scoped_type_scope_prefix` rule (one rule fixes both byte-identical rules); `type`/`dims` are now clean. See [Schema Versioning](schema-versioning.md). |
| `simple_identifier` | `-> $2` | Clean JSON string — the matched identifier name (e.g. `"m"`, `"foo"`, `"my_signal"`). Drops the leading `trivia` slot. |
| `escaped_identifier` | `-> $2` | Clean JSON string — the matched escaped identifier (e.g. `"\\foo"`). Drops the leading `trivia` slot. |
| `non_keyword_identifier` (2 branches) | `-> {body: $1}` / `-> {body: $2}` | `{body: <identifier>}`: an escaped identifier, or a simple identifier after the negative lookahead `!reserved_non_keyword_identifier` (whose empty slot is `$1`). (Corrected 2026-12-24: this row said `-> $2`, a bare string, which the grammar has not written since 2026-08-19.) |
| `simple_identifier_no_scope` | `-> $2` | Clean JSON string — variant of simple_identifier with a `(?!...)` negative lookahead in the regex (prevents trailing `::` consumption). Same trivia-drop as simple_identifier. |
| `interface_ansi_header` | `-> {attributes, lifetime, name, imports, parameters, ports}` | 6 named fields (no keyword field — interface only has one keyword). Same field names as module_ansi_header otherwise. `name:` is a clean identifier string (inherited from SV-Slice-8). |
| `interface_nonansi_header` | `-> {attributes, lifetime, name, imports, parameters, ports}` | Same field names as interface_ansi_header. Only `ports:` source rule differs. |
| `interface_declaration_sv_2017` (5 branches) | per-branch typed shapes (full source in contract Highlights) | Typed object with `kind` discriminator: `"ansi"` / `"nonansi"` / `"wildcard"` / `"extern_nonansi"` / `"extern_ansi"`. Same kind labels and field structure as module_declaration_sv_2017. Wildcard branch positions: $1 attributes, $3 name, $8 timeunits, $9 items, $11 end_label. |
| `interface_declaration_sv_2023` (5 branches) | per-branch typed shapes (same kind set as sv_2017) | Identical to sv_2017 except wildcard branch positions shift due to `dot star` (2 tokens) vs `dot_star` (1 token): $9 timeunits, $10 items, $12 end_label. |
| `class_declaration_sv_2017` | `-> {virtual, lifetime, final_specifier: [], name, parameters, extends, implements, items, end_label}` | Single-sequence typed object. `virtual` is `[]` or the keyword. `name` is a clean string (inherited from SV-Slice-8). `extends` and `implements` carry the optional inheritance / interface-implementation clauses. **Since `1.0.256` (schema 35)** `final_specifier` is there, always `[]` (1800-2017 has none), so a class has the same fields in both editions. |
| `class_declaration_sv_2023` | `-> {virtual, final_specifier, lifetime: [], name, parameters, extends, implements, items, end_label}` | Same shape as sv_2017. 1800-2023 has `final_specifier` and no lifetime, so `lifetime` is always `[]` here. Through `1.0.255` each edition had only its own field. |
| `package_declaration` | `-> {attributes, lifetime, name, timeunits, items, end_label}` | Single-sequence typed object. `name` is a clean package_identifier string. ⚠️ Open follow-up: bare-package input `package p; endpackage\n` parse rejected at top-level despite annotation registering correctly — investigation pending. |
| `program_declaration_sv_2017` (5 branches) | per-branch typed shapes (mirror of module/interface 5-form pattern) | Kind labels: `"nonansi"` / `"ansi"` / `"wildcard"` / `"extern_nonansi"` / `"extern_ansi"`. Note: program rule lists nonansi BEFORE ansi (different from module/interface order) — but kind labels still discriminate uniformly across constructs. Wildcard branch positions: $1 attributes, $3 name, $8 timeunits, $9 items, $11 end_label. |
| `program_declaration_sv_2023` (5 branches) | per-branch typed shapes (same kind set as sv_2017) | Wildcard branch positions shift to $9 timeunits, $10 items, $12 end_label (due to `dot star` vs `dot_star`). |
| `program_ansi_header` | `-> {attributes, lifetime, name, imports, parameters, ports}` | Same 6 named fields as `interface_ansi_header`. `name:` is a clean program_identifier string. |
| `program_nonansi_header` | `-> {attributes, lifetime, name, imports, parameters, ports}` | Same field names as program_ansi_header. Only `ports:` source rule differs (`list_of_ports` vs `(list_of_port_declarations)?`). |
| `udp_ansi_declaration` | `-> {attributes, name, ports}` | 3 named fields. Drops kw_primitive, parens, semi. `ports:` is the raw `udp_declaration_port_list` shape (sub-rule typing pending). |
| `udp_nonansi_declaration` | `-> {attributes, name, ports}` | Same field names as udp_ansi_declaration. Only `ports:` source rule differs (`udp_port_list` vs `udp_declaration_port_list`). |
| `udp_declaration_sv_2017` (5 branches) | per-branch typed shapes (full source in contract Highlights) | Kind labels: `"nonansi"` / `"ansi"` / `"extern_nonansi"` / `"extern_ansi"` / `"wildcard"`. The `nonansi` branch's `port_decls` is the list of `udp_port_declaration` nodes in source order (**since `1.0.257`**, `SV-AST-SHAPE-FIDELITY.25`; through `1.0.256` a `{first, rest}` pair). |
| `udp_declaration_sv_2023` (5 branches) | per-branch typed shapes (same kind set as sv_2017) | Identical to sv_2017 except wildcard branch positions shift due to `dot star` (2 tokens) vs `dot_star` (1 token): port_decls $9, body $10, end_label $12. |
| `bind_directive` (2 branches) | per-branch typed shapes | Kind labels: `"scoped"` (with target_scope, optional instances, instantiation) / `"single"` (with target_instance, instantiation). |
| `bind_instantiation` (4 branches) | per-branch `{kind, body}` | Kind labels: `"program"` / `"module"` / `"interface"` / `"checker"` — uniform shape over the 4 instantiation forms. |
| `package_item` (4 branches) | per-branch `{kind, body}` | Kind labels: `"declaration"` (package_or_generate_item_declaration) / `"anonymous_program"` / `"export"` (package_export_declaration) / `"timeunits"` (timeunits_declaration). |
| `bind_target_scope` (2 branches) | per-branch `{kind, name}` | Kind labels: `"module"` / `"interface"`. `name` is a clean identifier string. |
| `bind_target_instance` | `-> {name, bit_select}` | 2-element typed object. `name` is the hierarchical_identifier, `bit_select` is the constant_bit_select. |
| `bind_target_instance_list` | `-> [$1, $2::2*]` | Flat array of `bind_target_instance` shapes. Slice 58 audit replaced `{first, rest}` with extraction-spread. |
| `interface_class_declaration` | `-> {name, parameters, extends, items, end_label}` | Single-sequence shape mirror to class_declaration. |
| `config_declaration` | `-> {name, local_params, design, rules, end_label}` | Single-sequence shape with config-specific fields. |
| `list_of_ports` | `-> [$2, $3::2*]` | Flat array of `port` shapes. Drops `lparen`/`rparen` and the comma separators (slice 58 audit). |
| `list_of_port_declarations` | `-> $5` | The ports of an ANSI list, a flat array of `{attributes, port}`, `port` one `ansi_port_declaration` node; `[]` for `()`. The list opener before them is a zero-width rule that resets the direction a later port inherits (`SV-PARSE-STRICT.10`). Since `1.0.256` a list whose first port is a bare name is no ANSI list (23.2.2.3; `SV-PARSE-STRICT.8`): `module m(x);` is a non-ANSI header. |
| `udp_port_list` | `-> [$1, $3, $4::2*]` | Flat array `[<output_port_identifier>, <input_port_identifier>, <input_port_identifier>, ...]`. Slice 58 audit flattened the prior `{output, inputs: {first, rest}}` into a single positional array; consumers identify the leading element as the output. |
| `udp_declaration_port_list` | `-> {output, inputs: [$3, $4::2*]}` | Slice 58 audit replaced `inputs: {first, rest}` with flat extraction-spread; `output` field is preserved. `inputs` is now a flat array of `udp_input_declaration` shapes. |
| `anonymous_program` | `-> {items}` | Drops kw_program/semi/kw_endprogram; surfaces only the items list. Reachable via package_item.kind = "anonymous_program". |
| `package_export_declaration` (2 branches) | per-branch typed | Kind labels: `"wildcard"` (`export *::*;`, drops content) / `"explicit"` (with `items: [$2, $3::2*]` — flat array of package_import_item per slice 58 audit). |
| `port` (2 branches) | per-branch typed | Kind labels: `"expression"` (positional port — `expr` may be `[]` for empty placeholder) / `"named"` (`.name(expr)` form — `name` is clean identifier string). |
| `port_direction` (4 branches) | per-branch `{kind}` | Kind labels: `"input"` / `"output"` / `"inout"` / `"ref"`. |
| `package_import_declaration` | `-> {items: [$2, $3::2*]}` | Drops kw_import/semi; surfaces import items as a flat array (slice 58 audit). |
| `package_import_item` (2 branches) | per-branch typed | Kind labels: `"explicit"` (`pkg::name` with `package` and `name` as clean identifier strings) / `"wildcard"` (`pkg::*` with only `package`). |
| `udp_body` (2 branches) | per-branch `{kind, body}` | Kind labels: `"combinational"` / `"sequential"`. |
| `udp_input_declaration` | `-> {attributes, identifiers}` | Drops kw_input. `identifiers` is the flat list of `list_of_udp_port_identifiers`, `[$1, $2::2*]` (corrected 2026-12-24: this row said `{first, rest}`, which the grammar no longer writes). |
| `udp_output_declaration` (2 branches) | per-branch typed | Kind labels: `"wire"` (no `assign` clause) / `"reg"` (with optional default). |
| `combinational_body` | `-> {entries: [$2, $3*]}` (**since `1.0.257`**, `SV-AST-SHAPE-FIDELITY.25`; through `1.0.256` a `{first, rest}` pair) | Drops kw_table/kw_endtable. `entries` is the list of truth-table rows in source order. |
| `sequential_body` | `-> {initial, entries: [$3, $4*]}` (**since `1.0.257`**, `SV-AST-SHAPE-FIDELITY.25`; through `1.0.256` a `{first, rest}` pair) | Preserves optional initial statement. `entries` is the list of table rows in source order. |
| `list_of_udp_port_identifiers` | `-> [$1, $2::2*]` | Flat array of port_identifier strings (slice 58 audit). |
| `combinational_entry` | `-> {inputs, output}` | Single truth-table row for combinational UDP. **Realized as of release `1.0.147` / schema `6` (ledger `SV-0009`); releases `1.0.66`–`1.0.146` emitted the raw `Sequence` envelope here due to a duplicate-`->` return-annotation regression.** |
| `sequential_entry` | `-> {inputs, current_state, next_state}` | Single state-transition row for sequential UDP. **Realized as of release `1.0.147` / schema `6` (ledger `SV-0009`); raw `Sequence` at `1.0.66`–`1.0.146` (same duplicate-`->` regression).** |
| `udp_initial_statement` | `-> {name, init_val}` | Initial value assignment for sequential UDP. |
| `module_item` (2 branches) | per-branch `{kind, body}` | Kind labels: `"port_declaration"` / `"non_port_item"`. |
| `module_or_generate_item` (5 branches) | per-branch `{kind, attributes, body}` | Kind labels: `"parameter_override"` / `"gate_instantiation"` / `"udp_instantiation"` / `"module_instantiation"` / `"module_common_item"`. Each carries leading `attribute_instance*` as `attributes`. |
| `module_or_generate_item_declaration` (5 branches) | per-branch typed | Kind labels: `"package_or_generate"` / `"genvar"` / `"clocking"` / `"default_clocking"` (with `name`) / `"default_disable_iff"` (with `expr`). |
| `non_port_module_item` (8 branches) | per-branch typed | Kind labels: `"generate_region"` / `"module_or_generate"` / `"specify_block"` / `"specparam_declaration"` (with `attributes`) / `"program_declaration"` / `"module_declaration"` / `"interface_declaration"` / `"timeunits_declaration"`. |
| `continuous_assign` (2 branches) | per-branch typed | Kind labels: `"net"` (with `drive_strength`, `delay`, `assignments`) / `"variable"` (with `delay_control`, `assignments`). |
| `interface_item` (2 branches) | per-branch `{kind, body}` | Kind labels: `"port_declaration"` / `"non_port_item"`. Mirrors `module_item`. |
| `interface_or_generate_item` (2 branches) | per-branch `{kind, attributes, body}` | Kind labels: `"module_common_item"` / `"extern_tf_declaration"`. Each carries leading `attribute_instance*` as `attributes`. |
| `non_port_interface_item` (6 branches) | per-branch typed | Kind labels: `"generate_region"` / `"interface_or_generate"` / `"program_declaration"` / `"modport_declaration"` / `"interface_declaration"` / `"timeunits_declaration"`. |
| `program_item` (2 branches) | per-branch `{kind, body}` | Kind labels: `"port_declaration"` / `"non_port_item"`. Mirrors `module_item`. |
| `non_port_program_item` (7 branches) | per-branch typed | Kind labels: `"continuous_assign"` (with `attributes`) / `"module_or_generate_item_declaration"` (with `attributes`) / `"initial_construct"` (with `attributes`) / `"final_construct"` (with `attributes`) / `"concurrent_assertion_item"` (with `attributes`) / `"timeunits_declaration"` / `"program_generate_item"`. First 5 preserve leading `attribute_instance*` prefix; last 2 are bare. |
| `module_common_item_sv_2017` (13 branches) | per-branch `{kind, body}` | Kind labels: `"module_or_generate_item_declaration"` / `"interface_instantiation"` / `"program_instantiation"` / `"assertion_item"` / `"bind_directive"` / `"continuous_assign"` / `"net_alias"` / `"initial_construct"` / `"final_construct"` / `"always_construct"` / `"loop_generate_construct"` / `"conditional_generate_construct"` / `"elaboration_system_task"`. Reached from `module_or_generate_item.kind == "module_common_item"` and `interface_or_generate_item.kind == "module_common_item"`. |
| `module_common_item_sv_2023` (13 branches) | per-branch `{kind, body}` | Same kind set as sv_2017 except last branch is `"elaboration_severity_system_task"` (per LRM 2023 expanded system-task family). |
| `module_common_item` | un-annotated (transparent profile-router) | Passes through to the matched profile-typed sub-rule. Same pattern as `module_declaration` / `interface_declaration` wrapper. |
| `package_or_generate_item_declaration_sv_2017` (14 branches) | per-branch `{kind, body}` (or `{kind: "semi"}` for branch 13) | Kind labels: `"local_parameter_declaration"` / `"parameter_declaration"` / `"net_declaration"` / `"dpi_import_export"` / `"data_declaration"` / `"task_declaration"` / `"function_declaration"` / `"checker_declaration"` / `"extern_constraint_declaration"` / `"class_declaration"` / `"class_constructor_declaration"` / `"covergroup_declaration"` / `"assertion_item_declaration"` / `"semi"`. The `local_parameter_declaration` and `parameter_declaration` branches drop trailing `semi` via `body: $1`; `semi` carries no body. Reached from `module_or_generate_item_declaration.kind == "package_or_generate"`. |
| `package_or_generate_item_declaration_sv_2023` (15 branches) | per-branch `{kind, body}` (or `{kind: "semi"}`) | Same as sv_2017 plus `"interface_class_declaration"` between `class_declaration` and `class_constructor_declaration` (per LRM 2023). |
| `package_or_generate_item_declaration` | un-annotated (transparent profile-router) | Same pattern as `module_common_item` wrapper. |
| `generate_region` | `-> {items: $2}` | Typed object with single `items` field carrying the matched `generate_item*` array. Drops `kw_generate` and `kw_endgenerate` keywords. Reached from `non_port_module_item.kind == "generate_region"`. |
| `generate_item` (3 branches) | per-branch `{kind, body}` | Kind labels: `"module_or_generate_item"` / `"interface_or_generate_item"` / `"checker_or_generate_item"`. Discriminates which form of generate-item was matched (module vs interface vs checker context). |
| `generate_block` (3 branches) | per-branch typed | Kind labels: `"anonymous"` (`{label, items, end_label}` for `begin ... end` form), `"labeled"` (`{name, label, items, end_label}` for `name : begin ... end` form), `"generate_item"` (`{body}` for bare-generate_item passthrough — no `begin`/`end` wrapping). `label` is the name after `begin :`, `end_label` the one after `end :`, each `{body}` or `[]` (through `1.0.255` the group with its colon). |
| `loop_generate_construct` | `-> {init: $3, condition: $5, step: $7, block: $9}` | Single-sequence typed. Drops `kw_for`, `lparen`, `rparen`, and the two semicolons. Reached from `module_common_item.kind == "loop_generate_construct"`. |
| `conditional_generate_construct` (2 branches) | per-branch `{kind, body}` | Kind labels: `"if"` / `"case"`. Reached from `module_common_item.kind == "conditional_generate_construct"`. |
| `if_generate_construct` | `-> {condition: $3, then_block: $5, else_clause: $6}` | Single-sequence typed. `condition` is the matched constant_expression. `then_block` is the matched generate_block. `else_clause` is `[]` when no else is present, or `[<if_generate_else_clause shape>]` when one is matched. Drops `kw_if`, `lparen`, `rparen`. Reached from `conditional_generate_construct.kind == "if"`. |
| `if_generate_else_clause` (NEW; 2 branches) | per-branch `{kind, body}` | Kind labels: `"elseif"` (body is itself an if_generate_construct — supports `else if` chains) / `"else_block"` (body is a generate_block — terminal else). Helper rule extracted from inline `( kw_else if_generate_construct \| kw_else generate_block )?` to dodge task #38. |
| `case_generate_construct` | `-> {expr: $3, items: [$5, $6*]}` (**since `1.0.257`**, `SV-AST-SHAPE-FIDELITY.25`; through `1.0.256` a `{first, rest}` pair) | Single-sequence typed. `expr` is the case-discriminant constant_expression. `items` is the list of `case_generate_item` nodes in source order. Drops `kw_case`, `lparen`, `rparen`, `kw_endcase`. |
| `case_generate_item` (2 branches) | per-branch typed | Kind labels: `"expr_list"` (`{exprs: [$1, $2::2*], block}` — flat array of constant_expression labels per slice 58 audit) / `"default"` (`{block}` — drops `kw_default` and the optional `( colon )?` separator). |
| `assertion_item` (2 branches) | per-branch `{kind, body}` | Kind labels: `"concurrent"` / `"deferred_immediate"`. Reached from `module_common_item.kind == "assertion_item"`. |
| `assertion_item_declaration` (3 branches) | per-branch `{kind, body}` | Kind labels: `"property"` / `"sequence"` / `"let"`. Reached from `package_or_generate_item_declaration.kind == "assertion_item_declaration"`. |
| `concurrent_assertion_item` (2 branches) | per-branch typed | Kind labels: `"statement"` (`{label, body}` — `label` is the `block_identifier` (`{body}`) per LRM A.6.10, `[]` when no label; through `1.0.255` the group with its colon) / `"checker_instantiation"` (`{body}`). |
| `genvar_initialization` | `-> {genvar_keyword: $1, name: $2, value: $4}` | Single-sequence typed. `genvar_keyword` is `[]` when re-using a pre-declared genvar, `[<kw_genvar token>]` when declare-and-init form. Drops `assign`. Reached from `loop_generate_construct.init`. |
| `genvar_iteration` (3 branches) | per-branch typed | Kind labels: `"assign"` (`{name, op, value}` — op is the typed `assignment_operator`), `"prefix_inc_dec"` (`{op, name}`), `"postfix_inc_dec"` (`{name, op}`). Reached from `loop_generate_construct.step`. |
| `assignment_operator` (13 branches) | per-branch `{kind}` (no body) | Kind labels: `"assign"` / `"plus_assign"` / `"minus_assign"` / `"star_assign"` / `"slash_assign"` / `"percent_assign"` / `"and_assign"` / `"or_assign"` / `"xor_assign"` / `"shift_left_assign"` / `"shift_right_assign"` / `"arithmetic_shift_left_assign"` / `"arithmetic_shift_right_assign"`. Each branch matches a single keyword token; the bare `{kind}` shape is sufficient for operator-by-name dispatch. |
| `inc_or_dec_operator` (2 branches) | per-branch `{kind}` (no body) | Kind labels: `"plus_plus"` / `"minus_minus"`. Same bare-`{kind}` pattern as `assignment_operator`. |
| `data_declaration_sv_2017` (4 branches) | per-branch typed | Kind labels: `"variable_decl"` (`{const_keyword, var_keyword, lifetime, data_type, assignments}` — most common form) / `"type"` (`{body}`) / `"package_import"` (`{body}`) / `"nettype"` (`{body}`; `"net_type"` through `1.0.255`, the name 2023 used already). Reached from `package_or_generate_item_declaration.kind == "data_declaration"` (sv_2017 profile). |
| `data_declaration_sv_2023` (4 branches) | per-branch typed | Same first 3 kinds as sv_2017; 4th kind is `"nettype"` (LRM 2023 renamed `net_type` → `nettype`). Profile-agnostic walks should accept both `"net_type"` and `"nettype"`. |
| `function_declaration_sv_2017` | `-> {dynamic_override: [], lifetime: $2, body: $3}` | Single-sequence typed. Drops `kw_function`. `lifetime` is `[]` or typed `lifetime` shape. `body` is the typed `function_body_declaration`. **Since `1.0.256` (schema 35)** `dynamic_override` is there, always `[]`, as in the `sv_2023` twin. |
| `function_declaration_sv_2023` | `-> {dynamic_override: $2, lifetime: $3, body: $4}` | Same as sv_2017 plus LRM 2023's `( dynamic_override_specifiers )?` slot. `dynamic_override` is `[]` when absent. |
| `function_body_declaration` (4 branches; **schema 30**) | per-branch typed — `{return_type: $1, name: $2, items: $4, statements: $5, end_label: $7}` / `{return_type: $1, name: $2, ports: $4, items: $7, statements: $8, end_label: $10}` / `{return_type: $1, scope: $2, name: $3, items: $5, statements: $6, end_label: $8}` / `{return_type: $1, scope: $2, name: $3, ports: $5, items: $8, statements: $9, end_label: $11}` | **Every alternative is typed since parser release `1.0.218` (`SV-CORPUS-GRAD.3.44`).** IEEE 1800-2017 A.2.6 gives the production two forms — the NON-ported `[ interface_identifier . \| class_scope ] function_identifier ;` with `tf_item_declaration` items, and the PORTED `… function_identifier ( [ tf_port_list ] ) ;` with `block_item_declaration` items — each with an optional out-of-block prefix, hence four branches. No `kind`: a consumer discriminates the LRM form by KEY PRESENCE — `ports` is present exactly on the ported branches (2, 4; `ports: []` for `f()` since `1.0.257`: A.2.6 writes `( [ tf_port_list ] )`, so `f()` has no port, ledger `SV-0157`; through `1.0.256` one port item with nothing in it, `[{attributes: [], direction: [], var_keyword: [], data_type: {kind: "implicit", …}, port_spec: []}]`), `scope` exactly on the out-of-block branches (3, 4; the `out_of_block_tf_scope` node — `{kind: "interface", name}` since `1.0.256`, the pair `[<interface_identifier>, {kind: "dot"}]` through `1.0.255`, or the `class_scope` node). `items` holds `tf_item_declaration` nodes (`{kind: "block_item" \| "tf_port", body}`) on the non-ported branches and BARE `block_item_declaration` nodes on the ported ones, exactly as the standard's two productions read; `return_type` is the matched `function_data_type_or_implicit`; `name` a clean identifier node; `end_label` `[]` or the identifier after `endfunction :` (since `1.0.256`; the `[{kind: "colon"}, <identifier>]` pair through `1.0.255`). Drops `semi`, `lparen` / `rparen`, `kw_endfunction`. ⚠️ Through `1.0.217` branches 2–4 arrived as the RAW `Sequence` envelope (a positional array of 10 / 8 / 11 elements) — measured over the corpus at 2 211 of 3 411 bodies, the ported form being the most common function in any corpus; branch 1 is BYTE-IDENTICAL across the release. See [Typed Function and Task Bodies](#typed-function-and-task-bodies-schema-30). |
| `task_declaration_sv_2017` | `-> {dynamic_override: [], lifetime: $2, body: $3}` | Parallel to `function_declaration_sv_2017`. |
| `task_declaration_sv_2023` | `-> {dynamic_override: $2, lifetime: $3, body: $4}` | Parallel to `function_declaration_sv_2023`. |
| `task_body_declaration` (4 branches; **schema 30**) | per-branch typed — `{name: $1, items: $3, statements: $4, end_label: $6}` / `{name: $1, ports: $3, items: $6, statements: $7, end_label: $9}` / `{scope: $1, name: $2, items: $4, statements: $5, end_label: $7}` / `{scope: $1, name: $2, ports: $4, items: $7, statements: $8, end_label: $10}` | The task twin of `function_body_declaration` (IEEE 1800-2017 A.2.7), every alternative typed since `1.0.218`; no `return_type` — a task is void by definition. `ports` present exactly on the ported branches, `scope` exactly on the out-of-block ones; `items` typed vs bare as above. ⚠️ Through `1.0.217` branches 2–4 were the RAW envelope (9 / 7 / 10 elements). The corpus writes no body of branch 3 (an out-of-block, non-ported task) on any lane — its shape is held by the pin `control_tf_body_task_out_of_block_class.sv` and the AST-shape contract sample `task_body_out_of_block_interface`. |
| `net_declaration_sv_2017` (3 branches) | per-branch typed | Kind labels: `"wire"` (`{net_type, strength, vector_scalar, data_type, delay, assignments}` — `strength` and `vector_scalar` are typed via helper rules `net_strength` / `net_vector_scalar`) / `"alias"` (`{nettype_id, delay_control, assignments}`; `net_type_id` through `1.0.255`) / `"interconnect"` (`{data_type, delay, name, dims, second}`). |
| `net_declaration_sv_2023` (3 branches) | per-branch typed | Same 3 kinds as sv_2017; since `1.0.256` the alias branch has `nettype_id` in both editions. |
| `net_strength` (NEW; 2 branches) | per-branch `{kind, body}` | Kind labels: `"drive"` (body is the matched drive_strength shape) / `"charge"` (body is the matched charge_strength shape). Helper rule extracted from inline `( drive_strength \| charge_strength )?` to dodge task #38. |
| `net_vector_scalar` (NEW; 2 branches) | per-branch `{kind}` (no body) | Kind labels: `"vectored"` / `"scalared"`. Helper rule extracted from inline `( kw_vectored \| kw_scalared )?` to dodge task #38. Bare `{kind}` shape — each branch matches a single keyword token. |
| `class_item_sv_2017` (8 branches) | per-branch typed | Kind labels: `"property"` / `"method"` / `"constraint"` / `"class"` / `"covergroup"` (first 5 with `attribute_instance*` prefix as `attributes`) / `"local_parameter"` / `"parameter"` (drop trailing `semi` via `body: $1`) / `"semi"` (bare, no body). Reached from `class_declaration_sv_2017.items[]`. |
| `class_item_sv_2023` (9 branches) | per-branch typed | Same 8 kinds as sv_2017 plus `"interface_class"` (with `attribute_instance*` prefix) — LRM 2023 allows nested interface-class declarations. |
| `class_item_qualifier` (3 branches) | per-branch `{kind}` (bare) | Kind labels: `"static"` / `"protected"` / `"local"`. Same bare-`{kind}` pattern as `assignment_operator` / `inc_or_dec_operator`. |
| `class_constraint` (2 branches) | per-branch `{kind, body}` | Kind labels: `"prototype"` / `"declaration"`. Reached from `class_item.kind == "constraint"`. |
| `class_property` (2 branches) | per-branch typed | Kind labels: `"decl"` (`{qualifiers, body}` — standard form `property_qualifier* data_declaration`; body is the typed data_declaration shape from SV-Slice-25) / `"const"` (`{qualifiers, data_type, name, init}` — kw_const-prefixed form; `qualifiers` is the typed `class_item_qualifier*` slot, `init` is the expression, or `[]` when no initializer). **Since `1.0.257`** (ledger `SV-0164`, the engine repair `ENGINE-UNIVERSAL-SERVICES.189`) `init` is what is written: `const local int X = 5;` gives the expression `5`, and `= new(…)` gives `{kind: "constructor", args, scope}`. Through `1.0.256` `init` was wrong whenever it was written: `{kind: "const", qualifiers: "<invalid_sequence_access>", …}`, and `{kind: "decl", …}` for `= new(…)`, the rule's own templates applied to the initializer. |
| `class_method` (6 branches) | per-branch typed | Kind labels: `"task"` / `"function"` (`{qualifiers, body}` — body is typed task_declaration / function_declaration from SV-Slice-25) / `"pure_virtual"` (`{qualifiers, prototype}` — prototype-only, no body; `qualifiers` is typed `class_item_qualifier*` slot) / `"extern"` (`{qualifiers, prototype}` — prototype-only, kw_extern-prefixed) / `"constructor"` (`{qualifiers, body}` — class_constructor_declaration with full body) / `"extern_constructor"` (`{qualifiers, prototype}` — extern class new). |
| `method_qualifier` (2 branches) | per-branch typed | Kind labels: `"virtual"` (`{pure}` — `pure` is `[]` for bare virtual, `[<kw_pure>]` for `pure virtual`) / `"class_item_qualifier"` (`{body}` — body is typed class_item_qualifier shape: static/protected/local). Reached from `class_method.qualifiers[]`. |
| `property_qualifier` (2 branches) | per-branch `{kind, body}` | Kind labels: `"random"` (body is typed random_qualifier: rand/randc) / `"class_item_qualifier"` (body is typed class_item_qualifier: static/protected/local). Reached from `class_property.qualifiers[]`. |
| `random_qualifier` (2 branches) | per-branch `{kind}` (bare) | Kind labels: `"rand"` / `"randc"`. Same bare-`{kind}` pattern as `class_item_qualifier`. |
| `concurrent_assertion_statement` (5 branches) | per-branch `{kind, body}` | Kind labels: `"assert_property"` / `"assume_property"` / `"cover_property"` / `"cover_sequence"` / `"restrict_property"`. Reached from `concurrent_assertion_item.kind == "statement"` body. |
| `assert_property_statement` | `-> {spec, action}` | Drops `kw_assert`, `kw_property`, parens. `spec` is the property_spec; `action` is the action_block (assert can branch on pass/fail). |
| `assume_property_statement` | `-> {spec, action}` | Parallel to assert. |
| `cover_property_statement` | `-> {spec, statement}` | Cover uses `statement_or_null` instead of action_block (no pass/fail branching). |
| `cover_sequence_statement` | `-> {clocking, disable_iff, sequence, statement}` | Different from cover_property: covers a sequence_expr with optional clocking_event prefix and optional `disable iff (...)` clause. |
| `sequence_expr` (+ 11 `seq_*` cascade rules) | `sequence_expr := seq_or_expr -> $1`; operator layers `-> {kind, lhs, rest}`; `seq_unary` branches `-> {kind: "expression"/"instance"/"paren"/"first_match"/"clocking", …}`; `seq_delay_expr` `-> {kind: "delay_head"/"delay_binary", …}`; `seq_throughout_expr` `-> {kind: "throughout", condition, body}` | **Since 1.0.148 (SV-0010, `H.12.5.8.3.1.1`)** `sequence_expr` is an IEEE 1800 §16 (Table 16-3) **precedence cascade**, replacing the flat directly-left-recursive form that could not parse the infix operators. Loosest→tightest `or > and > intersect > within > throughout > ## > unary`: each operator layer (`seq_or_expr`/`seq_and_expr`/`seq_intersect_expr`/`seq_within_expr`) is `inner inner_tail inner_tail*` emitting `{kind:"or"/"and"/"intersect"/"within", lhs, rest:[first_tail, …more_tails]}`, or its sole-element passthrough `-> $1`; `seq_throughout_expr` is right-assoc `expression_or_dist throughout seq_throughout_expr -> {kind:"throughout", condition, body}`; `seq_delay_expr` carries the `##` cycle-delay forms (`delay_head`/`delay_binary`); `seq_unary` carries the leaf forms (`expression`/`instance`/`paren`/`first_match`/`clocking`). **Carrier compatibility:** a single-operand sequence (`a [*2]`, `first_match(a)`, `x throughout a`) is byte-identical to pre-1.0.148 because each cascade level unwraps via `-> $1`; only the previously-REJECTED infix forms gain the new `{kind, lhs, rest}` shapes (schema stays 6 — strictly-more-permissive). |
| `property_expr` (dispatch + 5 `prop_*` cascade rules per profile) | `property_expr := property_expr_sv_2017 -> $1 \| property_expr_sv_2023 -> $1` (since `1.0.256`; through `1.0.255` `{kind:"sv_2017"/"sv_2023", body}`); each profile `property_expr_sv_<p> := prop_until_sv_<p> -> $1` over `prop_until > prop_iff > prop_or > prop_and > prop_primary`; infix layers `-> {kind:"until"/"s_until"/"until_with"/"s_until_with"/"iff"/"or"/"and", lhs, rhs}`; `prop_primary` branches the unary/base kinds (`sequence`/`strong`/`weak`/`paren`/`not`/`nexttime*`/`always*`/`eventually*`/`accept_on`-family/`if`/`case`/`imp_minus`/`imp_assign`/`sequence_or_assign`/`instance`/`clocking`) | **Since 1.0.149 (SV-0011, `H.12.5.8.3.2`)** the per-profile `property_expr_sv_2017`/`property_expr_sv_2023` are an IEEE 1800 §16 (Table 16-3) **binary-infix precedence cascade** (the property-layer dual of the 1.0.148 sequence cascade), replacing the flat directly-left-recursive form that could not parse the property infix operators `until`/`s_until`/`until_with`/`s_until_with`/`iff` (and `or`/`and` over property operands). Loosest→tightest `until-family > iff > or > and > primary`, all right-associative inline `head op self` (so e.g. `a until b iff c` → `until(a, iff(b,c))`; `a and b or c` → `or(and(a,b), c)`). **Carrier compatibility:** every previously-VALID property parse is byte-identical — each cascade level unwraps via `-> $1`, the nested `{kind:"sv_2017"/"sv_2023"}` dispatch wrapper was preserved then (`prop_primary` bodies still reference `property_expr`; the wrapper is gone since `1.0.256`), and `prop_primary` is byte-identical; the newly-parsing infix forms reuse the EXISTING `{kind, lhs, rhs}` carriers (schema stays 6 — strictly-more-permissive, no carrier change). **Documented limitation:** the tight prefix ops `not`/`nexttime`/`s_nexttime` (level 6) keep pre-fix dispatch-body precedence, so `not a until b` → `not (a until b)` (unchanged from pre-fix). |
| `restrict_property_statement` | `-> {spec}` | No action — restrict prunes formal traces but doesn't branch on outcome. |
| `expect_property_statement` | `-> {spec, action}` | Same shape as assert. |
| `constraint_block` | `-> {items: $2}` | Drops braces. `items` is the constraint_block_item* iteration. |
| `constraint_block_item` (2 branches) | per-branch typed | Kind labels: `"solve_before"` (`{before, after}` — drops kw_solve / kw_before / semi) / `"expression"` (`{body}` — wraps a constraint_expression). |
| `constraint_declaration_sv_2017` | `-> {dynamic_override: [], static_keyword, name, block}` | `static_keyword` is `"static"` or `[]` (through `1.0.255` `[<kw_static>]`). `dynamic_override` is always `[]`, as 1800-2017 has none. |
| `constraint_declaration_sv_2023` | `-> {static_keyword, dynamic_override, name, block}` | Adds `dynamic_override` slot per LRM 2023, parallel to function/task. |
| `constraint_expression` (6 branches) | per-branch typed | Kind labels: `"implies"` (`{condition, body}` — `expression -> constraint_set`) / `"expression"` (`{soft, expr}` — `soft` is `"soft"` or `[]`) / `"uniqueness"` (`{body}`) / `"if"` (`{condition, then_body, else_clause}` — `else_clause` is the constraint set after `else`, or `[]`) / `"foreach"` (`{array, loop_vars, body}`) / `"disable_soft"` (`{target}`). **Since `1.0.256` (schema 35)** (`SV-AST-SHAPE-FIDELITY.12`, ledger `SV-0151`) the implication is tried first, with a condition that ends at the first `->` or `<->`: `mode == little -> len < 10;`, the standard's example in 18.5.6, is `implies`. Through `1.0.255` it was `expression`, with `->` read as the operator `implies` inside it; only the braced form `a -> { b; }` was `implies`. A condition that needs `->` or `<->` itself stands in parentheses. |
| `constraint_prototype_sv_2017` | `-> {qualifier, static_keyword, dynamic_override: [], name}` | `qualifier` is the optional `( constraint_prototype_qualifier )?` (typed). `dynamic_override` is always `[]` (since `1.0.256`, as in the `sv_2023` twin). |
| `constraint_prototype_sv_2023` | `-> {qualifier, static_keyword, dynamic_override, name}` | Same as sv_2017 plus dynamic_override. |
| `constraint_prototype_qualifier` (2 branches) | per-branch `{kind}` (bare) | Kind labels: `"extern"` / `"pure"`. |
| `constraint_set` (2 branches) | per-branch typed | Kind labels: `"single"` (`{body}` — wraps a single constraint_expression) / `"block"` (`{exprs}` — brace-delimited list of constraint_expressions). |
| `deferred_immediate_assertion_item` | `-> {label, body}` | `label` is the `block_identifier` (`{body}`) per LRM A.6.10, or `[]` (parallel to concurrent_assertion_item.label from SV-Slice-24). |
| `deferred_immediate_assertion_statement` (3 branches) | per-branch `{kind, body}` | Kind labels: `"assert"` / `"assume"` / `"cover"`. |
| `deferred_immediate_assert_statement` (2 branches) | per-branch typed | Kind labels: `"zero_delay"` (`{expression, action}` — `assert #0 (expr) action_block`; LRM 1800-2017 §16.3.1 Re-NBA evaluation) / `"final"` (`{expression, action}` — `assert final (expr) action_block`; end-of-simulation evaluation). |
| `deferred_immediate_assume_statement` (2 branches) | per-branch typed | Same 2 kinds and shape as deferred_immediate_assert_statement (with `kw_assume` instead of `kw_assert`). |
| `deferred_immediate_cover_statement` (2 branches) | per-branch typed | Kind labels: `"zero_delay"` / `"final"` (parallel to assert/assume). Uses `statement` (statement_or_null) instead of `action` since cover has no pass/fail branching. |
| `action_block` (2 branches) | per-branch typed | Kind labels: `"always"` (`{body}` — runs unconditionally; LRM A.6.3 single statement_or_null form) / `"with_else"` (`{pass, fail}` — `[statement] else statement_or_null` form; `pass` is `[]` if pass-statement omitted, like `assert (x) else $error(...)`). |
| `statement` | `-> {label: $1::1, attributes: $2, body: $3}` | `label` is the `block_identifier` (`{body}`), or `[]`; the group is `( block_identifier colon !colon )?`, whose `!colon` lookahead distinguishes a block label from `::` package-scope-resolution. `body` is a typed `statement_item`. |
| `statement_or_null` (2 branches) | per-branch typed | Kind labels: `"statement"` (`{body}`) / `"null"` (`{attributes}` — bare `;` with optional preceding `attribute_instance*`). |
| `function_statement_or_null` (2 branches) | per-branch typed | Same shape as statement_or_null but for function bodies. |
| `tf_item_declaration` (2 branches) | per-branch `{kind, body}` | Kind labels: `"block_item"` / `"tf_port"`. Reached from `function_body_declaration.items[]` and `task_body_declaration.items[]`. |
| `statement_item_sv_2017` (20 branches) | per-branch `{kind, body}` | Kind labels: `"blocking_assignment"` / `"nonblocking_assignment"` / `"procedural_continuous_assignment"` (each drops trailing `semi`) / `"case"` / `"conditional"` / `"blocking_assignment"` again for `x++;`, with `body: {kind: "inc_or_dec", body}` (since `1.0.256`, as 2023 reads it; `"inc_or_dec_expression"` through `1.0.255`) / `"subroutine_call"` / `"disable"` / `"event_trigger"` / `"loop"` / `"jump"` / `"par_block"` / `"procedural_timing_control"` / `"seq_block"` / `"wait"` / `"procedural_assertion"` / `"clocking_drive"` (drops `semi`) / `"randsequence"` / `"randcase"` / `"expect_property"`. Reached from `statement.body`. |
| `statement_item_sv_2023` (19 branches) | per-branch `{kind, body}` | Same 19 kinds as sv_2017 except `"inc_or_dec_expression"` is removed — LRM 2023 subsumes the semantics into `blocking_assignment` with `++`/`--` operators. |
| `block_item_declaration` (4 branches) | per-branch `{kind, attributes, body}` | Kind labels: `"block_data"` / `"local_parameter"` / `"parameter"` / `"let"`. Each preserves leading `attribute_instance*` prefix. Reached from `tf_item_declaration.kind == "block_item"`. |
| `disable_statement` (3 branches) | per-branch typed | Kind labels: `"task"` (`{target}`) / `"block"` (`{target}`) / `"fork"` (bare). Reached from `statement_item.kind == "disable"`. |
| `jump_statement` (3 branches) | per-branch typed | Kind labels: `"return"` (`{value}` — value is `[]` for bare `return;` or `[<expr>]` for `return expr;`) / `"break"` (bare) / `"continue"` (bare). |
| `wait_statement` (3 branches) | per-branch typed | Kind labels: `"wait"` (`{condition, body}`) / `"wait_fork"` (bare) / `"wait_order"` (`{events: [$3, $4::2*], action}` — wait order(e1, e2, ..., eN) action_block; flat array of hierarchical_identifier values per slice 58 audit). |
| `event_trigger` (3 branches) | `-> $1` each | Passes the active profile's event-trigger node through (since `1.0.256`; through `1.0.255` `{kind: "sv_2017" \| "sv_2023" \| "verilog_2005", body}`). |
| `event_trigger_sv_2017` (2 branches) | per-branch typed | Kind labels (IEEE 1800-2017 §15.5 / A.6.5): `"blocking"` (`{name, select}` — `-> name;`, the blocking named-event trigger) / `"non_blocking"` (`{control, name, select}` — `->> [delay_or_event_control] name;`, the nonblocking trigger; `control` is `[]` for `->> name;`). `select` is always `{bits: {body: []}}` (1800-2017 has no select there), so the node has the `sv_2023` fields (since `1.0.256`). **SV-0023 / schema 16 corrected the previously SWAPPED labels and added the `->>` token.** |
| `event_trigger_sv_2023` (2 branches) | per-branch typed | Same 2 kinds as sv_2017 plus a trailing `select` field per branch (IEEE 1800-2023 Annex A `nonrange_select` extension) — so `-> e[0];` / `->> e[0];` carry the array index. |
| `event_trigger_verilog_2005` (1 branch) | typed | Kind `"blocking"` (`{name, select}` — IEEE 1364-2005 A.6.5 `-> hei { [ expression ] } ;`; `select` is `{bits}` since `1.0.256`, the `sv_2023` shape, `bits` the `bit_select` array-index chain). No `->>` (SystemVerilog-only). **New at SV-0023 / schema 16** — closes the 1364-2005 event-array-trigger accept-gap. |
| `procedural_timing_control_statement` | `-> {control: $1, body: $2}` | Standard timing-controlled statement form: `<control> statement_or_null`. Reached from `statement_item.kind == "procedural_timing_control"`. |
| `procedural_timing_control` (3 branches) | per-branch `{kind, body}` | Kind labels: `"delay"` (#N delay) / `"event"` (@(...) event) / `"cycle"` (##N cycle delay). |
| `subroutine_call` (5 branches) | per-branch typed | Kind labels: `"class_scoped_tf"` (`{body}`) / `"tf"` (`{body}`) / `"system_tf"` (`{body}` — $display etc.) / `"method"` (`{body}`) / `"randomize"` (`{std_scope, body}` — `std_scope` is `[]` for plain randomize and `"std"` for `std::randomize` (through `1.0.255` the pair `[<kw_std>, ::]`)). |
| `subroutine_call_statement` (2 branches) | per-branch typed | Kind labels: `"call"` (`{body}` — wraps subroutine_call with trailing `;`) / `"void_cast"` (`{body}` — `void'(func_call);` discards return value). |
| `seq_block` | `-> {label, declarations, statements, end_label}` | Drops `kw_begin` / `kw_end`. `label` is optional `( colon block_identifier )?` (e.g., `begin : my_block`). |
| `par_block` | `-> {label, declarations, statements, join, end_label}` | Same as seq_block plus `join` field carrying the typed `join_keyword` (discriminates `join` / `join_any` / `join_none` per SV-Slice-7). |
| `case_statement` (3 branches; **schema 31**) | plain `-> {unique_priority, keyword, expr, items: [$6, $7*]}`; `matches` `-> {kind: "matches", unique_priority, keyword, expr, items: [$7, $8*]}`; `inside` `-> {kind: "inside", unique_priority, keyword: {kind: "case"}, expr, items: [$7, $8*]}` (**since `1.0.257`**, `SV-AST-SHAPE-FIDELITY.25`; through `1.0.256` a `{first, rest}` pair) | IEEE 1800-2017 A.6.7's three productions. Drops `kw_endcase` and parens. `keyword` is the typed `case_keyword` (case/casez/casex); on the `inside` form — which A.6.7 admits only with the `case` keyword — it is the literal `{kind: "case"}` node. `items` holds the `case_item` nodes in source order on the plain form, `case_pattern_item` nodes on `matches`, `case_inside_item` nodes on `inside`. **Since `1.0.219` (`SV-CORPUS-GRAD.3.45`) the `matches` and `inside` forms are typed**; through `1.0.218` they were the raw nine-element envelope (16 + 15 in the `sv_2017` corpus). The plain form is byte-identical (`kind` absent = plain). `unique_priority` is `[]` or the typed `unique_priority` node. |
| `case_keyword` (3 branches) | per-branch `{kind}` (bare) | Kind labels: `"case"` / `"casez"` / `"casex"`. |
| `case_item` (2 branches) | per-branch typed | Kind labels: `"expr_list"` (`{exprs: [$1, $2::2*], body}` — flat array of case_item_expression labels per slice 58 audit) / `"default"` (`{body}` — drops `kw_default` and optional colon). |
| `property_case_item` (2 branches; **schema 31**) | expression arm `-> {expressions: [$1, $2::2*], body: $4}`; default arm `-> {kind: "default", body: $3}` | IEEE 1800-2017 A.2.10, the arms of a `case` property expression (`property_expr`'s `{kind: "case", expr, items}`). **Since `1.0.219` (`SV-CORPUS-GRAD.3.45`) the default arm is typed** — the shape `case_item` / `case_pattern_item` / `case_inside_item_sv_2017` already give theirs; through `1.0.218` it was the raw four-element envelope. The corpus writes no property case item on any lane; the two `control_property_case_*.sv` pins and the shape-contract sample hold the rule. The expression arm is byte-identical (`kind` absent). |
| `case_pattern_item` (2 branches) | per-branch typed | Kind labels: `"pattern"` (`{pattern, condition, body}` — `condition` is the expression after `&&&`, per LRM A.6.7.1, or `[]`) / `"default"` (`{body}`). |
| `case_inside_item_sv_2017` (2 branches) | per-branch typed | Kind labels: `"range_list"` (`{ranges, body}` — ranges is open_range_list) / `"default"` (`{body}`). |
| `case_inside_item_sv_2023` (2 branches) | per-branch typed | Same kind labels as sv_2017; ranges field uses LRM 2023 `range_list` (simplified naming). |
| `loop_statement` (6 branches) | per-branch typed | Kind labels: `"forever"` (`{body}`) / `"repeat"` (`{count, body}`) / `"while"` (`{condition, body}`) / `"for"` (`{init, condition, step, body}` — each of init/condition/step is `[]` when omitted) / `"do_while"` (`{body, condition}`) / `"foreach"` (`{array, loop_vars, body}` — body is a typed `statement`, not statement_or_null since bare `;` not allowed). |
| `for_variable_declaration` | `-> {var_keyword, data_type, variables: [{name: $3, value: $5}, $6*]}` (since `1.0.257`) | The declared variables of a `for` header (A.6.8), one list: `for (int i = 0, j = 1; …)` gives `variables: [{name: {body: "i"}, value: <0>}, {name: {body: "j"}, value: <1>}]`, each later one from `further_for_variable` (`{name, value}`). Through `1.0.256` the first variable was the two fields `name` and `value` and the others a field `tail` (`SV-AST-SHAPE-FIDELITY.25`). |
| `conditional_statement` | `-> {unique_priority, condition, then_body, else_body}` | Drops `kw_if` / `lparen` / `rparen` / `kw_else`. `condition` is typed `cond_predicate` (raw envelope still). `then_body` is a typed `statement_or_null`. `else_body` is a typed `conditional_else_branch` (helper rule). The rule preserves a `&kw_else` positive lookahead before consuming `kw_else` — PEG idiom from the source grammar. |
| `conditional_else_branch` (NEW; 2 branches) | per-branch `{kind, body}` | Kind labels: `"elseif"` (recursive — `body` is itself a typed `conditional_statement`; supports `else if (...) ...` chains) / `"else"` (terminal — `body` is a typed `statement_or_null`). Helper rule extracted from inline `( conditional_statement \| statement_or_null )` to dodge task #38. |
| `nonblocking_assignment` | `-> {lvalue, control, value}` | Drops `<=`. `control` is `[]` for `a <= b;`, `[<delay_or_event_control shape>]` for `a <= #1 b;`. |
| `procedural_continuous_assignment` (6 branches) | per-branch typed | Kind labels: `"assign"` (`{body}` — kw_assign + variable_assignment) / `"deassign"` (`{target}`) / `"force_variable"` (`{body}`) / `"force_net"` (`{body}`) / `"release_variable"` (`{target}`) / `"release_net"` (`{target}`). The split between force/release variants reflects the grammar's separate variable_assignment vs net_assignment / variable_lvalue vs net_lvalue branches. |
| `clocking_drive` | `-> {lvalue, cycle_delay, value}` | Drops `<=`. `cycle_delay` is the optional `( cycle_delay )?` slot (clocking-block specific delay). |
| `randcase_statement` | `-> {items: [$2, $3*]}` (**since `1.0.257`**, `SV-AST-SHAPE-FIDELITY.25`; through `1.0.256` a `{first, rest}` pair) | Drops `kw_randcase` / `kw_endcase`. `items` is the list of `randcase_item` nodes in source order. |
| `randcase_item` | `-> {weight: $1, body: $3}` | Drops colon. `weight` is the relative selection weight expression. |
| `procedural_assertion_statement` (3 branches) | per-branch `{kind, body}` | Kind labels: `"concurrent"` (typed in SV-Slice-29) / `"immediate"` (typed in this slice — bridges to immediate_assertion_statement) / `"checker_instantiation"` (raw envelope still). |
| `immediate_assertion_statement` (2 branches) | per-branch `{kind, body}` | Kind labels: `"simple"` (raw envelope still — `simple_immediate_assertion_statement` to be typed in a future slice) / `"deferred"` (typed in SV-Slice-30 — `deferred_immediate_assertion_statement`). |
| `variable_assignment` | `-> {lvalue, value}` | Drops `assign`. Reached from `procedural_continuous_assignment.kind == "assign"` and from `force_variable`. |
| `blocking_assignment_sv_2017` (4 branches) | per-branch typed | Kind labels: `"delay_assign"` (`{lvalue, delay, value}` — `lvalue = #N expr;`) / `"dynamic_array_new"` (`{lvalue, value}` — `lvalue = new[size];`) / `"class_new"` (`{scope, name, select, value}` — `[scope.]name[select] = new(args);`; `scope` uses NEW helper rule) / `"operator"` (`{body}` — wraps operator_assignment for `+=` / `*=` / etc.). |
| `blocking_assignment_sv_2023` (5 branches) | per-branch typed | Same 4 kinds as sv_2017 plus `"inc_or_dec"` (`{body}` — LRM 2023 folds `++` / `--` into blocking_assignment; in sv_2017 these were a separate `inc_or_dec_expression semi` statement_item branch). |
| `class_or_package_scope` (NEW; 3 branches) | per-branch typed | Kind labels: `"instance"` (`{handle}` — implicit_class_handle dot prefix, typically `this.` / `super.`) / `"class_scope"` (`{body}` — `ClassName::`) / `"package_scope"` (`{body: {kind: "package", name}}` — `pkg::` with `pkg` a package the file declares, or `std`) / `"scope"` (`{body: {kind: "scope", name}}` — any other name before `::`; since `1.0.257`, `SV-AST-SHAPE-FIDELITY.24`: through `1.0.256` every name read `package_scope`). Helper rule extracted from inline `( implicit_class_handle dot \| class_scope \| package_scope )?` to dodge task #38. 4th use of the helper-rule extraction pattern. |
| `randsequence_statement_sv_2017` | `-> {start, productions: [$5, $6*]}` (**since `1.0.257`**, `SV-AST-SHAPE-FIDELITY.25`; through `1.0.256` a `{first, rest}` pair) | Drops `kw_randsequence`, parens, `kw_endsequence`. `start` is `[]` for `randsequence () ...`, `[<production_identifier>]` for `randsequence (top) ...`. `productions` is the list of productions in source order. |
| `randsequence_statement_sv_2023` | `-> {start, productions: [$5, $6*]}` (**since `1.0.257`**, `SV-AST-SHAPE-FIDELITY.25`; through `1.0.256` a `{first, rest}` pair) | Same shape as sv_2017. References `rs_production_identifier` / `rs_production` per LRM 2023 namespacing (the typed shape is identical for consumers). |
| `production_sv_2017` | `-> {return_type, name, ports, rules: [$5, $6::2*]}` | Drops `colon` and trailing `semi`. `return_type` is the optional `data_type_or_void` prefix. `ports` is the `tf_port_list`, or `[]`. `rules` is a flat array of `rs_rule` shapes (slice 58 audit dropped the `bitwise_or` separators). |
| `production_item_sv_2017` | `-> {name, args}` | `args` is the optional `( lparen list_of_arguments rparen )?` slot — `[]` for plain reference, the `list_of_arguments` when invoking with arguments. |
| `rs_case` | `-> {expr, items: [$5, $6*]}` (**since `1.0.257`**, `SV-AST-SHAPE-FIDELITY.25`; through `1.0.256` a `{first, rest}` pair) | Drops `kw_case` / `kw_endcase` / parens. `items` is the list of `rs_case_item` nodes in source order. |
| `rs_case_item_sv_2017` (2 branches) | per-branch typed | Kind labels: `"expr_list"` (`{exprs: [$1, $2::2*], body}` per slice 58 audit) / `"default"` (`{body}`). |
| `rs_case_item_sv_2023` (2 branches) | per-branch typed | Same kinds as sv_2017; uses rs_production_item per LRM 2023 namespacing. |
| `rs_code_block` | `-> {body}` | Exposes the Quantified iteration of `( data_declaration* statement_or_null* )*` directly — each entry is `[data_declaration*-array, statement_or_null*-array]`. |
| `rs_if_else_sv_2017` | `-> {condition, then_body, else_body}` | `else_body` is `[]` for if-without-else, the `production_item` when present. |
| `rs_if_else_sv_2023` | `-> {condition, then_body, else_body}` | Parallel; uses rs_production_item. |
| `rs_prod_sv_2017` (5 branches) | per-branch `{kind, body}` | Kind labels: `"production_item"` / `"code_block"` / `"if_else"` / `"repeat"` / `"case"`. |
| `rs_prod_sv_2023` (5 branches) | per-branch `{kind, body}` | Same 5 kinds as sv_2017; first branch is rs_production_item. |
| `rs_production_sv_2023` | `-> {return_type, name, ports, rules: [$5, $6::2*]}` | Parallel to production_sv_2017 (slice 58 audit). |
| `rs_production_item_sv_2023` | `-> {name, args}` | Parallel to production_item_sv_2017 from SV-Slice-38. |
| `rs_production_list_sv_2017` (2 branches) | per-branch typed | Kind labels: `"productions"` (`{items: [$1, $2*]}` — the `rs_prod` nodes in source order) / `"rand_join"` (`{join_count, items: [$4, $5, $6*]}` — `rand join [(expr)] prod1 prod2 [prod3...]`, the production items in source order; per LRM A.6.13 at least 2 production_items required). (**since `1.0.257`**, `SV-AST-SHAPE-FIDELITY.25`; through `1.0.256` `{first, rest}` and `{first, second, rest}`) |
| `rs_production_list_sv_2023` (2 branches) | per-branch typed | Same kinds; rand_join uses rs_production_item. |
| `rs_repeat_sv_2017` | `-> {count, body}` | Drops kw_repeat / parens. |
| `rs_repeat_sv_2023` | `-> {count, body}` | Parallel; uses rs_production_item. |
| `rs_rule_sv_2017` | `-> {productions, weight}` | `weight` is the optional `( colon assign weight_specification ( rs_code_block )? )?` slot — `[]` when production has no explicit weight. |
| `rs_rule_sv_2023` | `-> {productions, weight}` | Parallel; uses rs_weight_specification per LRM 2023. |
| `rs_weight_specification_sv_2023` (3 branches) | per-branch `{kind, body}` | Kind labels: `"number"` (integral_number) / `"identifier"` (ps_identifier) / `"expression"` (parenthesized expression). |
| `simple_immediate_assertion_statement` (3 branches) | per-branch `{kind, body}` | Kind labels: `"assert"` / `"assume"` / `"cover"`. Reached from `immediate_assertion_statement.kind == "simple"`. |
| `simple_immediate_assert_statement` | `-> {condition, action}` | Drops `kw_assert` / parens. `action` is a typed `action_block`. |
| `simple_immediate_assume_statement` | `-> {condition, action}` | Parallel to assert. |
| `simple_immediate_cover_statement` | `-> {condition, statement}` | Uses `statement_or_null` instead of `action_block` (cover has no pass/fail branching). |
| `inc_or_dec_expression` (2 branches) | per-branch typed | Kind labels: `"prefix"` (`{op, attributes, lvalue}` — `++a` / `--a`) / `"postfix"` (`{lvalue, attributes, op}` — `a++` / `a--`). The `attributes` slot carries inline `attribute_instance*` (LRM allows attributes between operator and operand). |
| `weight_specification_sv_2017` (3 branches) | per-branch `{kind, body}` | Kind labels: `"number"` / `"identifier"` / `"expression"`. Parallel to `rs_weight_specification_sv_2023`. |
| `data_type` (15 branches) | per-branch typed | Kind labels: `"integer_vector"` (`{base, signing, dims}` — bit/logic/reg with optional signing + packed dims) / `"integer_atom"` (`{base, signing}` — byte/shortint/int/longint/integer/time) / `"non_integer"` (`{base}` — shortreal/real/realtime) / `"struct_union"` (`{header, packed_signing, members: [$4, $5*], dims}` — the members in source order (**since `1.0.257`**, `SV-AST-SHAPE-FIDELITY.25`; through `1.0.256` a `{first, rest}` pair)) / `"enum"` (`{base_type, names: [$4, $5::2*], dims}` — slice 58 audit applied to the enum_name_declaration list) / `"string"` / `"chandle"` / `"event"` (bare; no body) / `"virtual_interface"` (`{interface_keyword, name, params, modport}`) / `"scoped_data_type"` / `"known_unscoped_data_type"` / `"class_type"` / `"provisional_class_type"` / `"covergroup"` / `"type_reference"` (each `{body}`). |
| `data_type_or_implicit` (2 branches) | per-branch `{kind, body}` | Kind labels: `"data_type"` / `"implicit"`. |
| `data_type_or_void` (2 branches) | per-branch typed | Kind labels: `"data_type"` (`{body}`) / `"void"` (bare). |
| `data_type_or_incomplete_class_scoped_type_sv_2023` (2 branches) | `-> $1` / `{kind: "incomplete_class_scoped", body}` | The `data_type` node passes through (since `1.0.256`; through `1.0.255` `{kind: "data_type", body}`), so a type reads the same as under `sv_2017`. |
| `implicit_data_type` | `-> {signing, dims}` | `signing` is `[]` or typed signing slot. `dims` is the packed_dimension* iteration. |
| `unpacked_dimension` / `unpacked_dimension_size_sv_only` (**since `1.0.222`, `SV-CORPUS-GRAD.3.50`**) | `{kind: "range", body: $2}` on the range alternative; the size alternative passes the helper's `{kind: "expression", body: $3}` through (`-> $1`) | An unpacked dimension: `[ a : b ]` on every profile (`{kind: "range"}`); the IEEE 1800 SIZE form `[ N ]` (`{kind: "expression"}`) on `sv_2017` / `sv_2023` alone — the helper `unpacked_dimension_size_sv_only` is `@profiles`-gated, so under `verilog_2005` (IEEE 1364-2005 A.2.5 `dimension` / `range` are `[ a : b ]` alone) the size form REJECTS at the `[`. The node a consumer reads is unchanged by the split: the dispatcher adds no wrapper. |
| `integer_atom_type` (6 branches) | per-branch `{kind}` (bare) | Kind labels: `"byte"` / `"shortint"` / `"int"` / `"longint"` / `"integer"` / `"time"`. |
| `integer_vector_type` (3 branches) | per-branch `{kind}` (bare) | Kind labels: `"bit"` / `"logic"` / `"reg"`. |
| `non_integer_type` (3 branches) | per-branch `{kind}` (bare) | Kind labels: `"shortreal"` / `"real"` / `"realtime"`. |
| `integer_type` (2 branches) | per-branch `{kind, body}` | Kind labels: `"vector"` / `"atom"`. |
| `signing` (2 branches) | per-branch `{kind}` (bare) | Kind labels: `"signed"` / `"unsigned"`. |
| `struct_union_sv_2017` (2 branches) | per-branch typed | Kind labels: `"struct"` (bare) / `"union"` (`{modifier}` — `[]`, or `{kind: "tagged"}` for `union tagged`). Since `1.0.256` the field is `modifier`, as in the `sv_2023` twin; through `1.0.255` it was `tagged`, `[]` or `[<kw_tagged>]`. |
| `struct_union_sv_2023` (2 branches) | per-branch typed | Kind labels: `"struct"` / `"union"` (`{modifier}` — modifier is the optional typed `union_modifier` shape). |
| `union_modifier` (NEW; 2 branches) | per-branch `{kind}` (bare) | Kind labels: `"soft"` / `"tagged"`. Helper rule extracted from inline `( kw_soft \| kw_tagged )?` to dodge task #38. |
| `struct_union_member` | `-> {attributes, random_qualifier, data_type, decls}` | `random_qualifier` is `[]` or `[<rand/randc>]`. `data_type` is the typed `data_type_or_void`. `decls` is the variable_decl_assignments list. |
| `enum_base_type` (3 branches) | per-branch typed | Kind labels: `"atom"` (`{base, signing}`) / `"vector"` (`{base, signing, dim}`) / `"type_alias"` (`{name, dim}`). |
| `enum_name_declaration` | `-> {name, range, value}` | `range` is `[]` or `{first, last}` for `[n]` / `[n:m]` (`last` `[]` for `[n]`). `value` is the expression after `=`, or `[]` (through `1.0.255` `[<assign, expr>]`). |
| `type_reference_sv_2017` (2 branches) | per-branch `{kind, body}` | Kind labels: `"expression"` / `"data_type"`. Since `1.0.256` a declared type name is the `data_type` (ledger `SV-0149`). |
| `type_reference_sv_2023` (2 branches) | per-branch `{kind, body}` | Kind labels: `"expression"` / `"data_type"`, as in the `sv_2017` twin (since `1.0.256`; through `1.0.255` `"data_type_or_incomplete_class"`). Since `1.0.256` a declared type name is the `data_type`: `type(T)` with `typedef int T;` is `{kind: "data_type"}`, no longer an expression that names `T` (ledger `SV-0149`). |
| `class_type` | `-> {head, params, suffix}` | `head` is the typed `class_type_head` (helper rule). `params` is `[]` or `[<parameter_value_assignment>]`. `suffix` is `*` of `[scope_resolution, class_identifier, [parameter_value_assignment]]` chains for nested class scopes. |
| `class_type_head` (NEW; 3 branches) | per-branch `{kind, body}` | Kind labels: `"scoped"` / `"class"` / `"interface_class"`. Helper rule extracted from leading 3-way parens-Or in class_type to dodge task #38. |
| `parameter_value_assignment_sv_2017` | `-> {params: $3}` | Drops `hash`, parens. `params` is `[]` for `#()`, `[<list_of_parameter_assignments shape>]` for non-empty form. |
| `parameter_value_assignment_sv_2023` | `-> {params: $3}` | Parallel; uses list_of_parameter_value_assignments per LRM 2023 naming. |
| `list_of_parameter_assignments_sv_2017` (2 branches) | per-branch `{kind, items: [$1, $2::2*]}` (slice 58 audit) | Kind labels: `"ordered"` (positional `#(8, 16)`) / `"named"` (keyword `#(.N(8), .M(16))`). |
| `list_of_parameter_value_assignments_sv_2023` (2 branches) | per-branch `{kind, items: [$1, $2::2*]}` (slice 58 audit) | Same kinds as sv_2017. |
| `named_parameter_assignment` | `-> {name: $2, value: $4}` | Drops `dot` / parens. `value` is `[]` for `.name()`, `[<param_expression>]` for `.name(expr)`. |
| `named_argument` | `-> {name: $2, value: $4}` | Same shape as named_parameter_assignment. |
| `list_of_arguments` (3 branches) | per-branch `{kind, body}` | Kind labels: `"ordered"` / `"named"` / `"mixed"` (positional + trailing named, e.g., `f(1, 2, .x(3))`). |
| `list_of_arguments_ordered` | `-> [$1, $2::2*]` | Flat array `[<optional expression>, <optional expression>, ...]`. Each element is `[]` for empty arg, `[<expression>]` otherwise (slice 58 audit). |
| `list_of_arguments_named` | `-> [$1, $2::2*]` | Flat array of named_argument shapes (slice 58 audit). |
| `list_of_arguments_mixed` | `-> {head: $1, named: [$3, $4::2*]}` | `head` is the typed `list_of_arguments_mixed_head` (positional prefix). `named` is a flat array of trailing named_argument shapes (slice 58 audit). |
| `list_of_arguments_mixed_head` (2 branches) | per-branch typed | Kind labels: `"single"` (`{body}` — single positional argument) / `"chain"` (`{expr, rest}` — recursive: optional expression followed by comma followed by recursive head). |
| `list_of_clocking_decl_assign` / `list_of_defparam_assignments` / `list_of_genvar_identifiers` / `list_of_net_assignments` / `list_of_net_decl_assignments` / `list_of_param_assignments` / `list_of_path_inputs` / `list_of_path_outputs` / `list_of_specparam_assignments` / `list_of_variable_assignments` / `list_of_variable_decl_assignments` (11 rules) | `-> [$1, $2::2*]` | Uniform flat array of inner-rule shapes. Slice 58 audit replaced the prior `{first, rest}` mini-mixed-array. |
| `list_of_type_assignments` / `list_of_type_assignments_with_default` (**since 1.0.230 / schema 33**) | `-> [$1, $2::3*]` over `( !( comma ( type \| ident ident ) ) comma item )*` | Flat array of `type_assignment` / `type_assignment_with_default` shapes — the guard (`.3.35`, 1.0.210) is the group's child 1, so the item is child 3. _(1.0.210 – 1.0.229 history: `[$1, $2::2*]` sliced the COMMA — `type T = int, U = real` read `[T, {"kind": "comma"}]`, every assignment after the first dropped; ledger `SV-0105`.)_ |
| `type_assignment` / `type_assignment_with_default` (2 branches each) | `-> $1` each | Passes `type_assignment_sv_2017` / `_sv_2023` (`_with_default_` twins) through (since `1.0.256`; through `1.0.255` `{kind: "sv_2017" \| "sv_2023", body}`): `-> {name: $2, value: $3}` behind the leading `!kw_type` guard (**since 1.0.230 / schema 33**) — `name` the declared type identifier `{body}`, `value` the `data_type` after `=`, or `[]` (through `1.0.255` `[{kind: "assign"}, <data_type>]`; the `_with_default` twins carry it always). _(1.0.79 – 1.0.229 history: `{name: $1, value: $2}` bound the GUARD as `name` (`[]`) and the identifier as `value`, so every `parameter type T = int` lost `int`; ledger `SV-0104`.)_ |
| `mixed_string_parameter_port_list` — **retired in `1.0.257`** (`SV-AST-SHAPE-FIDELITY.25`; row kept as history) | — | **Since `1.0.257` (schema 36)** `#(type T = int, U = real, string S = "a", int P = 1)` is one `{kind: "declarations", items}` list of `parameter_port_declaration` nodes (see `parameter_port_list_sv_only` below), and `mixed_parameter_port_list` is gone with it. Through `1.0.256`: `-> {first_type: $2, type_tail: [$3::3*], string_list: $6, decl_tail: [$7::2*]}` (since 1.0.230 / schema 33): `first_type` a `type_assignment`, `type_tail` a flat array of the further type assignments, `string_list` the `list_of_param_assignments` of the `string` declaration, `decl_tail` a flat array of `parameter_port_declaration` shapes. _(≤ 1.0.229 history: `type_tail: $3` / `decl_tail: $7` raw — `[[[], {comma}, <ta>], …]` and `[[{comma}, <decl>], …]` envelopes.)_ |
| `let_list_of_arguments` / `property_list_of_arguments` / `sequence_list_of_arguments` (2 branches each) | `{kind: "named_only", items: [$1, $2::2*]}` / `{kind: "mixed", head: $1, ordered_tail: [$2::3*], named_tail: [$3::2*]}` (**`ordered_tail` since 1.0.230 / schema 33**) | `head` the optional first positional argument, `ordered_tail` the further positionals (each `[]` when omitted, the argument node otherwise) read from `( comma !dot ( arg )? )*` — the `!dot` guard is child 2, the argument child 3 — and `named_tail` the trailing `.name(arg)` list. The property / sequence forms are reachable where a plain call is not (`p(a, c \|-> d, .q(e))`); the `let` form is shadowed by the call in expression position (defensive). _(1.0.191 – 1.0.229 history: `ordered_tail: [$2::2*]` bound the GUARD, so every element was `[]`; ledger `SV-0106`.)_ |
| `list_of_interface_identifiers` / `list_of_port_identifiers` / `list_of_variable_identifiers` (3 rules) | `-> [$1, $2::2*]` (clean `[{name, dims}]` record array; **1.0.117 / schema 3**) | Each element is the new annotated record rule `interface_identifier_decl` / `port_identifier_decl` / `variable_identifier_decl` `-> {name, dims}` (identifier + trailing unpacked/variable dimension list per LRM). _(≤ 1.0.116 / schema ≤ 2 history: `-> {first: {name, dims}, rest}` — raw `[[comma, id, [dim…]], …]` `rest` envelope; corrected at POST-SV-AUDIT.2.4b, field names preserved.)_ |
| `list_of_tf_variable_identifiers` | `-> [$1, $2::2*]` (clean `[{name, dims, init}]`; **1.0.117 / schema 3**) | Each element is the new annotated record rule `tf_variable_identifier_decl -> {name, dims, init}`; `init` is `( assign expression )?`. _(≤ 1.0.116 history: `-> {first: {name, dims, init}, rest}`; corrected at POST-SV-AUDIT.2.4b.)_ |
| `list_of_variable_port_identifiers` | `-> [$1, $2::2*]` (clean `[{name, dims, init}]`; **1.0.117 / schema 3**) | Each element is the new annotated record rule `variable_port_identifier_decl -> {name, dims, init}`; `init` is `( assign constant_expression )?`. _(≤ 1.0.116 history: `-> {first: {name, dims, init}, rest}`; corrected at POST-SV-AUDIT.2.4b.)_ |
| `list_of_cross_items` | `-> [$1, $3, $4::2*]` | Cross requires ≥2 items per LRM A.2.11: a flat list of at least two `cross_item` nodes in source order (corrected 2026-12-24: this row said `{first, second, rest}`, which the grammar no longer writes). |
| `list_of_checker_port_connections` (2 branches) | per-branch `{kind, items: [$1, $2::2*]}` (slice 58 audit) | Kind labels: `"ordered"` / `"named"`. |
| `list_of_port_connections` (2 branches) | per-branch `{kind, items: [$1, $2::2*]}` (slice 58 audit) | Kind labels: `"named"` / `"ordered"`. PEG ordered choice tries named first. |
| `cond_predicate` | `-> [$1, $2*]` | LRM A.6.7.1 `&&&`-separated chain of expression-or-cond_pattern values, a flat array of `{kind: "expression", body}` and `{kind: "cond_pattern", body: {expression, pattern}}`. Since `1.0.256` each clause reads a whole `expression`, `?:` included (ledger `SV-0153`), and a pattern stops in front of `?` and `&&&`. |
| `cond_pattern` | `-> {expression, pattern}` | The `expr matches pattern` form used in conditional_statement guards. Drops `kw_matches`. |
| `expression_or_cond_pattern` (2 branches) | per-branch `{kind, body}` | Kind labels: `"expression"` / `"cond_pattern"`. |
| `pattern_sv_2017` (6 branches) | per-branch typed | Kind labels: `"variable_capture"` (`{name}` — `.name` form, binds matched value) / `"wildcard"` (`.*`) / `"expression"` (`{body}`) / `"tagged"` (`{name, sub_pattern}` — tagged-union pattern) / `"ordered"` (`{patterns: [$3, $4::2*]}` — `'{p1, p2}` positional struct pattern; flat array per slice 58 audit) / `"named"` (`{entries: [$3, $4::2*]}` — `'{n1: p1, n2: p2}` keyed pattern; clean `[{name, pattern}]` record array via the new shared annotated record rule `assignment_pattern_entry := member_identifier colon pattern -> {name, pattern}`; **1.0.117 / schema 3**, POST-SV-AUDIT.2.4b, field names preserved. _≤ 1.0.116 history: `{entries: {first: {name, pattern}, rest}}` — raw `[[comma, mid, colon, pattern], …]` `rest` envelope._). |
| `pattern_sv_2023` (7 branches) | per-branch typed | Same 6 kinds as sv_2017 plus `"parenthesized"` (`{body}` — `(pattern)` form added in LRM 2023 A.6.7.1 grammar expansion). |
| `assignment_pattern` (5 branches; **schema 31**) | positional `-> {exprs: [$3, $4::2*]}` (empty `'{}`: `{exprs: []}`); structure-keyed `-> {kind: "structure", keys: [$3, $6::2*], values: [$5, $6::4*]}`; array-keyed `-> {kind: "array", keys: [$3, $6::2*], values: [$5, $6::4*]}`; replication `-> {kind: "replication", count: $3, exprs: [$5, $6::2*]}` | IEEE 1800-2017 A.6.7.1's four productions (+ the empty pattern, SV-0072); drops tick / braces / colons / commas. **Since `1.0.219` (`SV-CORPUS-GRAD.3.45`) the keyed and replication forms are typed**; through `1.0.218` they were the raw seven- / eight-element envelope (524 + 56 + 60 in the `sv_2017` corpus). `keys[i]` pairs with `values[i]`; a key is the typed `structure_pattern_key` (`{kind: "member" \| "pattern", body}`) or `array_pattern_key` (`{kind: "expression" \| "pattern_key", body}`) node — `'{default: 0}` parses as the structure form (the earlier alternative wins the tie; A.6.7.1 admits `default` in both key productions and only the target type decides). The positional form is byte-identical (`kind` absent). |
| `expression` (**schema 35**) | `{kind: "binary", op, attributes, left, right}` / `{kind: "conditional", predicate, attributes, then_expr, else_expr}` / `{kind: "inside", expression, ranges}` / an operand / `{kind: "paren_op_assign", body}` / `{kind: "tagged_union", body}` | **Since `1.0.256` (schema 35)** (`SV-AST-SHAPE-FIDELITY.11`) the rule is left-recursive, as the standard writes it, and its levels are declared once (`@operator_levels`, Table 11-2 from the tightest: `**`; `* / %`; `+ -`; the shifts; `< <= > >= inside`; the equalities; `&`; `^ ~^ ^~`; `\|`; `&&`; `\|\|`; `?:` right-associative; `-> <->` right-associative). The engine groups by them: `errors + q * 2 - 1 << 1` is `((errors + (q * 2)) - 1) << 1`, `a - b - c` is `(a - b) - c`, `a -> b ? c : d` is `a -> (b ? c : d)`. `op` is `{kind}`, the operator's name (`plus`, `star`, `logical_and`, `implies`, …). `predicate` of a conditional is a `cond_predicate` (`[{kind: "expression", body}]` for `a ? b : c`). An operand is `{kind: "primary", body}`, `{kind: "unary", op, attributes, primary}` or `{kind: "inc_or_dec", body}`. Through `1.0.255` an expression was `{kind: "base", body: {kind: "operand_chain", first, rest}}`, the operators in source order and their grouping the consumer's, or `{kind: "conditional", body}`; and `?:` was grouped around whole chains, so `a -> b ? c : d` had the condition `a -> b`. |
| `expression_base` — **retired in `1.0.256`** (`SV-AST-SHAPE-FIDELITY.11`; row kept as history) | — | Was `{kind: "tagged_union" \| "operand_chain" \| "paren_op_assign", …}`; its three forms are alternatives of `expression` now, and the chain is a tree (see `expression`). |
| `expression_chain_step` — **retired in `1.0.256`** (`SV-AST-SHAPE-FIDELITY.11`; row kept as history) | — | Was one step of the operand chain, `[<binary_operator>, [<attribute_instance …>], <operand>]` or the `inside` set; each step is a `binary` or `inside` node of `expression` now. |
| `expression_operand` (3 branches) | per-branch typed | Kind labels: `"unary"` (`{op, attributes, primary}`) / `"inc_or_dec"` (`{body}`) / `"primary"` (`{body}`). |
| `expression_or_dist` | `-> {expr, dist}` | Wraps an expression with optional `dist { ... }` clause for constraint distribution; `dist` is the `dist_list`, or `[]`. |
| `constant_expression` (**schema 35**) | `{kind: "binary", op, attributes, left, right}` / `{kind: "conditional", predicate, attributes, then_expr, else_expr}` / an operand | The same tree as `expression`, with the same levels (since `1.0.256`; through `1.0.255` `{first, rest, ternary}`, a chain with `ternary` `[]` or `[<? attrs expr : expr>]`). |
| `constant_expression_operand` (2 branches) | per-branch typed | Kind labels: `"unary"` (`{op, attributes, primary}`) / `"primary"` (`{body}`). |
| `inside_operator` (2 branches) | `-> $1` each | The set of an `inside` node: since `1.0.256` the `ranges` of `expression`'s `{kind: "inside", expression, ranges}`, whose `expression` is its left operand at the relational level of Table 11-2 (`b & a inside {…}` is `b & (a inside {…})`). Through `1.0.255` it was `{kind: "sv_2017" \| "sv_2023", body}`, one element of the operand chain. **Schema 27** (release `1.0.213`) had replaced `inside_expression` (`{expr, ranges}`, whose `expr` grouped the WHOLE left chain). |
| `inside_operator_sv_2017` / `inside_operator_sv_2023` | `-> $3` | The set per LRM A.8.3 `inside_expression ::= expression inside { open_range_list }` (2023: `range_list`): sv_2017 the typed `open_range_list`, sv_2023 the typed `range_list` (through `1.0.255` `{kind: "inside", ranges}`). |
| `conditional_expression` — **retired in `1.0.256`** (`SV-AST-SHAPE-FIDELITY.11`; row kept as history) | — | Was `{predicate, attributes, then_expr, else_expr}`; the conditional is an alternative of `expression` now, at its own level of Table 11-2 (`{kind: "conditional", …}`). |
| `tagged_union_expression_sv_2017` / `tagged_union_expression_sv_2023` | `-> {name, value}` | `tagged member_name [value]` form. sv_2023 uses `primary` for value (more restrictive); sv_2017 uses `expression`. |
| `primary_literal` (4 branches) | per-branch `{kind, body}` | Kind labels: `"number"` / `"time_literal"` / `"unbased_unsized_literal"` (`'0` / `'1` / `'x` / `'z`) / `"string_literal"`. |
| `paren_operator_assignment_operand` (**since `1.0.224`, `SV-CORPUS-GRAD.3.53`**) | `{kind: "paren_op_assign", body: $2}` | A parenthesised operator assignment (IEEE 1800-2017 A.8.3 `( operator_assignment )`, §11.4.2) wherever an expression operand stands: `(i = i - 1) + 1`, `1 + (i = i - 1)`. Since `1.0.256` an alternative of `expression`, so it is the `left` or `right` of a `binary` node; through `1.0.255` it stood as the `first` of an `operand_chain` or the third element of a chain step, and `expression_chain_operand`, gone now, chose it. SV profiles only: IEEE 1364-2005 has no assignment inside an expression, so under `verilog_2005` the form rejects at its `=`. |
| `string_literal` / `string_literal_sv_2017` / `string_literal_sv_2023` / `string_literal_v2005` (**since `1.0.221`, `SV-CORPUS-GRAD.3.47`**) | `{kind: "double_quoted", body: $2}` on every double-quoted twin; `{kind: "triple_quoted", body: $2}` on the `sv_2023` twin's `"""…"""` alternative | The string literal, one twin per edition (the SELECTION-dispatcher pattern) because the three standards disagree: IEEE 1800-2017 / 1800-2023 §5.9 admit a `\` + newline CONTINUATION inside a string and refuse a bare newline; IEEE 1364-2005 §3.6 / A.8.8 refuse both; IEEE 1800-2023 §5.9 adds the TRIPLE-QUOTED string (`"""…"""`, any character except `\` inside — a bare `"` and a bare newline included, escapes as `\` + any character). `body` is the SOURCE TEXT verbatim, quotes excluded, continuation included: §5.9 says the backslash and the newline are *ignored*, which is the consumer's reading, not a rewrite of the source. Through `1.0.220` one terminal served every profile and REJECTED the continuation (the regex crate's `.` cannot match a newline) while ADMITTING a raw newline; the `triple_quoted` kind is an addition reachable only on text no earlier release accepted, so schema 32 is unchanged. |
| `integral_number` / `integral_number_leading_zero_size_sv_2023` (**since `1.0.251`, `SV-CORPUS-GRAD.47`**) | the terminal's text, carried by `number` as `{kind: "integral", body}` on every alternative — the twin returns `-> $1`, so a leading-zero size yields the SAME node shape | The SIZE token split by edition: IEEE 1800-2023 §5.7 Syntax 5-2 / A.8.7 read `size ::= unsigned_number` (`docs/systemverilog/2023/md/section-5-lexical-conventions.md:213`, `docs/systemverilog/2023/md/section-Annex_A-normative-formal-syntax.md:3200`; the edition defines no `non_zero_unsigned_number`), so `01'b0` / `007'h5` parse under `sv_2023` and `sv_2023_tolerant`; IEEE 1800-2017 §5.7 / A.8.7 and 1364-2005 §3.5 / A.8.7 read `size ::= non_zero_unsigned_number`, so `sv_2017` and `verilog_2005` reject them. A ZERO size (`0'b1`, `0_'b1`) is rejected on every profile — 1800-2023's §5.7.1 prose keeps it *"a nonzero unsigned decimal number"*. `body` is the source text, leading zeros kept; the value is the same number. Not a member of the opt-in tolerance list: standard text under its edition. |
| `packed_dimension_list` / `packed_dimension_list_sv_only` / `packed_dimension_list_v2005` (**since `1.0.253`, `SV-CORPUS-GRAD.50`**) | `packed_dimension_list := packed_dimension_list_sv_only -> $1 \| packed_dimension_list_v2005 -> $1` — a pass-through dispatcher; the sv_only twin `packed_dimension* -> $1` (gated `sv_2017` / `sv_2023` / `sv_2023_tolerant`, any number of ranges), the verilog_2005 twin `( packed_dimension )? -> $1` (ONE optional range: IEEE 1364-2005 A.2.1.3 `docs/verilog/2005/txt/section-Annex_A-normative-formal-syntax-definition.txt:172`, A.2.1.2 `:133-139`, A.2.6 `:268`, A.2.7 `:296-305`); replaces the inline `packed_dimension*` at `data_type` alternative 1, `block_data_type` alternative 1 and `implicit_data_type` | the same `dims` list the inline repetition rendered — `[]`, or `[{kind: "range", body}, …]` — byte-identical for 0 and 1 dimension (the `.3.66` carrier facts, measured on a synthetic grammar and on the controls); under `verilog_2005` a second range is a REFUSAL, not a node; the net site's `implicit_data_type_v2005` (`.3.66`) is unchanged |
| `parameter_value_assignment_v2005` (**since `1.0.253`, `SV-CORPUS-GRAD.50`**) | `hash lparen list_of_parameter_assignments rparen -> {params: $3}`, gated `["verilog_2005"]` — the list REQUIRED (IEEE 1364-2005 A.4.1.1 `docs/verilog/2005/txt/section-Annex_A-normative-formal-syntax-definition.txt:399-402`); the dispatcher's third alternative `-> {kind: "sv_2017", body: $1}` (the kind names the SHAPE, as the `sv_2023` twin's `kind: "sv_2023"` names its own); `parameter_value_assignment_sv_2017` now serves `sv_2017` alone (IEEE 1800-2017 A.4.1.1 `docs/systemverilog/2017/md/section-41-data-read-api.md:1795`, `#()` admitted there) | `{kind: "sv_2017", body: {params: [...]}}` — the node a legal 1364 instance already had, unchanged; an empty `#()` under `verilog_2005` is a refusal, not a node |
| `parameter_port_list` / `parameter_port_list_sv_only` / `parameter_port_list_v2005` / `parameter_port_declaration_v2005` (**since `1.0.252`, `SV-CORPUS-GRAD.48`**) | the dispatcher passes its twin through (`-> $1`); the sv_only twin gives two kinds since `1.0.257` (`SV-AST-SHAPE-FIDELITY.25`): `{kind: "declarations", items}`, the `parameter_port_declaration` nodes in source order whatever comes first, where a list that begins with bare assignments (`#(N = 1, parameter M = 2)`, 6.20.1) holds first an `{kind: "implicit_parameter", items}` node, and `{kind: "empty"}` for `#()` (through `1.0.256` six kinds: `mixed_string` / `mixed` / `type_only` / `declarations` / `list_then_decls` / `empty`); the `verilog_2005` twin renders `{kind: "declarations", items}` only, each item the shared `parameter_port_declaration` node (`-> $2` behind a `parameter` lookahead) | The parameter port list split by edition: IEEE 1364-2005 A.1.3 `module_parameter_port_list ::= # ( parameter_declaration { , parameter_declaration } )` (`docs/verilog/2005/txt/section-Annex_A-normative-formal-syntax-definition.txt:38`; A.2.1.1 `:126-128`) against IEEE 1800-2017 A.1.3 (`docs/systemverilog/2017/md/section-41-data-read-api.md:231-243`). Under `verilog_2005` a declaration without `parameter`, a `localparam` in the list and `#()` are refused from `1.0.252` (ledger `SV-0137`); a legal tree is byte-identical to `1.0.251`'s. |
| `binary_operator` (29 branches) | per-branch `{kind}` (bare) | Kind labels: `"plus"` / `"minus"` / `"star"` / `"slash"` / `"percent"` / `"equal"` / `"not_equal"` / `"case_equal"` / `"case_not_equal"` / `"wildcard_equal"` / `"wildcard_not_equal"` / `"logical_and"` / `"logical_or"` / `"power"` / `"less_than"` / `"less_equal"` / `"greater_than"` / `"greater_equal"` / `"bitwise_and"` / `"bitwise_or"` / `"bitwise_xor"` / `"reduction_xnor_alt"` / `"reduction_xnor"` / `"shift_right"` / `"shift_left"` / `"arithmetic_shift_right"` / `"arithmetic_shift_left"` / `"implies"` / `"iff_arrow"`. |
| `unary_operator` (11 branches) | per-branch `{kind}` (bare) | Kind labels: `"plus"` / `"minus"` / `"bang"` / `"tilde"` / `"bitwise_and"` / `"reduction_nand"` / `"bitwise_or"` / `"reduction_nor"` / `"bitwise_xor"` / `"reduction_xnor"` / `"reduction_xnor_alt"`. |
| `primary_sv_2017` (15 branches; **14 since `1.0.244`**) | per-branch typed | Kind labels: `"literal"` / `"hierarchical"` (`{scope, name, select}`) / `"call"` (`{body, select}`, `select` always `[]` here, as 2023 has it) / `"empty_array_concat"` / `"multiple_concat"` (`{body, select}`) / `"concat"` / `"let"` / `"paren"` / `"cast"` / `"assign_pattern"` / `"streaming_concat"` / `"sequence_method"` / `"this"` (bare) / `"system_dollar"` (bare). **Since `1.0.256` (schema 35)** a name with dots, `s.a`, `top.u.x`, `this.x`, is `hierarchical` and no longer a `call` of an array method named `a` (ledger `SV-0148`): the hierarchical alternative is tried first, and a call needs its parentheses or a name that only a call reads. ⛔ **Removed in `1.0.244` (`SV-CORPUS-GRAD.13c.2m`, schema 33 → 34):** `"null_class_assign"` (`{local_n, scope}`) — not a SystemVerilog form at all but the LRM's OWN production text `null class_qualifier := [ local ::43 ] …`, welded onto the `null` alternative by the extractor (one lost colon in the source markdown); only that text ever produced it. |
| `primary_hier_scope_prefix` (NEW; 2 branches — 5 since `1.0.241`, **4 since `1.0.244`**, SV profiles only) | per-branch typed | Kind labels: ⛔ ~~`"class_qualifier"`~~ (`{body}` — the literal word `class_qualifier`, an LRM-extraction artifact, **deleted by `SV-CORPUS-GRAD.13c.2m` in `1.0.244`, schema 33 → 34**; it was the rule's only `verilog_2005`-satisfiable arm, so the rule is SV-gated since — its hosts read an empty optional there, as on every legal 1364-2005 text before) / `"class_scope"` (`{body}`; since `1.0.128`, SV-EXH-PROOF.3.3.4.b.6.2.37.3 — `C::m`, `pkg::C::m`; **the first arm since `1.0.257`**, so a name the file declares as a class reads `class_scope`) / `"package_scope"` (`{body}` — a name the file declares as a package, or `std`) / `"scope"` (`{body}` — any other name, **since `1.0.257`**, `SV-AST-SHAPE-FIDELITY.24`; through `1.0.256` every name not read as a class read `package_scope`) / `"local_qualifier"` (`{scope}`; since `1.0.211`, `SV-CORPUS-GRAD.3.37` — the `[ local :: ]` half of A.8.4's `class_qualifier`) / `"instance"` (`{handle}` — the `implicit_class_handle .` half, `this.` / `super.` / `this.super.`, the node `instance_or_class_scope` and `variable_lvalue_scope` render for the same bytes; since **`1.0.241`**, `SV-CORPUS-GRAD.29`, SV profiles only). Helper rule extracted from inline `( kw_class_qualifier \| non_typedef_package_scope )?`. ⭐ **Which `this.` expressions carry it (since `1.0.241`):** the prefix is the LAST arm and loses every longest-match tie to the primary's earlier `"call"` arm, so `this.x`, `this.a.b`, `this.a[0].b` and `this.q.size()` keep their `"call"` trees byte-for-byte; a `this.`-rooted expression whose member chain ends in a SELECT — `this.arr[0]`, `this.a[1:0]`, `this.m[0][1]`, `this.obj.z[0]` — is a `"hierarchical"` primary `{scope: {kind: "instance", handle}, name, select}` under `sv_2017` (refused through `1.0.240`: IEEE 1800-2017 A.8.4 `primary ::= [ class_qualifier \| package_scope ] hierarchical_identifier select`, `class_qualifier ::= [ local :: ] [ implicit_class_handle . \| class_scope ]`), while under `sv_2023` the same bytes stay the `"call"` tree with its `select` field (a tie the earlier arm keeps; IEEE 1800-2023 A.8.4 `function_subroutine_call [ [ range_expression ] ]`). |
| `instance_or_class_scope` (NEW; 2 branches) | per-branch typed | Kind labels: `"instance"` (`{handle}`) / `"class_scope"` (`{body}`). Helper rule extracted from inline `( implicit_class_handle dot \| class_scope )?`. |
| `hierarchical_btf_identifier` (3 branches; schema 28) | per-branch `{kind, …}` | Kind labels: `"tf"` (`{body}`), `"block"` (`{body}`), `"method"` (`{scope, name}` — `scope` is the `class_scope` node). ⚠️ **Schema 28 (release `1.0.215`, `SV-CORPUS-GRAD.3.42`):** IEEE 1800-2017 A.9.3 spells the third alternative `[ hierarchical_identifier . \| class_scope ] method_identifier`; in this grammar's longest-match tournament only the class-scope form is live (`a.m` and a bare `m` tie with alternatives 1 and 2, which win as earlier), so the alternative is spelled `class_scope method_identifier` and `scope` is never absent. Until 1.0.214 the inline group's branch 1 wore alternative 2's template: `@@(begin C::m)` (class `C` declared) carried `scope: {kind: "block", body: <class_scope>}`. |
| `implicit_handle_or_class_scope` (2 branches, unannotated; schema 28) | passthrough | `this .` as `{kind: "this"}` (since `1.0.256`; the pair `[{kind: "this"}, {kind: "dot"}]` through `1.0.255`), or a `class_scope` node. Read by `constraint_primary_sv_2017` / `_sv_2023` (`scope`); through `1.0.243` also by the `null_class` receiver alternatives (`prefix`), deleted by `SV-CORPUS-GRAD.13c.2m`. Until 1.0.214 `solve this.x before this.y;` / `disable soft this.x;` carried `scope: {name: {kind: "dot"}, scope: {kind: "this"}, select: "<invalid_sequence_access>"}` (the 2023 twin also `call: "<invalid_sequence_access>"`). |
| `method_call_receiver_qualifier` — **deleted in `1.0.246`** (`SV-CORPUS-GRAD.33`, ledger `SV-0131`; row kept as history, `SV-CORPUS-GRAD.36`) | — | Through `1.0.245` a `non_typedef_package_scope` node — `method_call_receiver_sv_2017` / `_sv_2023` alternative 2's `qualifier` (2 branches; 1 since `1.0.244`, when `SV-CORPUS-GRAD.13c.2m` deleted the `class_qualifier` literal branch). The arm was dead by precedence — `split_direct_callable_method_call` reads every `pkg::x…` receiver first; 0 commits in 10 022 accepted files — and `1.0.246` deleted the rule and the `qualifier? hierarchical_identifier` reading in both twins. The receiver's node shape is unchanged: `qualifier` stays in the shape as `null`. Until `1.0.214` the `pkg::` branch would have worn `{kind: "hierarchical", qualifier, name: "<invalid_sequence_access>"}` whenever that alternative won a final tree. |
| `nonrange_lvalue_scope` (3 branches, unannotated; schema 28) | passthrough | `nonrange_variable_lvalue.scope`: `{kind: "this"}` for `this .` (the pair through `1.0.255`), a `class_scope` node (the second arm since `1.0.257`) or a `package_scope` node: `{kind: "package", name}` for a declared package, `{kind: "scope", name}` for any other name (since `1.0.257`, `SV-AST-SHAPE-FIDELITY.24`). A class scope here is `{body: <class_scope_type>}` without a `kind` (`SV-AST-SHAPE-FIDELITY.33`, `1.0.258`). Until 1.0.214 `this.arr = new[4];` carried `scope: {name: {kind: "dot"}, scope: {kind: "this"}, select: "<invalid_sequence_access>"}`. |
| `ps_or_hierarchical_array_scope` (3 branches, unannotated; schema 28) | passthrough | `ps_or_hierarchical_array_identifier.scope` (the `foreach` array): `{kind: "this"}` for `this .` (the pair through `1.0.255`), a `class_scope` node or a `non_typedef_package_scope` node (since `1.0.257`, `SV-AST-SHAPE-FIDELITY.24`, schema 36, `non_typedef_package_scope` gives `{body: {kind: "package", name}}` only for a name the file declares as a package (and `std`, `$unit`), and `{body: {kind: "scope", name}}` for any other name; through `1.0.256` every name read `package`). A class scope here is `{body: <class_scope_type>}` without a `kind` (`SV-AST-SHAPE-FIDELITY.33`, `1.0.258`). Until 1.0.214 `foreach (this.arr[i])` carried `scope: {name: {kind: "dot"}, scope: {kind: "this"}}` — the host's own `{scope, name}` template around the pair. |
| `ps_type_identifier_scope_sv_2017` / `_sv_2023` (3 branches each; **per-branch typed since `1.0.244`**, schema 34) | per-branch typed / passthrough | `ps_type_identifier_*.scope`: `{kind: "local_qualifier"}` for the LRM's `local ::` (A.9.3 `ps_type_identifier ::= [ local :: \| package_scope \| class_scope ] type_identifier`, footnote 43 / 48 — `local::T'(1)` in a randomize-with constraint; through `1.0.243` the branch demanded the footnote SUPERSCRIPT as a literal token, `local :: 43` / `local :: 48`, and was dead on legal text — `SV-CORPUS-GRAD.13c.2m`), or the `class_scope` / `non_typedef_package_scope` node passed through (`-> $1`, byte-identical; the class arm first since `1.0.257`). **Since `1.0.257`** (`SV-AST-SHAPE-FIDELITY.24`, schema 36) `non_typedef_package_scope` gives `{body: {kind: "package", name}}` only for a name the file declares as a package (and `std`, `$unit`), and `{body: {kind: "scope", name}}` for any other name; through `1.0.256` every name read `package`. A class scope here is `{body: <class_scope_type>}` without a `kind` (`SV-AST-SHAPE-FIDELITY.33`, `1.0.258`). One helper per edition is kept although the two are identical text since `1.0.244`. |
| `split_callable_receiver_scope` (3 branches; **2 since `1.0.244`**, unannotated; schema 28) | passthrough | `split_hierarchical_callable_receiver.scope`: a `class_scope` node (the first arm since `1.0.257`) or a `non_typedef_package_scope` node. **Since `1.0.257`** (`SV-AST-SHAPE-FIDELITY.24`, schema 36) `non_typedef_package_scope` gives `{body: {kind: "package", name}}` only for a name the file declares as a package (and `std`, `$unit`), and `{body: {kind: "scope", name}}` for any other name; through `1.0.256` every name read `package`. A class scope here is `{body: <class_scope_type>}` without a `kind` (`SV-AST-SHAPE-FIDELITY.33`, `1.0.258`). (The `class_qualifier` literal, its first branch through `1.0.243`, is deleted by `SV-CORPUS-GRAD.13c.2m`). The `pkg::` / `C::` branches were never shadowed (a one-template host shadows branch 0 only) — verible `nested_member_access.sv`'s `nested_class0::handle1::handle2.nested_function()` is byte-identical across the lift. |
| `out_of_block_tf_scope` (2 branches, unannotated; schema 28) | `{kind: "interface", name}` / passthrough | `interface_identifier .` as `{kind: "interface", name}` (since `1.0.256`; the pair `[<interface_identifier>, {kind: "dot"}]` through `1.0.255`), or a `class_scope` node — the `scope` field of `function_body_declaration` / `task_body_declaration` branches 3 and 4 (out-of-block definitions) since schema 30, and the raw envelope's scope element from schema 28 to 29. Until 1.0.214 `function void I.h();` put `{return_type: {body: "I"}, name: {kind: "dot"}, items: "<invalid_sequence_access>", statements: "<invalid_sequence_access>", end_label: "<invalid_sequence_access>"}` into that raw envelope; `function void C::g();` is byte-identical across the `1.0.215` lift. |
| `constant_primary_sv_2017` (15 branches) | per-branch typed | Kind labels: `"literal"` / `"ps_parameter"` (`{name, select}`) / `"specparam"` / `"genvar"` / `"formal_port"` / `"enum"` (`{scope, name}`) / `"multiple_concat"` / `"concat"` / `"function_call"` / `"let"` / `"paren"` / `"cast"` / `"assign_pattern"` / `"type_reference"` / `"null"` (bare). |
| `enum_id_scope_prefix` (NEW; 2 branches) | per-branch `{kind, body}` | Kind labels: `"class_scope"` (the first arm since `1.0.257`) / `"package_scope"` (a declared package) / `"scope"` (any other name, since `1.0.257`, `SV-AST-SHAPE-FIDELITY.24`). Helper rule extracted from inline `( non_typedef_package_scope \| class_scope )?` in constant_primary_sv_2017's enum branch. |
| `primary_sv_2023` (15 branches; **14 since `1.0.244`**) | per-branch typed | Same kind labels as primary_sv_2017; `"call"` is `{body, select}` (LRM 2023 allows `f()[0]` array-indexed call), and since `1.0.256` the `sv_2017` call has the same fields. Reuses `primary_hier_scope_prefix` and `instance_or_class_scope` helpers. |
| `constant_primary_sv_2023` (16 branches) | per-branch typed | sv_2017's 15 kinds plus `"empty_array_concat"` (`{body}`) added per LRM 2023; also `"function_call"` adds optional `select` field. Reuses `enum_id_scope_prefix` helper. |
| `attr_spec` | `-> {name, value}` | LRM A.9.1 attribute spec: `name [= value]`. `value` is `[]` for bare attribute, the expression when explicit (`[<assign, expr>]` through `1.0.255`). |
| `cast` / `constant_cast` | `-> {type, body}` | LRM cast form `type'(expr)`. Drops tick / parens. |
| `concatenation` / `constant_concatenation` | `-> [$2, $3::2*]` | LRM `{e1, e2, ...}`. Flat array of expression shapes (slice 58 audit). Drops braces. |
| `multiple_concatenation` / `constant_multiple_concatenation` | `-> {count, body}` | LRM `{N{...}}` replication. |
| `streaming_concatenation` | `-> {op, slice_size, body}` | LRM A.8.1 `<<size{...}>>` / `>>{...}` form. `op` is `<<` or `>>`. `slice_size` is `[]` for default-bit-stream. |
| `call_primary` (6 branches) | per-branch `{kind, body}` | Kind labels: `"split_direct_callable_method"` / `"class_scoped_tf"` / `"plain_tf"` / `"tf"` / `"direct_callable_method"` / `"system_tf"`. |
| `casting_type` (5 branches) | per-branch typed | Kind labels: `"simple_type"` (`{body}`) / `"constant_primary"` (`{body}` — width-cast `N'(expr)`) / `"signing"` (`{body}`) / `"string"` (bare) / `"const"` (bare). |
| `bit_select` | `-> {body: $1::2}` | Quantified iteration `( lbrack bit_select_expression rbrack )*` — multi-dimensional bit select; `body` is the list of the expressions, `x[1][2]` two of them, without brackets (since `1.0.256`). |
| `bit_select_expression` (2 branches; since `1.0.257`) | per-branch typed | Kind labels: `"dollar"` (bare: `$`, the last element of a queue) / `"expression"` (`{body}`): `q[i]` gives `{kind: "expression", body: {kind: "primary", body: {kind: "hierarchical", name: {name: {body: "i"}, root: [], scope: []}, …}}}`. Through `1.0.256` a first branch `"method"` (`{body}`, a `method_call`) took a bare name as the call of a method named `i` (`SV-AST-SHAPE-FIDELITY.20`, ledger `SV-0158`). |
| `system_tf_call` (3 branches) | per-branch typed | Kind labels: `"args"` (`{name, args}` — `$display(...)` general form) / `"data_type"` (`{name, data_type, expr}` — `$cast(type, expr)`) / `"expr_clocking"` (`{name, first_expr, rest_exprs, clocking}` — `$rose` / `$past` etc.). |
| `select` | `-> {tail}` (since `1.0.256`) | LRM A.8.4 select form. `tail` is the bracket-index portion typed via the `select_tail` helper, `{kind: "bit_select", bits: {body: []}, range: []}` where nothing is written. A member, `.f`, is part of the name before the select (`hierarchical_identifier`, the generate scope of `ps_parameter_identifier`, the clockvar): through `1.0.255` a field `member_chain` stood beside it for the member path of IEEE 1800-2017 A.8.4, and it was `[]` in all 232,278 selects of the 10,022 corpus files the parser reads (ledger `SV-0161`). |
| `select_tail` (NEW; 2 branches) | per-branch typed | Kind labels: `"part_range"` (`{body}` — `[N:M]`) / `"bit_select"` (`{bits, range}` — multi-dim with optional trailing range). Helper extracted from inline parens-Or to dodge task #38. |
| `constant_select` | `-> {tail}` (since `1.0.256`) | Parallel to select; uses `constant_select_tail` helper. `member_chain` is gone as in `select` (`SV-0161`). |
| `constant_select_tail` (NEW; 2 branches) | per-branch typed | Same kinds as select_tail with constant_* sub-rules. Helper extracted from inline parens-Or. |
| `constant_range` | `-> {left, right}` | LRM `[msb:lsb]` range: `left` is the bound on the left, `right` the one on the right, `[7:0]` gives `left: 7` (since `1.0.256`, `SV-AST-SHAPE-FIDELITY.13`, ledger `SV-0152`; through `1.0.255` `{lo, hi}` in the same places, so `lo` held 7). 1800-2017 20.7 calls them the left and the right bound. Drops colon. |
| `constant_range_expression` (2 branches) | per-branch `{kind, body}` | Kind labels: `"expression"` / `"part_select_range"`. |
| `simple_type` (4 branches) | per-branch `{kind, body}` | Kind labels: `"integer"` / `"non_integer"` / `"ps_type"` / `"ps_parameter"`. Used by casting_type.kind=="simple_type". |
| `range_expression` (2 branches) | per-branch `{kind, body}` | Kind labels: `"expression"` / `"part_select_range"`. |
| `part_select_range` / `constant_part_select_range` (2 branches each) | per-branch `{kind, body}` | Kind labels: `"range"` / `"indexed_range"`. |
| `indexed_range` / `constant_indexed_range` (2 branches each) | per-branch typed | Kind labels: `"plus_indexed"` (`{base, width}` — `[base+:width]`) / `"minus_indexed"` (`{base, width}` — `[base-:width]`). LRM 1800-2017 §11.5.1. |
| `dist_list` | `-> [$1, $2::2*]` | LRM dist clause iteration. Flat array of dist_item shapes (slice 58 audit). |
| `dist_item_sv_2017` | `-> {kind: "value", value, weight}` | Single value-range with optional weight; `kind` since `1.0.256`, as the `sv_2023` twin writes it. |
| `dist_item_sv_2023` (2 branches) | per-branch typed | Kind labels: `"value"` (`{value, weight}`) / `"default"` (`{weight}` — `default :/ weight` form per LRM 2023). |
| `dist_weight` (2 branches) | per-branch typed | Kind labels: `"equal"` (`{weight}` — `:=` operator, equal share) / `"proportional"` (`{weight}` — `:/` operator, divided weight). |
| `range_list_sv_2023` / `open_range_list_sv_2017` | `-> [$1, $2::2*]` | Flat array of value_range / open_value_range shapes (slice 58 audit). |
| `value_range_sv_2017` (2 branches) | per-branch `{kind, body}` | Kind labels: `"expression"` / `"range"`. |
| `value_range_sv_2023` (6 branches) | per-branch `{kind, body}` | Kind labels: `"expression"` / `"range"` / `"dollar_lo"` (`[$:expr]`) / `"dollar_hi"` (`[expr:$]`) / `"tolerance"` (`[expr +/- expr]`, `{center, tolerance}`) / `"relative_tolerance"` (`[expr +%- expr]`, `{center, tolerance}`; the field was `tol` through `1.0.255` — IEEE 1800-2023 11.4.13, since `1.0.229`, `SV-CORPUS-GRAD.3.59`; the covergroup twin `covergroup_value_range_sv_2023` carries the same two labels with `{body}`). LRM 2023 expansion. |
| `array_method_name` (4 branches; **5 through `1.0.256`**) | per-branch typed | Kind labels: `"unique"` / `"and"` / `"or"` / `"xor"` (bare; the reserved words A.8.2's `array_method_name` admits). **Since `1.0.257`** (`SV-AST-SHAPE-FIDELITY.22`, ledger `SV-0160`) a method named by an identifier is no longer read here: `obj.get(1)`, `q.sum()` and `q.size()` are written alike, and which of them an array method is the declaration's to say, so `callable_method_call_body` gives `{kind: "call_with_args", name, attributes, args}` for `name(args)` and `{kind: "method_bare", name, attributes}` for a method named without parentheses. The built-in node `{kind: "built_in", body: {kind: "array_manipulation", body: {method, attributes, args, with_clause}}}` stays for the four names and for any method with a `with ( … )` clause (`array_manipulation_call`'s second arm, `method: {kind: "method_identifier", body}`), and `obj.randomize(…)` is `{kind: "built_in", body: {kind: "randomize", …}}` under the SystemVerilog profiles; under `verilog_2005`, which has no method call (IEEE 1364-2005 A.8.2), it is a call of a user's function. Through `1.0.256` the first arm was `"method_identifier"` (`{body}`) and every user method call read as a built-in. |
| `class_new` (2 branches) | per-branch typed | Kind labels: `"constructor"` (`{scope, args}` — `new(args)` with optional class scope) / `"copy"` (`{source}` — `new other` shallow-copy form). |
| `dynamic_array_new` | `-> {size, init}` | LRM `new[size]` or `new[size](init)` form. |
| `empty_unpacked_array_concatenation` | `-> {kind: "empty_unpacked_array_concat"}` | The `'{}` empty-unpacked-array-concat literal per LRM 2023. |
| `join_keyword` (3 branches) | per-branch `{kind}` (bare) | Kind labels: `"join"` / `"join_any"` / `"join_none"`. Used by `par_block.join` from SV-Slice-33. |
| `slice_size` (2 branches) | per-branch `{kind, body}` | Kind labels: `"simple_type"` / `"constant_expression"`. Used by streaming_concatenation.slice_size. |
| `stream_concatenation` | `-> {body}` | Quantified-of-Quantified iteration `( stream_expression ( comma stream_expression )* )*`. |
| `stream_expression` | `-> {expr, with_clause}` | Optional `with [array_range_expression]` per LRM A.8.1. |
| `stream_operator` (2 branches) | per-branch `{kind}` (bare) | Kind labels: `"shift_right"` (`>>`) / `"shift_left"` (`<<`). |
| `charge_strength` (3 branches) | per-branch `{kind}` (bare) | Kind labels: `"small"` / `"medium"` / `"large"`. |
| `cycle_delay` (3 branches) | per-branch `{kind, body}` | Kind labels: `"number"` / `"identifier"` / `"expression"` (`##N` form). |
| `cycle_delay_const_range_expression` (2 branches) | per-branch typed | Kind labels: `"range"` (`{lo, hi}`) / `"dollar_hi"` (`{lo}` — `[lo:$]` form). |
| `delay_control` (2 branches) | per-branch `{kind, body}` | Kind labels: `"value"` (`#N`) / `"mintypmax"` (`#(...)`). |
| `delay_or_event_control` (3 branches) | per-branch typed | Kind labels: `"delay"` (`{body}`) / `"event"` (`{body}`) / `"repeat"` (`{count, control}` — `repeat (count) event_control`). |
| `delay_value` (5 branches) | per-branch typed | Kind labels: `"unsigned_number"` / `"real_number"` / `"ps_identifier"` / `"time_literal"` (each `{body}`) / `"step"` (bare — `1step`). |
| `event_control_sv_2017` (`at_sign` + a pass-through of `event_control_after_at_sv_2017`, 6 branches — the `@` factored out since `1.0.228`, `SV-CORPUS-GRAD.3.58`) | per-branch typed | Kind labels: `"event"` (`{body}` — `@event_id`) / `"expression"` (`{body}` — `@(expr)`) / `"wildcard"` (bare — `@*`) / `"wildcard_alt"` (bare — `@(*)` / `@ (* )`, the glued `(*` opener) / `"wildcard_paren"` (bare — `@ ( * )` / `@( * )` / `@ ( *)`, the three-token form IEEE 1800-2023 A.6.5 spells out; since `1.0.228`, `SV-CORPUS-GRAD.3.58`; the `sv_2023` rule carried it already) / `"sequence"` (`{body}` — `@seq_id`). |
| `event_control_sv_2023` (3 branches) | `-> $1` / `{kind: "wildcard"}` / `{kind: "wildcard_paren"}` | The `clocking_event` node passes through (since `1.0.256`; `{kind: "clocking", body}` through `1.0.255`); `@*` and `@(*)` are the bare kinds. |
| `event_expression_primary` (3 branches) | per-branch typed | Kind labels: `"expression"` (`{edge, expr, iff}`) / `"sequence"` (`{body, iff}`) / `"paren"` (`{body}`). |
| `strength0` / `strength1` (4 branches each) | per-branch `{kind}` (bare) | Kind labels: `"supply0"` / `"strong0"` / `"pull0"` / `"weak0"` and `"supply1"` / `"strong1"` / `"pull1"` / `"weak1"`. Two rules rather than one permissive `strength`, so the LRM's opposite-digit pairing in `drive_strength` (`(strong1, strong1)` rejects) is enforced at parse time — the row had named the pre-split rule and the un-suffixed labels since `SV-Slice-54` (`SV-CORPUS-GRAD.36`). |
| `class_constructor_prototype_sv_2017` / `class_constructor_prototype_sv_2023` | `-> {ports}` | Drops `kw_function`, `kw_new`, `semi`. `ports` is the optional `( lparen ... rparen )?` slot. |
| `clocking_decl_assign` | `-> {name, value}` | LRM A.6.10. `value` is `[]` or `[<assign, expr>]`. |
| `clocking_declaration` (2 branches; **schema 31**) | `-> {default_keyword, name, event, items, end_label}`; global `-> {kind: "global", name: $3, event: $4, end_label: $7}` | IEEE 1800-2017 A.6.11's two productions; drops `kw_clocking`, `kw_endclocking`, `semi`. **Since `1.0.219` (`SV-CORPUS-GRAD.3.45`) the `global clocking` form is typed** (no `items` — the production has no clocking items); through `1.0.218` it was the raw seven-element envelope (27 in the `sv_2017` corpus). The first form is byte-identical (`kind` absent). |
| `clocking_direction` (4 branches) | per-branch typed | Kind labels: `"input"` (`{skew}`) / `"output"` (`{skew}`) / `"input_output"` (`{input_skew, output_skew}`) / `"inout"` (bare). |
| `clocking_event_sv_2017` (2 branches; **schema 31**) | `@id` `-> {kind: "event", body: {root: [], scope: [], name}}`; `@( event_expression )` `-> {kind: "expression", body: $3}` | IEEE 1800-2017 A.6.11 `clocking_event`. **Since `1.0.256` (schema 35)** `@clk` is `{kind: "event", body}`, `body` a hierarchical name, as 2023 reads it (through `1.0.255` `{body: <identifier>}`, no `kind`). **Since `1.0.219` (`SV-CORPUS-GRAD.3.45`) the parenthesised form is typed exactly as the `sv_2023` twin types it**; through `1.0.218` it was the raw four-element envelope `[at_sign, lparen, event_expression, rparen]`. |
| `clocking_event_sv_2023` (3 branches) | per-branch `{kind, body}` | Kind labels: `"event"` (`@clk`, `@a.b`: a hierarchical name; `"hierarchical"` through `1.0.255`) / `"ps"` / `"expression"`. LRM 2023 expansion. |
| `clocking_item` (3 branches) | per-branch typed | Kind labels: `"default_skew"` (`{skew}`) / `"direction"` (`{direction, decls}`) / `"assertion"` (`{attributes, body}`). |
| `list_of_path_delay_expressions` (5 branches; **schema 31**) | one `-> {body: $1}`; `-> {kind: "two", trise, tfall}`; `-> {kind: "three", trise, tfall, tz}`; `-> {kind: "six", t01, t10, t0z, tz1, t1z, tz0}`; `-> {kind: "twelve", t01, t10, t0z, tz1, t1z, tz0, t0x, tx1, t1x, tx0, txz, tzx}` | IEEE 1364-2005 A.7.4 = 1800-2017 A.7.4 = 1800-2023 A.7.4: one, two, three, six or twelve path delay values (§30.4.1), each position named by the standard; the `delay.body` of a `simple_path_declaration` / `edge_sensitive_path_declaration` under `path_delay_value`'s `{kind: "bare" \| "paren", body}`. Each value is the `{body}` node of its `t*_path_delay_expression` rule. **Since `1.0.219` (`SV-CORPUS-GRAD.3.45`) the four multi-value forms are typed by their LRM names**; through `1.0.218` they were the raw comma-separated envelope (193 + 4 + 5 + 2 on `sv_2017`, 109 + 2 + 3 + 1 on the 1364-2005 lane). Two non-LRM alternatives the grammar had carried since its first promotion — a second six-value spelling that never won the tie, and a twelve-value spelling whose middle four positions were the literal text `tx_path_delay_expression` — are deleted in `1.0.219`. The single-value form is byte-identical (`kind` absent). |
| `clocking_skew` (2 branches) | per-branch typed | Kind labels: `"edge"` (`{edge, delay}`) / `"delay"` (`{body}`). |
| `edge_identifier` (3 branches) | per-branch `{kind}` (bare) | Kind labels: `"posedge"` / `"negedge"` / `"edge"`. |
| `method_prototype` (2 branches) | per-branch `{kind, body}` | Kind labels: `"task"` / `"function"`. |
| `class_constructor_arg_sv_2023` (2 branches) | `-> $1` / `{kind: "default"}` | The `tf_port_item` node passes through (since `1.0.256`; `{kind: "tf_port_item", body}` through `1.0.255`) / `"default"` (bare; LRM 2023 explicit-default arg). |
| `class_constructor_arg_list_sv_2023` | `-> [$1, $2::2*]` | Flat array of class_constructor_arg shapes (slice 58 audit). |
| `class_constructor_declaration_sv_2017` | `-> {class_scope, ports, decls, super_call, statements, end_label}` | Drops `kw_function`, `kw_new`, `semi`, `kw_endfunction`. |
| `class_constructor_declaration_sv_2023` | `-> {class_scope, ports, decls, super_call, statements, end_label}` | Parallel shape; uses `class_constructor_super_args` helper for the inner `( list_of_arguments \| kw_default )?` parens-Or in the super.new clause. |
| `class_constructor_super_args` (2 branches) | `-> $1` / `{kind: "default"}` | The argument list of `super.new(args);` passes through (since `1.0.256`; `{kind: "args", body}` through `1.0.255`) / `"default"` (bare — `super.new(default);`). |
| `tf_port_list` | `-> [$1, $2::2*]` | Function/task port list. Flat array of tf_port_item shapes (slice 58 audit — this is the rule the user pointed at to trigger the audit). |
| `tf_port_item` | `-> {attributes, direction, var_keyword, data_type, port_spec}` | Single port-item per LRM A.2.7. |
| `tf_port_direction_sv_2017` (2 branches) | per-branch typed | Kind labels: `"port_direction"` (`{body}`) / `"const_ref"` (bare). |
| `tf_port_direction_sv_2023` (2 branches) | per-branch typed | Kind labels: `"port_direction"` (`{body}`) / `"ref"` (`{const_keyword, static_keyword}` — LRM 2023 expanded ref form). |
| `function_prototype_sv_2017` | `-> {dynamic_override: [], return_type, name, ports}` | Drops `kw_function`. `dynamic_override` is always `[]` (since `1.0.256`, as in the `sv_2023` twin). Since `1.0.257` (`SV-AST-SHAPE-FIDELITY.19`, ledger `SV-0157`) `ports` is the `parenthesized_tf_port_list_prototype` node: in a prototype a port may have no name (A.2.7 footnote 23), and `()` gives `items: []` (through `1.0.256` one port item with nothing in it). |
| `function_prototype_sv_2023` | `-> {dynamic_override, return_type, name, ports}` | Adds LRM 2023 dynamic_override slot. Since `1.0.257` (`SV-AST-SHAPE-FIDELITY.19`, ledger `SV-0157`) `ports` is the `parenthesized_tf_port_list_prototype` node: in a prototype a port may have no name (A.2.7 footnote 23), and `()` gives `items: []` (through `1.0.256` one port item with nothing in it). |
| `task_prototype_sv_2017` / `task_prototype_sv_2023` | `-> {dynamic_override, name, ports}` | Parallel to function_prototype; `dynamic_override` is always `[]` under `sv_2017`. Since `1.0.257` (`SV-AST-SHAPE-FIDELITY.19`, ledger `SV-0157`) `ports` is the `parenthesized_tf_port_list_prototype` node: in a prototype a port may have no name (A.2.7 footnote 23), and `()` gives `items: []` (through `1.0.256` one port item with nothing in it). |
| `dpi_function_proto` | `-> $1` | The DPI import's function prototype, the `dpi_function_prototype` node itself (since `1.0.256`; `{body}` through `1.0.255`). Since `1.0.216` (`SV-CORPUS-GRAD.3.43`) it is `dpi_function_prototype`, not `function_prototype`: a caller split whose only difference is the return slot (IEEE 1800-2017 §35.5.5 / Annex A footnote 21 — a DPI result is a small value). The typed shape is the one of `function_prototype`. |
| `dpi_function_prototype` (2 branches) | `-> $1` each | The active edition's prototype passes through, exactly as `function_prototype` (since `1.0.256`; `{kind: "sv_2017" \| "sv_2023", body}` through `1.0.255`). |
| `dpi_function_prototype_sv_2017` | `-> {dynamic_override: [], return_type, name, ports}` | Mirrors `function_prototype_sv_2017`; `return_type` is a `dpi_function_result_type` node, whose shape is the `data_type_or_void` shape. Since `1.0.257` (`SV-AST-SHAPE-FIDELITY.19`, ledger `SV-0157`) `ports` is the `parenthesized_tf_port_list_prototype` node: in a prototype a port may have no name (A.2.7 footnote 23), and `()` gives `items: []` (through `1.0.256` one port item with nothing in it). |
| `dpi_function_prototype_sv_2023` | `-> {dynamic_override, return_type, name, ports}` | Mirrors `function_prototype_sv_2023` (the 2023 override slot on a DPI prototype: A.2.6 `dpi_function_proto ::= function_prototype`). Since `1.0.257` (`SV-AST-SHAPE-FIDELITY.19`, ledger `SV-0157`) `ports` is the `parenthesized_tf_port_list_prototype` node: in a prototype a port may have no name (A.2.7 footnote 23), and `()` gives `items: []` (through `1.0.256` one port item with nothing in it). |
| `dpi_function_result_type` (2 branches) | per-branch typed | Kind labels: `"data_type"` (`{body}`, the body a `dpi_result_data_type` node) / `"void"` (bare) — the `data_type_or_void` shape, restricted to the eleven §35.5.5 result types. |
| `dpi_result_data_type` (8 branches) | per-branch typed, each `data_type`'s OWN template | Kind labels `"integer_vector"` (`{base, signing, dims: []}` — scalar `bit` / `logic`, a `[` refused), `"integer_atom"` (`{base, signing}` — `byte` / `shortint` / `int` / `longint`), `"non_integer"` (`{base}` — `real` / `shortreal`), `"string"`, `"chandle"`, `"scoped_data_type"` (`{body: {scope, type, dims: []}}`), `"known_unscoped_data_type"` (`{body: {type, dims: []}}`), `"type_reference"` (`{body}`). A consumer reading a DPI result sees exactly the `data_type` shapes it already knows; `reg`, `integer`, `time`, `realtime`, enum / struct / union literals, `event`, virtual interfaces, class types and any packed dimension are REFUSED at parse time, so they never appear here. |
| `dpi_result_non_integer_type` (2 branches) | pass-through / `{kind: "real"}` | `non_integer_type` without `realtime`. |
| `let_port_item` | `-> {attributes, type, name, dims, init}` | LRM A.2.8 let port. |
| `let_port_list` | `-> [$1, $2::2*]` | Flat array of let_port_item shapes (slice 58 audit). |
| `net_decl_assignment` | `-> {name, dims, init}` | Drops `assign` (init has the body). |
| `variable_decl_assignment` (3 branches) | per-branch typed | Kind labels: `"variable"` (`{name, dims, init}`, `init` the expression after `=` or `[]`) / `"dynamic_array"` (`{name, unsized_dim, dims, init}`) / `"class"` (`{name, init}` — `class_var = new` form). |
| `net_lvalue` (3 branches) | per-branch typed | Kind labels: `"name"` (`{name, select}`) / `"concatenation"` (`{items: [$2, $3::2*]}` — flat array per slice 58 audit) / `"pattern"` (`{type, body}`). |
| `variable_lvalue` (4 branches) | per-branch typed | Kind labels: `"name"` (`{scope, name, select}` — scope uses NEW `variable_lvalue_scope` helper) / `"concatenation"` (`{items: [$2, $3::2*]}` — flat array per slice 58 audit) / `"pattern"` (`{type, body}`) / `"streaming_concatenation"` (`{body}`). |
| `variable_lvalue_scope` (NEW; 2 branches) | per-branch typed | Kind labels: `"instance"` (`{handle}` — implicit_class_handle dot prefix) / `"class_scope"` (`{body}`, since `1.0.257`) / `"package_scope"` (`{body}` — a declared package) / `"scope"` (`{body}` — any other name, since `1.0.257`, `SV-AST-SHAPE-FIDELITY.24`; through `1.0.256` every name read `package_scope`). Helper extracted from inline `( implicit_class_handle dot \| non_typedef_package_scope )?` to dodge task #38. |
| `always_construct` | `-> {keyword, body}` | LRM A.1.4 always-construct (`always`/`always_comb`/`always_latch`/`always_ff` followed by a single `statement`). `keyword` is itself typed via `always_keyword`. `body` is the procedural statement. Referenced from `module_common_item.kind == "always".body`. |
| `always_keyword` (4 branches) | per-branch `{kind: "<name>"}` | Kind labels: `"always"` / `"always_comb"` / `"always_latch"` / `"always_ff"`. Bare typed object — drops the keyword token (redundant with `kind`). |
| `import_export` (2 branches) | per-branch `{kind: "<name>"}` | Kind labels: `"import"` / `"export"`. Bare typed — used by `package_import_declaration` and `modport_tf_ports_declaration`. |
| `modport_simple_ports_declaration` | `-> {direction, ports: [$2, $3::2*]}` | LRM A.2.9 modport simple-port declaration. `direction` is the typed `port_direction`. `ports` is the flat list of typed `modport_simple_port` nodes (corrected 2026-12-24: this row said `{direction, port}`, one port, which the grammar has not written since 2026-07-23). |
| `modport_clocking_declaration` | `-> {name}` | Drops `kw_clocking`; surfaces only the clocking_identifier. |
| `modport_declaration` | `-> {items: [$2, $3::2*]}` | Drops `kw_modport`/`semi`. `items` is a flat array of `modport_item` shapes (Category A — slice 58 pattern). |
| `modport_item` | `-> {name, ports: [$3, $4::2*]}` | Drops `lparen`/`rparen`. `name` is the modport_identifier; `ports` is a flat array of `modport_ports_declaration` shapes. |
| `modport_ports_declaration` (3 branches) | per-branch `{kind, attributes, body}` | Kind labels: `"simple"` (modport_simple_ports_declaration) / `"tf"` (modport_tf_ports_declaration) / `"clocking"` (modport_clocking_declaration). `attributes` carries the leading `attribute_instance*`. |
| `modport_simple_port` (2 branches) | per-branch typed | Kind labels: `"identifier"` (`{name}` — bare port_identifier reference) / `"explicit"` (`{name, expression}` — `.name(expr)` synthesized port form; `expression` is `[]` if absent). |
| `modport_tf_port` (2 branches) | per-branch typed | Kind labels: `"method_prototype"` (`{body}`) / `"tf_identifier"` (`{name}`). |
| `modport_tf_ports_declaration` | `-> {import_export, ports: [$2, $3::2*]}` | `import_export` is typed (`{kind: "import"}` or `{kind: "export"}`). `ports` is a flat array of `modport_tf_port` shapes. |

## Sub-rules with implicit defaults

Rules that have no explicit annotation default to their grammar-shape envelope (see [Parse Content Variants](parse-content-variants.md)). The default is documented at the rule level in `grammars/systemverilog.ebnf` comments where the default is non-obvious.

## Unannotated-on-purpose rules

Some rules will remain un-annotated by design — typically utility / helper rules whose envelope shape is the most useful representation, or rules whose typed shape would be redundant with their parent rule's shape.

| Rule | Reason |
|---|---|
| _(none yet)_ | _(none yet)_ |

Each row added here will cite the slice that decided the rule should remain un-annotated.

## How to read the annotation column

The annotation column shows the EBNF `-> ...` clause from `grammars/systemverilog.ebnf`. The reference grammar for the annotation language is:

- `$N` — positional reference to the Nth body element (1-indexed).
- `$N.field` — member access on a typed sub-rule shape.
- `{field: value, ...}` — typed object literal.
- `[v1, v2, ...]` — array literal.
- `[$N**]` — flatten-spread an array-shaped reference.
- `true` / `false` / `null` — boolean / null scalars.
- `@transform` — typed numeric value via `str::parse::<TYPE>`-style transform.
- `"text"` — string literal.

See `docs/contracts/PGEN_RETURN_ANNOTATION_PARSER_INTEGRATION_CONTRACT.md` for the full annotation-language grammar.

## The `dist` Constraint Operator

*Parser release `1.0.179` (`SV-CORPUS-GRAD.3.18`, ledger `SV-0049`). **Schema `19` → `20`.***

IEEE 1800-2017 A.2.10 defines the distribution operand as:

```
expression_or_dist ::= expression [ dist { dist_list } ]
dist_list          ::= dist_item { , dist_item }
dist_item          ::= value_range [ dist_weight ]
dist_weight        ::= := expression | :/ expression
```

⛔ **The `{ }` on the first line are literal SystemVerilog braces; the `{ }` on the second line are
BNF repetition.** Two lines apart, same characters, opposite meanings. Before `1.0.179` the grammar
read the first pair as repetition too, and the consequences were not limited to a rejection.

| you write | before `1.0.179` | from `1.0.179` |
|---|---|---|
| `x dist {100 := 1, 200 := 2}` | **rejected** at the `:=` | parses |
| `x dist { [100:102] :/ 1, 200 := 2}` | **rejected** at the `[` | parses |
| `soft x dist {5, 8};` | parses — but as **one** item whose value is the concatenation `{5, 8}` | parses as the **two** items the LRM defines |
| `x dist 100 := 1;` (no braces) | **accepted** — no such production exists | correctly rejected |

The third row is the one to read twice. It parsed, so no pass/fail check anywhere reported it; the
only visible symptom was in the emitted tree, where the dist item's value carried
`"kind": "concat"` instead of the individual values.

### Migration

For any input that already parsed, the `dist` slot grew from two elements to four:

```jsonc
// before 1.0.179 — `soft x dist {5, 8};`
"dist": [ ["…","dist"], [ [ /* ONE item, value = concat of 5 and 8 */ ] ] ]

// from 1.0.179
"dist": [ ["…","dist"], {"kind":"lbrace"}, [ /* item 5 */, /* item 8 */ ], {"kind":"rbrace"} ]
```

- A consumer that indexed `dist[1]` to reach the list must now read `dist[2]`.
- A consumer that read a single item whose value was a concatenation must now read the individual
  `dist_item`s.

The pre-`1.0.179` shape was a bug, not a stable schema — it could not represent a weighted
distribution at all.

### Bound worth knowing

`dist_weight` is modelled as the two tokens `:` `=` (and `:` `/`) rather than a fused `:=` / `:/`,
so interior white space — `x dist {100 : = 1}` — is currently tolerated where the LRM's operator
spelling arguably forbids it. That is a **strictness** question in the same family as the
`time_literal` white-space item, tracked separately in `docs/tasks/SV-CORPUS-GRAD.md`; it is not
introduced by this release and no corpus file depends on it.

## The Config `use` Clause and Parameter Overrides

*Parser release `1.0.180` (`SV-CORPUS-GRAD.3.19`, ledger `SV-0050`). Schema stays `20`.*

A `config` block selects which cell binds to which instance, and it can override parameters while
doing so. Before `1.0.180` the parameter-override spelling that IEEE 1800's own examples use did
not parse at all:

```systemverilog
config cfg;
  design rtlLib.top;
  instance top     use #(.WIDTH(32));      // rejected before 1.0.180
  instance top.a1  use #(.W(top.WIDTH));   // rejected before 1.0.180
  instance top.a1  use #();                // rejected before 1.0.180
endconfig
```

### Why it was missing — the standard disagrees with itself

This is worth spelling out, because it is *not* the failure mode behind the other recent grammar
fixes in this book. Those (`SV-0044` cycle-delay ranges, `SV-0049` the `dist` operator) were cases
where the LRM wrote a literal delimiter and PGEN's grammar read it as BNF metasyntax. Here PGEN's
transcription was **right**, and the standard is internally inconsistent:

- **Annex A / Syntax 33-4** defines `use_clause` with three alternatives and **no `#` anywhere**:
  `use [lib.]cell [:config]`, `use .P(1), …`, `use [lib.]cell .P(1), …`.
- **Clause 33.4.3** then writes every one of its parameter-override examples as `use #( … )` —
  seven times, and identically in both IEEE 1800-2017 and IEEE 1800-2023.

PGEN follows the union of the two, on three grounds that are internal to the standard rather than a
matter of taste. Annex A's preamble subordinates itself — *"The normative text description contained
within the clauses and annexes of this standard provide additional details on the syntax"*. The
BNF-only reading would make clause 33.4.3's explicit *"Configurations may not use positional
parameter notation to override parameters"* meaningless, since positional notation cannot even be
written under the brace-less alternatives. And every parameter-override `use` clause in PGEN's
vendored external corpus — all 12 of them — uses the `#( … )` spelling.

### What still rejects, on purpose

```systemverilog
instance top.a1 use #(32);            // REJECTED — positional override
instance top.a1 use #(32, .W(8));     // REJECTED — mixed positional
```

Clause 33.4.3 forbids positional parameter notation in a configuration, so the `#( … )` list accepts
`named_parameter_assignment` only. This is why the grammar does **not** reuse
`parameter_value_assignment` — that rule is exactly `# ( [ list_of_parameter_assignments ] )`, and
`list_of_parameter_assignments` admits ordered assignments. An ordinary module instantiation is
unaffected and still accepts both notations:

```systemverilog
adder #(8, 16)  a1();   // fine — ordinary instantiation, positional allowed
adder #(.W(8))  a2();   // fine
```

### What a consumer sees

The `use` clause is the `body` of its `config_rule_statement`, whose `kind` discriminator
(`inst_use` / `cell_use` / `inst_liblist` / `cell_liblist` / `default_liblist`) tells you which shape
to expect. Since `1.0.256` (schema 35) the clause is typed:

```json
{"kind": "inst_use",
 "clause": {"name": {"head": {"body": "top"}, "scope_chain": []}},
 "body": {"kind": "parameters", "parameters": [{"name": {"body": "WIDTH"}, "value": {…}}], "config": []}}
```

`instance top use #(.WIDTH(32));` and the Annex-A brace-less `instance top use .WIDTH(32);` give this
same node: they mean the same override. `use #()` gives `parameters: []`, and a cell,
`use lib.c2;`, gives `{library: {body: "lib"}, name: {body: "c2"}, config: []}` with no `kind`.
`config` is the name after `: config`, or `[]`. Through `1.0.255` the clause was the raw token
sequence `[[[], "use"], {"kind": "hash"}, {"kind": "lparen"}, …, {"kind": "rparen"}, []]`, and the
punctuation nodes told the braced form from the brace-less one.

**Schema is unchanged at `20`.** This construct was 100 % unparseable before `1.0.180`, so no shape
a consumer had ever seen could move — verified by dumping the AST of every already-parsing form of
the clause on both parsers and confirming all ten are byte-identical.

### Which profiles accept the overrides

*Parser release `1.0.181` (`SV-CORPUS-GRAD.3.20`, ledger `SV-0051`). Schema stays `20`.*

**Parameter override in a config `use` clause is SystemVerilog-only.** IEEE 1364-2005 declares
exactly one `use_clause` alternative — `use [library_identifier.]cell_identifier[:config]` (Annex A
A.1.5, restated in 13.3) — with no parameter override in any spelling, and the string `use #(` occurs
nowhere in the 2005 text. Since `1.0.181` the parser matches that:

| spelling | `sv_2017` / `sv_2023` | `verilog_2005` |
|---|---|---|
| `use adder;` · `use rtlLib.adder;` · `use rtlLib.adder:config;` | accept | **accept** |
| `use .W(8);` · `use .W(8), .D(16);` | accept | **reject** |
| `use adder .W(8);` · `use rtlLib.adder .W(8);` | accept | **reject** |
| `use #(.W(8));` · `use #();` | accept | **reject** |
| `use #(32);` (positional — 33.4.3 forbids it) | reject | reject |

⛔ **This restricts the config `use` clause only.** An ordinary module instantiation's parameter
value assignment — `adder #(8, 16) a1();`, `adder #(.W(8)) a2();` — is legal Verilog-2001/2005 and
still accepts under every profile. The two surfaces look alike and are governed by different
productions.

**Mechanically**, the four override alternatives live in a `@profiles: ["sv_2017", "sv_2023"]`
sibling rule, `use_clause_param_override_sv_only`, referenced as `use_clause`'s first alternative.
`@profiles` is a rule-level directive, so gating a subset of a rule's alternatives always takes this
shape; the house pattern is `always_keyword` / `always_keyword_sv_only`.

**No consumer-visible shape change.** Under `sv_2017`/`sv_2023` the AST is byte-identical across the
split — a bare rule-reference alternative carrying no return annotation adds no wrapper node — so
existing `inst_use` / `cell_use` readers are unaffected. Under `verilog_2005` the affected spellings
no longer parse at all, so there is no shape to read. If a tool was relying on the old behaviour, it
was requesting `verilog_2005` while parsing SystemVerilog; request `sv_2017` or `sv_2023` instead.

## Directives Inside Module and Class Bodies

*Parser release `1.0.178` (`SV-CORPUS-GRAD.3.14b`, ledger `SV-0048`). Schema stays `19`.*

Before `1.0.178` a compiler directive was tolerated **only at file top level**. The rule
`compiler_directive` was an alternative of `source_text_item` and of nothing else, so the
identical text one line lower rejected:

```systemverilog
`timescale 1ns / 1ps        // parsed
module m;
endmodule
```

```systemverilog
module m;
  `timescale 1ns / 1ps      // REJECTED before 1.0.178
endmodule
```

A legally-placed directive now parses at **module-body** and **class-body item positions**,
and appears in the item array as an ordinary typed item:

```systemverilog
module m;
  `timescale 1ns / 1ps
  wire w;
endmodule
```

```json
"items": [
  { "kind": "compiler_directive",
    "body": { "kind": "timescale",
              "unit": { "value": "1", "unit": { "kind": "ns" } },
              "precision": { "value": "1", "unit": { "kind": "ps" } } } },
  { "kind": "module_or_generate", "body": { "...": "the wire declaration" } }
]
```

The class-body form is identical in shape:

```systemverilog
class c;
  `undef EVIL_MACRO
  int x;
endclass
```

```json
"items": [
  { "kind": "compiler_directive", "body": { "kind": "undef", "name": { "body": "EVIL_MACRO" } } },
  { "kind": "property", "attributes": [], "body": { "...": "the int property" } }
]
```

⚠️ **Consumer impact.** `non_port_module_item` and `class_item` can now yield the kind
`compiler_directive`, which previously appeared only under `source_text`. A consumer that
matches those item kinds exhaustively must add the arm. The node itself is the
top-level one, the same `kind` and the same `body`, so only the container is new. The body is the typed
node described in [Typed Compiler Directives](#typed-compiler-directives-schema-29), at both containers
alike. (From `1.0.178` to `1.0.216` it was the directive's text as one string, which this section showed
until 2026-11-11.)

## Typed Compiler Directives (schema 29)

*Parser release `1.0.217` (`SV-CORPUS-GRAD.3.39`, ledger `SV-0090`). Schema `28 → 29`.*

Through `1.0.216` every tolerated directive — at file top level and at the in-scope item positions —
arrived as **one opaque string**: `` {"kind": "compiler_directive", "body": "`timescale 1ns / 1ps"} ``. That
carried two defects the corpus measured. A consumer received a line it had to re-lex itself, and the
parser accepted any arguments at all: `` `timescale frump ``, `` `unconnected_drive pull2 ``,
`` `line 1 "f" 3 `` and a bare `` `pragma `` all parsed (verilator `t_timescale_parse_bad.v` /
`t_unconnected_bad.v`, sv-tests `22.12--line-illegal-*.sv`, sv2v `test/error/line_*.sv` — 26 corpus
files on the `sv_2017` lane, every one a form the clause's syntax box refuses).

IEEE 1800-2017 clause 22 gives thirteen directives a syntax box — each captioned *"not in Annex A"*,
which is why no Annex-A-driven slice transcribed them — and `1.0.217` transcribes each box as a
production. The body is now a typed node whose `kind` is the directive's name:

```systemverilog
`timescale 1 ns / 1 ps
`default_nettype none
`line 3 "orig.v" 2
`pragma protect encoding = (enctype = "BASE64", bytes = 128)
`begin_keywords "1364-2005"
`include "x.svh"
```

```json
[
  { "kind": "compiler_directive", "body": { "kind": "timescale",
      "unit":      { "value": "1", "unit": { "kind": "ns" } },
      "precision": { "value": "1", "unit": { "kind": "ps" } } } },
  { "kind": "compiler_directive", "body": { "kind": "default_nettype", "value": { "kind": "none" } } },
  { "kind": "compiler_directive", "body": { "kind": "line", "number": "3",
      "filename": { "kind": "double_quoted", "body": "\"orig.v\"" }, "level": "2" } },
  { "kind": "compiler_directive", "body": { "kind": "pragma", "name": "protect", "expressions": [
      { "kind": "assignment", "keyword": "encoding", "value": { "kind": "group", "items": [
          { "kind": "assignment", "keyword": "enctype",
            "value": { "kind": "string", "body": { "kind": "double_quoted", "body": "\"BASE64\"" } } },
          { "kind": "assignment", "keyword": "bytes",
            "value": { "kind": "number", "body": { "kind": "integral", "body": "128" } } } ] } } ] } },
  { "kind": "compiler_directive", "body": { "kind": "begin_keywords",
      "version": { "kind": "double_quoted", "body": "\"1364-2005\"" } } },
  { "kind": "compiler_directive", "body": { "kind": "opaque", "text": "`include \"x.svh\"" } }
]
```

| `body.kind` | fields | clause |
|---|---|---|
| `resetall`, `celldefine`, `endcelldefine`, `nounconnected_drive`, `end_keywords`, `undefineall` | — | §22.3, §22.10, §22.9, §22.14, §22.5.3 |
| `undef` | `name` (identifier node) | §22.5.2 |
| `timescale` | `unit`, `precision` (`{value, unit: {kind}}`) | §22.7 |
| `default_nettype` | `value` (`{kind}`, eleven values) | §22.8 |
| `unconnected_drive` | `value` (`{kind: "pull0" \| "pull1"}`) | §22.9 |
| `pragma` | `name`, `expressions` (list; `keyword` / `assignment` / `value`; values `group` / `number` / `string` / `identifier`) | §22.11 |
| `line` | `number`, `filename` (string node), `level` | §22.12 |
| `begin_keywords` | `version` (string node) | §22.14 |
| `opaque` | `text` (the whole line, the `1.0.216` string) | — the residue |

**Migration.** `body` was a string; it is an object. Switch on `body.kind`. The residue —
`` `include ``, `` `define ``, `` `ifdef `` / `` `else `` / `` `elsif `` / `` `endif `` / `` `ifndef ``,
a text-macro use, a vendor directive such as `` `default_decay_time `` — keeps the string under
`body.text` with `body.kind == "opaque"`, and is still tolerated only at file top level (the
`.3.14b` in-scope whitelist has no opaque branch). Files whose directives all had legal arguments
change shape and nothing else; the accept set narrows exactly on the illegal forms (the pins
`stimuli/sv/adjudication_repros/invalid_directive_*.sv`, and the corpus rows named in
`docs/tasks/artifacts/sv_corpus_grad/directive_census/census.md`).

**Three readings a consumer should know.** (1) A newline between directive arguments is §5.3 white
space — no box states a line rule, so `` `timescale 1ns `` ⏎ `` / 1ps `` parses (it did not on
`1.0.216`, whose opaque token ended at the newline); only `` `line `` is bound to its line, as §22.12
says ("only white space may appear on the same line … comments are not allowed"), and a bare-name
`` `pragma `` is bounded to its line so it cannot swallow the next item's first identifier. (2) The
magnitude of a `` `timescale `` argument is syntax (`1`, `10`, `100` — §22.7's only definition of it),
where Annex A's own `timeunit 2ps;` stays derivable; the precision-ordering rule is a value rule and
is not judged. (3) `` `begin_keywords `` admits exactly the edition's list: `"1800-2023"` parses under
`sv_2023` and rejects under `sv_2017` and `verilog_2005`; `"1800-2017"` rejects under `verilog_2005`.

### Which directives are tolerated — and which are still rejected

The set is a **whitelist derived from IEEE 1800-2017 clause 22 and IEEE 1364-2005 clause 19
read in full**, not blanket tolerance of any backtick line. The two standards agree name for
name; only `` `undefineall `` is SystemVerilog-only.

| tolerated in-scope | clause | why |
|---|---|---|
| `` `celldefine `` `` `endcelldefine `` | §22.10 / §19.1 | "may appear anywhere in the source description" |
| `` `undef `` | §22.5.2 / §19.3.2 | no placement restriction stated |
| `` `undefineall `` | §22.5.3 (SV only) | "may appear anywhere in the source description" |
| `` `timescale `` | §22.7 / §19.8 | no placement restriction stated |
| `` `pragma `` | §22.11 / §19.10 | no placement restriction stated |
| `` `line `` | §22.12 / §19.7 | "can be specified anywhere within the … source description" |

Everything else still rejects inside a design element, deliberately, and that half is as much
part of the contract as the acceptances:

| still rejected in-scope | clause | why |
|---|---|---|
| `` `resetall `` | §22.3 / §19.6 | "It shall be illegal … within a design element" |
| `` `default_nettype `` | §22.8 / §19.2 | "can be used only outside design elements" |
| `` `unconnected_drive `` `` `nounconnected_drive `` | §22.9 / §19.9 | "shall be specified outside the design element declarations" |
| `` `begin_keywords `` `` `end_keywords `` | §22.14 / §19.11 | "can only be specified outside a design element" |
| `` `include `` `` `define `` `` `ifdef `` `` `ifndef `` `` `else `` `` `elsif `` `` `endif `` | §22.4–§22.6 / §19.3–§19.5 | these **hide or rewrite** the text that follows, so the file is a preprocessing dependency rather than complete parser input |
| `` `__FILE__ `` `` `__LINE__ `` and any user macro | §22.13 | these are predefined/user **text macros**, not directives — see below |

```systemverilog
module m;
  `default_nettype none     // still REJECTED — LRM permits it only outside design elements
endmodule

module m;
  `MY_MACRO(x)              // still REJECTED — an unexpanded macro use, not a directive
endmodule
```

⭐ **Why the macro case matters.** `` `MY_MACRO(x) `` at an item position expands to real
module items. A blanket "tolerate any backtick line" rule would swallow the line, silently
drop everything the macro expands to, and report a **pass** for a file the parser never
actually understood. Rejecting it keeps an unexpanded file honestly distinguishable from a
complete one. Directive names are matched with a trailing word boundary, so
`` `timescale_like_macro `` and `` `undef_not_a_directive `` are macros, not directives.

### Bounds worth knowing

- Tolerance is at **item positions** — between items, never between two tokens of one
  statement. `` always @(posedge clk) `timescale … `` does not parse.
- Hosts are **module bodies and class bodies**. Generate, interface, program, package and
  checker bodies still reject a legally-placed directive
  (`docs/tasks/SV-CORPUS-GRAD.md` `.3.14d`).
- `` `pragma `` is tolerated as a **line**; its structured §22.11 content is not parsed and its
  effect is not modelled. A `` `pragma protect `` encrypted envelope (§34) still rejects,
  correctly — it stops at the base64 payload, not at the directive.
- Top-level behaviour is unchanged: directives above/below a design element parsed before and
  parse identically now.

## Typed Function and Task Bodies (schema 30)

*Parser release `1.0.218` (`SV-CORPUS-GRAD.3.44`, ledger `SV-0091`). Schema `29 → 30`.*

IEEE 1800-2017 A.2.6 / A.2.7 give a function or task body exactly two forms, each with an optional
out-of-block prefix:

```
function_body_declaration ::=
    function_data_type_or_implicit [ interface_identifier . | class_scope ] function_identifier ;
        { tf_item_declaration } { function_statement_or_null } endfunction [ : function_identifier ]
  | function_data_type_or_implicit [ interface_identifier . | class_scope ] function_identifier ( [ tf_port_list ] ) ;
        { block_item_declaration } { function_statement_or_null } endfunction [ : function_identifier ]
task_body_declaration ::= (the same two forms, without the return type)
```

The grammar spells that as four alternatives — the prefix × the port list — and through `1.0.217` only
the first (`type f; … endfunction`, its ports declared INSIDE the body) carried a return template. The
other three arrived as the raw `Sequence` envelope: a positional array the consumer had to index by
hand, with the port list at `[3]` on a ported function and at `[4]` on an out-of-block ported one. The
corpus census on the `1.0.217` probe (`AST-FIELD-CENSUS:` with the new `--select-keys lifetime,body`
selector + `TF-BODY-CLASSIFY:`) read **2 211 of the 3 411 function / task bodies the parser wrote on
`sv_2017` as that raw envelope** — 1 646 ported functions, 513 ported tasks, 30 out-of-block functions,
22 out-of-block tasks — in 1 060 of the 1 958 accepting files that declare a function or task at all. The
ported form is the most common function in any corpus, and the typed AST could not read it.

Since `1.0.218` every alternative is typed, mirroring alternative 1's field set:

```systemverilog
function int f;  input int a;  return a;  endfunction                 // alt 1 (unchanged)
function int f(int a);  return a;  endfunction : f                   // alt 2 — ports present
function void I.h;  input int a;  endfunction                        // alt 3 — scope present
function int C::g(int a, int b = 2);  return a * b;  endfunction    // alt 4 — scope and ports present
```

```json
{"return_type": {"kind": "data_type", "body": {…}}, "name": {"body": "f"}, "items": [{"kind": "tf_port", "body": {…}}], "statements": […], "end_label": []}
{"return_type": {…}, "name": {"body": "f"}, "ports": [{…}], "items": [], "statements": […], "end_label": {"body": "f"}}
{"return_type": {…}, "scope": {"kind": "interface", "name": {"body": "I"}}, "name": {"body": "h"}, "items": [{"kind": "tf_port", "body": {…}}], "statements": [], "end_label": []}
{"return_type": {…}, "scope": {"body": {"head": {"body": "C"}, "params": [], "scope_chain": []}}, "name": {"body": "g"}, "ports": [{…}, {…}], "items": [], "statements": […], "end_label": []}
```

**How a consumer tells the forms apart.** There is no `kind`: the discriminator is key PRESENCE, which
is the standard's own distinction. `ports` is present exactly on the ported alternatives (2 and 4) — it is
the typed `tf_port_list` array, and `[]` for `f()` since `1.0.257` (A.2.6 writes `( [ tf_port_list ] )`, so `f()` has no port, ledger `SV-0157`; through `1.0.256` one port item with nothing in it, `[{attributes: [], direction: [], var_keyword: [], data_type: {kind: "implicit", …}, port_spec: []}]`, so a consumer that counted ports counted one) — and `scope` exactly on the out-of-block ones (3 and 4),
carrying the `out_of_block_tf_scope` node: `{kind: "interface", name}` for an
interface method (§25.7; the pair `[<interface_identifier>, {kind: "dot"}]` through `1.0.255`) or the `class_scope` node for a class method (§8.24). The two forms also differ
in `items`, faithfully: a NON-ported body's items are `tf_item_declaration` nodes, `{kind: "block_item" |
"tf_port", body}`, because that is where its ports live; a ported body's items are bare
`block_item_declaration` nodes, because A.2.6's second production admits no port declaration there. A
consumer that switched on the array length before now reads `"ports" in body` and `"scope" in body`.

**Migration.** A consumer of schema 29 that indexed the raw envelope — `body[0]` for the return type,
`body[3]` / `body[4]` for the port list, `body[6]` / `body[7]` / `body[8]` for the items — reads the
named fields instead; the elements are the same typed nodes in the same order, with the `lparen` /
`rparen` / `semi` / `endfunction` tokens dropped as they are on alternative 1. Alternative 1 itself is
byte-identical (measured: the two in-block pins and every all-typed corpus file). A REPLACEMENT of a raw
envelope by a typed node is the `SV-0014`…`SV-0020` corruption-fix precedent, hence the bump.

**Measured over the corpus.** The corpus AST identity sweep (the 1.0.217 probe vs this release, TOOLBOX §1.5e) reads `AST-IDENTITY-SWEEP: profile=sv_2017 files=16336 both_accepted=9756 identical=8696 ast_moved=1060 verdict_moved=0 both_nonaccepting=6580` and `AST-IDENTITY-SWEEP: profile=sv_2023 files=16336 both_accepted=9780 identical=8716 ast_moved=1064 verdict_moved=0 both_nonaccepting=6556`, and over the `verilog_2005` lane `AST-IDENTITY-SWEEP: profile=verilog_2005 files=2606 both_accepted=2310 identical=2270 ast_moved=40 verdict_moved=0 both_nonaccepting=296` — two-sided against the census's prediction (`sv_2017`: predicted 1060, moved 1060, predicted-but-identical 0, moved-but-not-predicted 0; `sv_2023`: predicted 1064, moved 1064, predicted-but-identical 0, moved-but-not-predicted 0; `verilog_2005`: predicted 40, moved 40, predicted-but-identical 0, moved-but-not-predicted 0). No verdict moves on any lane (a return template changes
what the parser emits, never what it accepts): `sv_2017` `transitions: NONE` (pass 9756 / fail 6580 of 16336 rows, 0 timeouts); `sv_2023` `transitions: NONE` (pass 9780 / fail 6556 of 16336 rows, 0 timeouts); `verilog_2005` `transitions: NONE` (pass 2310 / fail 296 of 2606 rows, 0 timeouts). Eight pins — one per alternative of each
rule, the two in-block ones as the controls that cannot move (`control_tf_body_*.sv`, arms `tf_port` /
`!tf_port` pinning WHERE the ports live) — and six AST-shape contract samples, one per newly typed
alternative, parsed AS the body rule.

**Profiles.** The ported alternatives are legal IEEE 1364-2005 too (A.2.6 `function_port_list`, A.2.7
`task_port_list`), so the `verilog_2005` profile's typed AST moves on the same forms; the out-of-block
alternatives are SV-only (interfaces and classes) and reject there as before.

## Typed Partial Alternatives (schema 31)

> **Schema 32 addendum (`1.0.220`, `SV-CORPUS-GRAD.3.46`).** The one `block_data` body this section left without a `kind` — alternative 1, the
> block-scoped integer VECTOR `reg [7:0] v;` / `logic [3:0] t;`, typed by SV-Slice-96 as `{base, signing, dims}` — now carries `data_type`'s own
> `{kind: "integer_vector", base, signing, dims}`. A REPLACEMENT: a reader that recognised the vector form by the ABSENCE of `kind` reads
> `kind == "integer_vector"`; every other alternative is byte-identical. Pre-registered by this section's own census (712 nodes in 259 accepting
> files per SV lane, 130 in 73 on the 1364-2005 lane) and measured two-sided by the corpus AST identity sweep: every predicted file moved, no
> other accepted tree moved a byte, no verdict moved. From schema 32 every alternative a consumer can meet on the `block_data` body carries a
> `kind` or is a passed-through child — the body is discriminated by `kind` exactly as `data_type` is.

*Parser release `1.0.219` (`SV-CORPUS-GRAD.3.45`, ledger `SV-0092`). Schema `30 → 31`.*

`1.0.218` closed with the class measured: the partial-typing census (TOOLBOX §1.5g) read **38 rules typed on some
alternatives and not others, 19 of the untyped alternatives raw envelopes**, in eight rules. A raw envelope is the
positional `Sequence` array a consumer indexes by hand; every one of the nineteen was a consumer-facing shape. The
corpus census on the `1.0.218` probe (`RAW-ENVELOPE-CENSUS:`, TOOLBOX §1.5h, every lane row) read **2 319 of them in
1 088 accepting files on `sv_2017`** (1 779 / 819 on `sv_2023`, 217 / 120 on the 1364-2005 lane):

| rule | alternative | raw on `sv_2017` | typed since `1.0.219` |
|---|---|---:|---|
| `block_data_type` | integer atom in a block (`integer i;`, `int unsigned x;`) | 873 | `{kind: "integer_atom", base, signing}` (= `data_type`) |
| `clocking_event_sv_2017` | `@( event_expression )` | 542 | `{kind: "expression", body}` (= the `sv_2023` twin) |
| `assignment_pattern` | structure-keyed `'{a: 1}` | 524 | `{kind: "structure", keys, values}` |
| `list_of_path_delay_expressions` | two values | 193 | `{kind: "two", trise, tfall}` |
| `assignment_pattern` | replication `'{2{0, 1}}` | 60 | `{kind: "replication", count, exprs}` |
| `assignment_pattern` | array-keyed `'{0: 1}` | 56 | `{kind: "array", keys, values}` |
| `clocking_declaration` | `global clocking` | 27 | `{kind: "global", name, event, end_label}` |
| `case_statement` | `case … matches` | 16 | `{kind: "matches", unique_priority, keyword, expr, items}` |
| `case_statement` | `case … inside` | 15 | `{kind: "inside", unique_priority, keyword: {kind: "case"}, expr, items}` |
| `list_of_path_delay_expressions` | three / six / twelve values | 4 / 5 / 2 | `{kind: "three" \| "six" \| "twelve", …}` by LRM position name |
| `block_data_type` | struct/union, enum, virtual interface in a block | 1 / 0 / 1 | `data_type`'s own `{kind: "struct_union" \| "enum" \| "virtual_interface", …}` |
| `property_case_item` | `default:` arm | 0 | `{kind: "default", body}` |
| `net_type_declaration_sv_2017` | the alias form `nettype wTsum nettypeid2;` | 0 — **shadowed** | `{kind: "nettype", scope, base, name}` — the data-type alternative now refuses an alias head by lookahead, the alias base is store-gated |

**One rule for every new template.** The typed sibling of each rule keeps its shipped shape byte-identically; every
newly typed alternative carries a `kind`, so **`kind` absent is the shipped form**. Where a twin already had a `kind`
vocabulary (`data_type` for the block types, `clocking_event_sv_2023` for the clocking event, the three case-item
rules for the default arm, `nettype_declaration_sv_2023` for the alias form) the same words are used, so a consumer
that reads the twin reads the new node unchanged.

```systemverilog
initial begin integer i; int unsigned x; end     // block_data_type: two integer_atom nodes
s = '{a: 1, b: 2};   arr = '{0: 1, default: 0};   arr = '{2{0, 1}};
clocking cb @(posedge clk); endclocking          // clocking_event_sv_2017: expression
global clocking gcb @(posedge clk); endclocking : gcb
case (u) matches tagged Valid .n: ; default: ; endcase
priority case (a) inside [0:1]: ; default: ; endcase
(a => b) = (1, 2, 3);                            // list_of_path_delay_expressions: three
nettype wTsum nettypeid2;                        // the alias form, IEEE 1800-2017 §6.6.7
```

```json
{"kind": "integer_atom", "base": {"kind": "int"}, "signing": {"kind": "unsigned"}}
{"kind": "structure", "keys": [{"kind": "member", "body": {"body": "a"}}, {"kind": "member", "body": {"body": "b"}}], "values": [{…}, {…}]}
{"kind": "array", "keys": [{"kind": "expression", "body": {…}}, {"kind": "pattern_key", "body": {"kind": "default"}}], "values": [{…}, {…}]}
{"kind": "replication", "count": {…}, "exprs": [{…}, {…}]}
{"kind": "expression", "body": [{"kind": "expression", "edge": {"kind": "posedge"}, "expr": {…}, "iff": []}]}
{"kind": "global", "name": {"body": "gcb"}, "event": {"kind": "expression", "body": […]}, "end_label": {"body": "gcb"}}
{"kind": "inside", "unique_priority": {"kind": "priority"}, "keyword": {"kind": "case"}, "expr": {…}, "items": [{"kind": "range_list", "ranges": […], "body": {…}}, {"kind": "default", "body": {…}}]}
{"kind": "three", "trise": {"body": {…}}, "tfall": {"body": {…}}, "tz": {"body": {…}}}
{"kind": "nettype", "scope": [], "base": {"body": "wTsum"}, "name": {"body": "nettypeid2"}}
```

**Migration.** A consumer that indexed a raw envelope reads the named fields; the elements are the same typed nodes in
the same order, with the punctuation and keyword tokens dropped. Concretely: `pattern[2]` / `pattern[4]` and each
`[comma, key, colon, expr]` iteration → `keys[i]` / `values[i]`; `body[0]` / `body[1]` of a block integer atom → `base`
/ `signing`; the case envelope's `[3]` expression and `[6]` / `[7]` items → `expr` and `items` (`items.first`, `items.rest` from `1.0.219` to `1.0.256`; one list since `1.0.257`); the
clocking envelope's `[2]` / `[3]` / `[6]` → `name` / `event` / `end_label`; the event envelope's `[2]` → `body`; the
comma-separated delay list → the LRM position names; the property default arm's `[2]` → `body`.

**The nettype alias form was shadowed, not raw.** IEEE 1800-2017 §6.6.7 gives a nettype declaration a second form,
another name for an existing nettype: `nettype wTsum nettypeid2;`. On the LRM's own example both alternatives of
`net_type_declaration_sv_2017` succeed — a declared nettype is a `type_name` fact, so the data-type form reads `wTsum` as a
`known_unscoped_data_type` — and the longest-match tie went to declaration order: the alias alternative NEVER won, on
either SV profile (the fully typed `sv_2023` twin included), and the AST called the base nettype a data type. Since
`1.0.219` the data-type alternative REFUSES an alias head by negative lookahead — since `1.0.239` (`SV-CORPUS-GRAD.27`) `!( nettype_alias_shape_ahead )`:
`[ scope ] <declared nettype> <identifier>` (the trailing `;` left the lookahead in `.3.46`, so a declared nettype base is
refused with or without a `with` clause — pinned `invalid_nettype_alias_with_resolution_function.sv`), OR the exact alias form
`<unresolved bare name> <identifier> ;` under an open wildcard import (`!( checked_type_identifier )
wildcard_escape_nettype_identifier declaration_identifier semi`), which the `.27` type escape in `data_type` would otherwise
read as a data type and win the longest-match tie — the first `1.0.239` candidate did, and the pins pre-screen read
`ast_moved=2` before any lane ran; a declared type is not the shape, so `nettype T wT;` over a typedef keeps the data-type
reading — so the alias alternative wins those declarations while the order stays as shipped; and the alias base `net_type_identifier`, a bare
`declaration_identifier` through `1.0.218` (one ungated twin per edition), is `checked_nettype_identifier |
wildcard_escape_nettype_identifier` — a declared nettype, or an undeclared name under a wildcard import, exactly how
`net_declaration` reads a net of a user-defined nettype (SV-PARSE-STRICT.2; SV-0037 routed the same ungated names in
`net_port_type`) — the three ungated twins deleted. Two spellings were refuted first: reordering the ungated alternative
read `nettype T wT;` (T a struct typedef, ispras `06.07.02_01.sv`) as an alias — the two-sided corpus sweep caught it as
the one moved-but-not-predicted file — and reordering the gated one broke the certificate's own nettype prelude: the
generator renders an unplanned declaration with the first of two equally cheap alternatives, so `checked_nettype_identifier`'s
witness prelude became `nettype \foo \foo;`, an alias with an undeclared base, and the union certificate read
`UNKNOWN=2` where `1.0.218` had 0. Order is a generation contract as much as a parsing one. The alias alternative now wins
exactly the alias declarations; the corpus carries two per SV lane (verilator `t_nettype.v`, ispras `06.06.07_01.sv`), pre-registered by the census's
`alias_shadowed` note and moved by the release. ⚠️ **One narrowing**: `nettype undeclared_t x;` with no wildcard import in
scope was accepted through `1.0.218` down the ungated alias alternative and is LRM-illegal (§6.6.7: the base must be an
existing nettype); it now rejects on both SV profiles — the census read 0 accepting corpus files down that alternative,
and `invalid_nettype_alias_undeclared_base.sv` pins it.

**Two non-LRM alternatives removed.** `list_of_path_delay_expressions` had carried seven alternatives since the grammar's
first promotion where IEEE 1364-2005, 1800-2017 and 1800-2023 all give five: a second six-value spelling that matched
the same text as the LRM's six-value form and lost the longest-match tie to it on every input (Protocol D: six values
`selected branch 4/7`), and a twelve-value spelling whose middle four positions were the regex terminal
`/tx_path_delay_expression\b/` — the production NAME extracted as literal source text, matched by no file in the
corpus. Neither could produce a tree; both are gone, with their orphaned keyword terminal — with the three ungated
nettype identifier twins, `1641 → 1637` rules.

**Measured over the corpus.** The corpus AST identity sweep (the `1.0.218` probe vs this release, every lane row,
TOOLBOX §1.5e) and the lanes' verdicts are recorded in the integration contract's `1.0.219` note and the census
artifact `docs/tasks/artifacts/sv_corpus_grad/partial_typing_residue/census.md`; the partial-typing census reads
`RAW_ENVELOPE=0` on the released grammar (31 partial rules remain, all of them passthrough alternatives typed one level
down by design).

## The Opt-In Tolerance Profile (`sv_2023_tolerant`, since `1.0.249`)

`sv_2017`, `sv_2023` and `verilog_2005` are strict: text the standard does not derive is rejected. Real
verification code also contains a few spellings the commercial simulators accept and the standard does not. By
director decision (2026-10-02) the parser carries ONE opt-in profile for them: `sv_2023_tolerant` is `sv_2023`
plus a closed list of six spellings (four since `1.0.249`, the fifth since `1.0.250`, the sixth — a `` `define ``'s formal argument list continued over physical lines, read by the preprocessor grammar — since preprocessor release `1.0.10`), and nothing else. Nothing selects it unless the caller names it; there is no
alias and no convenience entry point — use the generic named entry (`parse_grammar_profile_named("systemverilog",
"sv_2023_tolerant", …)`) or `--profile sv_2023_tolerant`.

### What it accepts that `sv_2023` does not

| spelling | example | the standard's own form | what the standard says |
|---|---|---|---|
| `foreach` with bracket pairs before the loop-variable bracket | `foreach (a[i][j])` | `foreach (a[i, j])` | §12.7.3: the argument is *"an identifier that designates any type of array followed by a comma-separated list of loop variables enclosed in square brackets"* |
| `solve … before …;` directly inside the braces of a `foreach` constraint | `foreach (x[i]) { solve y before x[i]; }` | the `solve` at constraint-block level | A.1.10: `solve` is a constraint BLOCK item; a `foreach` holds constraint expressions |
| a dotted name as a `cross` item | `cross cp_a, cfg.vif.sig;` | declare a coverpoint for it, cross the coverpoint | §19.6: *"Expressions cannot be used directly in a cross; a coverage point must be explicitly defined first"* |
| a lifetime in a CLASS method prototype | `pure virtual task automatic t();`, `extern function automatic T f();` | the prototype without the lifetime | A.2.6 / A.2.7 prototypes have no lifetime; §8.6 makes every class method automatic already |
| a hierarchical NAME of three or more parts inside `binsof(…)` (since `1.0.250`) | `binsof(cfg.vif.sig) intersect {1}` | declare a coverpoint for the variable, name the coverpoint in the `binsof` | §19.6.1: `binsof` *"yields the bins of its expression, which can be either a coverage point … or a coverage point bin"*; Syntax 19-4 derives a variable name, or a coverpoint name with an optional bin name, and nothing longer |

### What a consumer sees

Every tolerated spelling arrives under a `kind` no standard spelling produces, so a consumer can accept, flag or
refuse it explicitly. The standard spellings keep their existing kinds and shapes under this profile.

| rule | new `kind` (tolerant profile only) | shape |
|---|---|---|
| `loop_statement_sv_only` | `"foreach_tolerated_select"` | `{head, body}` — `head` is `{array, selects, loop_vars}`: `selects` lists the expressions of the leading bracket pairs, in order; `loop_vars` is the LAST bracket pair, the standard `loop_variables` list |
| `constraint_expression` | `"foreach_tolerated_select"` | `{head, body}` — as above, `body` a standard `constraint_set` |
| `constraint_expression` | `"foreach_tolerated_solve"` | `{array, loop_vars, body}` — the standard `foreach` fields; `body` is `{items}`, each item a standard `constraint_block_item` (`"solve_before"` or `"expression"`) |
| `constraint_expression` | `"foreach_tolerated_select_solve"` | `{head, body}` — both tolerances at once |
| `cross_item` | `"tolerated_hierarchical"` | `{body}` — `body` is `{path}`, a standard `hierarchical_identifier` |
| `bins_expression` (since `1.0.250`) | `"tolerated_hierarchical"` | `{body}` — `body` is `{path}`, a standard `hierarchical_identifier`: the SAME shape the tolerated cross item carries, so the name a cross declares and the name its `binsof` selects are one node kind |
| `class_method` | `"pure_virtual_tolerated_lifetime"` | `{qualifiers, prototype}` — `prototype` is `{kind, dynamic_override, lifetime, name, ports}` with `kind` `"task"` or `"function"` (plus `return_type` for a function) |
| `class_method` | `"extern_tolerated_lifetime"` | `{qualifiers, prototype}` — the same prototype object |

⚠️ **A TWO-part name inside `binsof` keeps its standard reading under every profile.** `binsof(a.b)` is, by syntax,
`cover_point_identifier . bin_identifier` — `{kind: "cover_point", name, bin}` — whether `a.b` is a coverpoint's bin or a
variable reached through a handle; the parser cannot tell them apart and does not try. The tolerated kind begins at the
THIRD name part (`binsof(a.b.c)`), which no standard production derives.

⚠️ **The parser does not decide what `foreach (a[i][j])` MEANS.** A simulator may read `i` as a select by an
enclosing variable (OpenTitan's use) or as a second loop variable (Verilator's and Surelog's tests). The AST
keeps the leading pairs apart as `selects` and leaves the reading to the consumer's elaboration.

### What it still rejects, on purpose

The list is closed and exact. Still rejected under `sv_2023_tolerant`: a `solve` under an `if` nested inside the
`foreach`; a lifetime in a modport or interface-class prototype; an expression (`y + 1`) as a cross item; an
EXPRESSION, a TRAILING SELECT or a CALL inside `binsof(…)` (`binsof(cfg.vif.a + 1)`, `binsof(cfg.vif.w[0])`,
`binsof(cfg.vif.f())` — the tolerance is the hierarchical NAME and nothing else); and
everything `sv_2023` rejects for any other reason. Each of these boundaries is a reproducer pin.

### Bounds worth knowing

- The corpus lanes' primary reading stays `sv_2017`; the tolerant profile has its own reading of the pipeline lane
  and its own census against `sv_2023`. It moves no published pass rate of the edition profiles.
- The profile is held to its definition by a doctrine (`SV-TOLERANT-PROFILE-SUPERSET`: every rule live under
  `sv_2023` is live under the tolerant profile; a tolerant-only rule is named `tolerated_…`) and by the pin
  runner's superset sweep (every `sv_2023` pin reads the same verdict under the tolerant profile).
- A spelling joins the list only with a ruling: its LRM text read, its corpus count, a reproducer pair.
- The recognized certificate (its universe: the rules live under `sv_2017`) does not count the tolerant rules. Under
  the tolerant profile's own base, certificate coverage reads `total=1564 proof=23 witness=1532 UNKNOWN=9` at seeds
  0 / 7 / 42 (release `1.0.250`): seven of the eleven `tolerated_*` rules are witnessed by generation. Four are not —
  the three `solve`-tolerance rules and `tolerated_bins_expression_hierarchical` — and for one measured reason: each
  begins with a lookahead, the witness planner renders the body's MINIMAL expansion (one constraint expression and
  no `solve`; a one-part name), the lookahead does not hold on it, and the text parses through the standard
  alternative (`parsed=true witnessed_target=false` on the certificate's debug probe). They are exercised on the
  generated parser by the reproducer pins and by the corpus instead; the planner gap is routed as
  `ENGINE-UNIVERSAL-SERVICES.120`. ⛔ Through `1.0.249` this paragraph gave another reason for the three `solve`
  rules (a generated `solve … before` naming variables a store gate had not seen); the probe shows no `solve` in
  any forced sample, and the sentence is corrected here.
