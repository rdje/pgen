# Grammar and Scope

`grammars/json.ebnf` has one rule or more for each production of RFC 8259. This page lists them, then the points that a reader of the
standard asks about.

## The rules

| Rule | Accepts | RFC 8259 |
| --- | --- | --- |
| `json`, `json_text` | one text: any value under `rfc_8259`, an object or an array under `rfc_4627` | §2 |
| `value` | an object, an array, a string, a number, `true`, `false` or `null`; the three names in lower case only | §3 |
| `object`, `members`, `member` | `{ }`, or members separated by commas; a member is a string, a colon and a value | §4 |
| `array`, `elements` | `[ ]`, or values separated by commas | §5 |
| `number` | `-`?, then `0` or digits that do not begin with `0`, then a fraction?, then an exponent? | §6 |
| `string` | characters between quotation marks; `"`, `\` and U+0000 to U+001F only as an escape | §7 |

**White space** is the space, the tab, the line feed and the carriage return, and it may stand on either side of any token (§2). A form
feed, a no-break space or a comment is refused.

## Examples

| Text | `rfc_8259` | `rfc_4627` | Why |
| --- | --- | --- | --- |
| `{"a":[1,2.5e-3,"A"]}` | accepted | accepted | |
| `42` | accepted | refused | RFC 4627 §2: "JSON-text = object / array" |
| `[1,]`, `{"a":1,}` | refused | refused | no comma after the last item |
| `[01]`, `[+1]`, `[.5]`, `[1.]`, `[0x10]`, `[NaN]` | refused | refused | not numbers of §6 |
| `['a']`, `{a:1}` | refused | refused | a string has quotation marks |
| `["\x41"]`, `["\u12"]` | refused | refused | not escapes of §7 |
| `[1] // note` | refused | refused | JSON has no comment |

## Where the standard leaves something open

- **Extensions.** RFC 8259 §9 lets a parser accept more than JSON. This one does not: ECMA-404 §2 says "A conforming processor of JSON
  texts should not accept any inputs that are not conforming JSON texts."
- **A lone surrogate**, `"\uDEAD"`, is accepted. §8.2 says that the grammar allows such a string although no Unicode character is
  meant by it, and §9 that a parser "MUST accept all texts that conform to the JSON grammar". The tree holds the string as it was
  written, so nothing is lost and nothing is replaced.
- **Two members with one name** are accepted, and the tree holds both, in their order. §4 asks for unique names of the writer, not of
  the parser.
- **The size of a number** is not limited: `1e400` is accepted, and the tree holds its text. What number type it fits is the consumer's
  question.
- **Encoding.** A JSON file is UTF-8 (§8.1). The grammar declares it, `@source_encoding: ["utf_8"]`, so a file with bytes that are no
  UTF-8 is refused before the parse, with the place of the first one. A byte order mark in front is refused too: the standard forbids
  it in a text that is sent, and lets a parser choose.
- **Depth** has no limit of the grammar's. The parse runs on a stack sized from the host's memory, and a text too deep for it is
  refused with a diagnostic that says so; the process goes on. On a machine with 24 GB the release build of `1.0.1` reads 66,820 arrays
  and 64,446 objects inside each other, and refuses a deeper text in under 0.1 s; `PGEN_PARSE_STACK_BYTES` raises the limit in proportion.
  Memory grows in line with the depth: 4,000 nested arrays take 38.8 MB.
- **Length** has no limit of the grammar's either, and time and memory grow in proportion to it: 1.76 MB, an array of 160,000 numbers, takes
  0.65 s and 250 MB in a debug build.
