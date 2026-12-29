# Where Names Are Declared

A tool that resolves names, such as an elaborator, needs to know which nodes declare a name and where the name sits.
This page gives, for release `1.0.257`, every construct that declares a name, the `kind` of the node that holds the
declaration, and the path from that node to the name's text. It is versioned with the release: a renamed field is a
change of this page, and a reader can diff two releases of it.

The page was agreed with Nexsim on 2026-12-18 (`SV-AST-SHAPE-FIDELITY.25`), in place of a generic scope marker. The
`this` and `super` handles stay fields beside a name's segments.

## How a name appears

A declared name is an object whose `body` is the text: `{"body": "count"}`. The tables write the path to that object,
so `body.name` means the text is at `body.name.body`. A use of the name has another shape: a hierarchical reference
`{"kind": "hierarchical", "name": {"name": {"body": "count"}}, …}` in an expression, or the name object inside an
assignment's target.

Object keys in the dump are sorted, so they say nothing of the source's order. The order of declarations is the
order of the list that holds them.

## Scopes and the lists that hold their declarations

| Scope | Node | Its name | Its declarations |
| --- | --- | --- | --- |
| A source file | `{type: "systemverilog_file"}` | | `source_text[]`, each `{kind: "description", body}` |
| `package` | `package_declaration` | `body.name` | `body.items[]`, each `{attributes, item}` |
| `module`, `interface`, `program` | `{kind: "ansi"}`, the `body` of `module_declaration`, `interface_declaration` or `program_declaration` | `header.name` | `header.parameters.items[]`, `header.ports[]`, `items[]` |
| `class` | `class_declaration` | `body.name` | `body.items[]`, each `{kind: "property"}`, `{kind: "method"}` or `{kind: "constraint"}` |
| A function or task in a package | `function_declaration`, `task_declaration` | `body.body.name` | `body.body.ports[]`, `body.body.items[]` |
| A method of a class | `{kind: "function"}` or `{kind: "task"}`, the `body` of `{kind: "method"}` | `body.body.name` | `body.body.ports[]`, `body.body.items[]` |
| A class constructor | `{kind: "constructor"}`, the `body` of `{kind: "method"}` | (`new`) | `body.ports.items[]`, `body.decls[]` |
| An `extern` prototype | `{kind: "function"}`, the `prototype` of `{kind: "extern"}` | `body.name` | `body.ports.items[]` |
| `begin … end`, `fork … join` | `seq_block`, `par_block` | `body.label` | `body.declarations[]` |
| A generate block, `begin : g … end` | `{kind: "anonymous"}` | `label` | `items[]` |
| A generate block, `g : begin … end` | `{kind: "labeled"}` | `name` | `items[]` |
| A loop generate construct | `loop_generate_construct` | | `body.init` (the genvar's first assignment, a use), `body.block` |
| `sequence`, `property` | `sequence`, `property`, the `body` of `assertion_item_declaration` | `body.name` | `body.ports.items[]`, `body.declarations[]` |
| `let` | `let` | `body.name` | `body.ports.items[]` |
| `covergroup` | `{kind: "single"}`, the `body` of `covergroup_declaration` | `name` | `ports.items[]`, `items[]` |
| `for` | `{kind: "for"}` | | `init.items[].variables[]` |
| `foreach` | `{kind: "foreach"}` | | `loop_vars[]` |

⛔ Three differences in this table are planned to go in release `1.0.258`:

- `ports` is a list in a function, task or module header, and `{items: [...]}` in a constructor, an `extern`
  prototype, a `let`, a sequence, a property and a covergroup. A sequence, property or covergroup without
  parentheses gives `[]` (`SV-AST-SHAPE-FIDELITY.27`).
- The declarations at the head of a block are `items` in a function or task, `decls` in a constructor, and
  `declarations` in a block, a sequence and a property (`SV-AST-SHAPE-FIDELITY.28`).
- A generate block named after `begin` is `{kind: "anonymous", label}`, one named before it `{kind: "labeled", name}`
  (`SV-AST-SHAPE-FIDELITY.28`).

## Declarations

| Construct | Example | Node | Path to the name |
| --- | --- | --- | --- |
| Parameter | `parameter int P = 1;` | `{kind: "with_default"}` in `parameter_declaration.body.items[]` (`{kind: "typed"}`) | `name` |
| Local parameter | `localparam int L = 2;` | `{kind: "with_default"}` in `local_parameter_declaration.body.items[]` | `name` |
| Parameter of a module header | `#(parameter int P = 3)` | `{kind: "with_default"}` in `header.parameters.items[]` (`parameter_declaration`) `.body.items[]` | `name` |
| Type | `typedef logic [7:0] T;` | `{kind: "data_type"}`, the `body` of `{kind: "type"}` in `data_declaration` | `name` |
| Enumeration member | `typedef enum {A, B} E;` | `{kind: "enum"}`, the type's `data_type` | `names[].name` |
| Structure member | `struct packed { logic m; }` | `{kind: "variable"}` in `{kind: "struct_union"}.members[].decls[]` | `name` |
| Variable | `int v;` | `{kind: "variable"}` in `{kind: "variable_decl"}.assignments[]` | `name` |
| Variable at the head of a block | `begin int v; … end` | `{kind: "variable"}` in `{kind: "block_data"}.body.items[]` (`{kind: "data"}`) | `name` |
| Net | `wire w;` | `{kind: "wire"}` in `net_declaration` | `assignments[].name` |
| Genvar | `genvar g;` | `{kind: "genvar"}` | `body.items[]` |
| Port of a module, interface or program header | `input logic a` | `{kind: "declared"}`, the `port` of `header.ports[]` | `name` |
| Argument of a function or task | `function int f(input int a);` | the subroutine node | `body.body.ports[].port_spec.name` |
| Argument of a constructor | `function new(int a);` | `{kind: "constructor"}` | `body.ports.items[].port_spec.name` |
| Argument of an `extern` prototype | `extern function void f(int a);` | `{kind: "function"}` | `body.ports.items[].port_spec.name` |
| Argument of a `let` | `let l(a) = a + 1;` | `let` | `body.ports.items[].name` |
| Port of a sequence or property | `sequence s(a); …` | `sequence`, `property` | `body.ports.items[].name` |
| Local variable of a sequence | `sequence s; int v; …` | `{kind: "variable"}` in `sequence.body.declarations[].items[]` | `name` |
| Argument of a covergroup | `covergroup g(int w) …` | `{kind: "single"}` | `ports.items[].port_spec.name` |
| Modport | `modport mp (input s);` | `modport_declaration` | `body.items[].name` |
| Clocking block | `clocking cb @(posedge c); …` | `{kind: "clocking"}` | `body.name` |
| Instance | `ifc u (.p(a));` | `module_instantiation` (the type is `body.name`) | `body.instances[].name.name` |
| Coverpoint | `cp : coverpoint v;` | `{kind: "point"}` | `body.label.name` |
| Specify parameter | `specparam s = 1;` | `{kind: "simple"}` in `{kind: "specparam"}.body.items[]` | `name` |
| Class property | `rand int p;` | `{kind: "variable"}` in `{kind: "property"}.body` (`{kind: "decl"}`) `.body.assignments[]` | `name` |
| Constant class property with a qualifier | `const local int c = 5;` | `{kind: "const"}`, the `body` of `{kind: "property"}` | `name` |
| Constraint | `constraint c { … }` | `{kind: "declaration"}`, the `body` of `{kind: "constraint"}` | `body.name` |
| Method | `virtual function void m();` | `{kind: "function"}`, the `body` of `{kind: "method"}` | `body.body.name` |
| `extern` method | `extern function void m();` | `{kind: "function"}`, the `prototype` of `{kind: "extern"}` | `body.name` |
| Loop variable of `for` | `for (int i = 0; …)` | `{kind: "for"}` | `init.items[].variables[].name` |
| Loop variable of `foreach` | `foreach (a[i])` | `{kind: "foreach"}` | `loop_vars[]` |

`const int c = 4;` in a class, with no qualifier between `const` and the type, is a data declaration with `const`
(IEEE 1800-2017 8.19): `{kind: "decl"}` with `const_keyword`, like `rand int p;`. With a class qualifier, `const local
int c = 5;`, it is `{kind: "const", qualifiers, data_type, name, init}`.

A declaration that is not a definition gives a name too. `import p::*;` names the package as a use, `{kind:
"wildcard", package}` in `package_import`, and `class c extends b;` names the base class at `body.extends.base.head`.

## How the page is measured

`docs/tasks/artifacts/sv_ast_shape_fidelity/where_names_are_declared/` holds the input, `declarations.sv`, one
declaration of each construct with every name unique, and the reader `where_names.py`. The reader prints each
occurrence of each name, with the innermost node that has a `kind` and the path below it:

```bash
./rust/target/release/parseability_probe --parse-dump-ast systemverilog \
    docs/tasks/artifacts/sv_ast_shape_fidelity/where_names_are_declared/declarations.sv tree.json --profile sv_2017
python3 docs/tasks/artifacts/sv_ast_shape_fidelity/where_names_are_declared/where_names.py tree.json
```

It was read on 2026-12-23 through the interpreter on the grammar of `1.0.257`, and on the parser of `1.0.256` beside the
interpreter on the grammar of `1.0.256`. The two trees of `1.0.256` are identical except for one node: the `init` of
`const local int n_const_local = 5;`, which the parser of `1.0.256` builds wrong (`SV-0164`). Between `1.0.256` and
`1.0.257` two names move: the variable of a `for` declaration (`init.items[].variables[]`, one list for `int i = 0, j =
1`), and a name used as an index, `a[i] = 0;`, which `1.0.256` read as a call of a method (`{kind:
"tf_identifier_bare"}`, `SV-0158`) and `1.0.257` reads as a reference (`{kind: "hierarchical"}`).
