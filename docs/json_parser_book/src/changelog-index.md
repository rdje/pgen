# Changelog Index

What changed in which release of the JSON parser. The [integration contract](../../contracts/PGEN_JSON_PARSER_INTEGRATION_CONTRACT.md) is
authoritative; the bug ledger, `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`, has the defects, `JSON-0001` to `JSON-0006`.

### 1.0.0 / Contract 1.0.0: the whole standard (`JSON-RFC8259.3`, 2026-12-17)

The family's first release. The parser reads RFC 8259 and ECMA-404, 2nd edition, as `rfc_8259`, its default profile, and RFC 4627 as
`rfc_4627`. Builds before it carried a small example grammar, without a version:

| Text | before `1.0.0` | `1.0.0`, `rfc_8259` | `1.0.0`, `rfc_4627` |
|---|---|---|---|
| `[1e10]` | refused | accepted | accepted |
| `["say \"hi\""]` | refused | accepted | accepted |
| `[01]` | accepted | **refused** | **refused** |
| `["\x"]` | accepted | **refused** | **refused** |
| a file that begins with a byte order mark | accepted | **refused** | **refused** |
| `42` | accepted | accepted | **refused** |

**The tree changed too**; its schema version is `1`. `members` and `elements` are flat lists in the order of the text, and a key, a string
or a number is its spelling alone, without the white space around it. A program that read the nested pairs of the old tree has to be
adapted: [AST Envelope Structure](ast-envelope.md) shows every node.
