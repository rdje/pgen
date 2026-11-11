# ParseContent Variants

This chapter says how the parser's internal node becomes the JSON a consumer reads. A consumer never names
`ParseContent`: it parses `dump_json` and walks JSON ([Walking the AST](walking-the-ast.md)). The chapter is for tooling
that looks inside PGEN.

## The node and its content

The parser builds one node for each rule it reads: `{rule_name, content, span}`. `dump_json` is the entry rule's node
([AST Envelope](ast-envelope.md)). `content` is this type, copied from `rust/src/ast_pipeline/mod.rs`:

<!-- BEGIN DERIVED svpp_contract_reference.py item: ast_pipeline ParseContent -->
```rust
pub enum ParseContent<'input> {
    Terminal(&'input str),
    TransformedTerminal(String),
    #[serde(rename = "Json")]
    Shaped(PgenValue<'input>),
    Sequence(Vec<&'input ParseNode<'input>>),
    Alternative(&'input ParseNode<'input>),
    Quantified(Vec<&'input ParseNode<'input>>, &'static &'static str),
}
```
<!-- END DERIVED svpp_contract_reference.py -->

`Shaped` is the value a rule's return annotation built. It is written under the name `Json`, which is why the tree of an
annotated entry rule is found at `content.Json`.

## What a consumer sees

The SystemVerilog entry rule is annotated, so its content is `Json` and everything under it is plain JSON. Where an
annotation refers to a child that has no annotation of its own, the child is written as plain JSON too:

| the child's content | written as |
|---|---|
| `Terminal`, `TransformedTerminal` | a string |
| `Sequence` | an array of its children |
| `Quantified` | an array with one element per iteration |
| `Alternative` | the value of the alternative that was read |
| `Json` | the value itself |

An optional element that matched nothing is `[]`.

So a consumer meets objects (typed shapes), arrays, strings, and the scalars an annotation wrote. The generic walk of
[Walking the AST](walking-the-ast.md#what-the-tree-is-made-of) reads all of them. [Grammar Reference](grammar-reference.md)
says, rule by rule, whether a rule builds a typed shape or its default one.

> Until 2026-11-11 this page listed variants the type does not have (`Or`, and a `Json` holding a `serde_json::Value`)
> and described the SystemVerilog grammar as partly annotated on its way to "schema version 1.0.0". The type above is
> copied from the source (`SV-CORPUS-GRAD.13c.2v.38`).
