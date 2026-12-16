---
id: an-ast-dump-of-a-deep-input-needs-a-json-reader-without-a-depth-limit
topic: ast-and-contracts
title: The AST dump of a deep input is refused by `serde_json::from_str` — the reader stops at 128 levels, a regex reaches them at 24 nested groups; the dump is whole, turn the reader's limit off
answers:
  - "recursion limit exceeded when I read dump_json"
  - "why does serde_json::from_str refuse an AST dump"
  - "how do I read the AST dump of a deeply nested input"
  - "how deep is the JSON of an AST dump"
  - "a consumer cannot read back the dump of a pattern the parser accepts"
tags: [embedding-api, ast-dump, serde_json, recursion-limit, nesting, depth, consumer, regex, systemverilog, vhdl]
date: 2026-12-16
status: current
evidence: >-
  ENGINE-UNIVERSAL-SERVICES `.142` (`PGEN-ENGINE-UNIVERSAL-SERVICES-0226`). Read on the released parsers with
  `parseability_probe --parse-dump-ast` and a small program that calls `serde_json::from_str` and
  `Deserializer::disable_recursion_limit`. First depth refused by the plain call: regex 24 groups, SystemVerilog 18
  parentheses or 20 nested `if`, VHDL 19, the preprocessor 30 conditionals, rtl_const_expr 12, rtl_frontend 10. The
  reader with the limit off read every one, and 250 regex groups. 306 real SystemVerilog files of 306 are read by the
  plain call.
reverify: "printf '%s' '((((((((((((((((((((((((a))))))))))))))))))))))))' > p && parseability_probe --parse-dump-ast regex p o.json   # 24 groups; then serde_json::from_str on o.json answers `recursion limit exceeded`, on 23 groups it reads"
---

**The symptom.** The parse succeeds, the dump is written, and the consumer's `serde_json::from_str` answers
`recursion limit exceeded at line 1 column N`.

**The cause.** The limit is the JSON reader's: 128 levels. One nested group of a regex is five levels of its dump, and
the dump of a one-letter pattern has eight. `8 + 5 x 24 = 128`.

**What to do.** Read with the limit off (`serde_json`, feature `unbounded_depth`), on a thread whose stack is large enough:

```rust
let mut reader = serde_json::Deserializer::from_str(dump_json);
reader.disable_recursion_limit();
let node = serde_json::Value::deserialize(&mut reader)?;
reader.end()?;
```

A call that hands over the tree itself, with no text in between, is leaf `.142`.
