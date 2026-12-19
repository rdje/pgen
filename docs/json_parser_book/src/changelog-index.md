# Changelog Index

What changed in which release of the JSON parser. The [integration contract](../../contracts/PGEN_JSON_PARSER_INTEGRATION_CONTRACT.md) is
authoritative; the bug ledger, `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`, has the defects, `JSON-0001` to `JSON-0006`.

### 1.0.1 / Contract 1.0.1: memory in line with the depth (`ENGINE-UNIVERSAL-SERVICES.163`, `.164`, `.178`, `.179`, `PGEN-SV-AST-SHAPE-FIDELITY-0017`, 2026-12-18)

A nested text costs memory in line with its depth, no longer with its square:

| Arrays inside each other | 400 | 1,000 | 2,000 | 4,000 |
|---|---:|---:|---:|---:|
| `1.0.0` | 19.4 MB | 115 MB | 400 MB | 1,480 MB |
| `1.0.1` | 6.2 MB | 11.8 MB | 21.1 MB | 38.8 MB |

On a 24 GiB host the release build reads 66,820 arrays inside each other in 0.08 s, and refuses a deeper text in under 0.1 s with
`The text nests deeper than this parse can follow at position …`. `--parse-dump-ast` now says where the parse got furthest, as
`--parse` does: `{"a": [1, 2,]}` gives `… at position 0 [furthest_position=12, +12 bytes deeper than surface position]` through
both. No verdict and no tree moves; AST-dump schema `1`.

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
