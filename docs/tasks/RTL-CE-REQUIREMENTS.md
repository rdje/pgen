# RTL-CE-REQUIREMENTS: `rtl_const_expr` accepts what RTLSyn needs

## Metadata

- Tree ID: `RTL-CE-REQUIREMENTS`
- Status: `active` (opened 2026-12-16 on the director's word, [[feedback_every_consumed_parser_progresses]])
- Roadmap lane: released parser `rtl_const_expr`, for RTLSyn
- Created: `2026-12-16`
- Owner: repo-local workflow

## Goal

`rtl_const_expr` accepts and evaluates every form of section 2.2 of RTLSyn's requirement list, and is released with its contract and book.

The list is `../rtlsyn/docs/PGEN_DELIVERABLE_REQUIREMENTS.md`, RTLSyn's own document (last updated 2026-03-28; read-only from here). Its wanted order: constant expressions first, then the synthesizable RTL parser, then Liberty (`PNR-LIBERTY`) and SDC (`PNR-SDC`).

## Measured on 2026-12-16 (`parseability_probe --parse`, the parsers of the shared release `PGEN-REGEX-PCRE2-0103`)

**`rtl_const_expr`** against section 2.2 of the list. Accepted: literals with a width, names, `pkg::NAME`, `a.b.c`, the unary and binary operators except two, the ternary, parentheses. **Refused though listed:**

| Construct | Text |
| --- | --- |
| a based literal without a width | `'h1F` |
| arithmetic shifts | `a<<<1`, `b>>>1` |
| `$clog2` | `$clog2(N)` |
| `$bits` | `$bits(x)` |

Refused and not listed: `'0`, a literal with `x` or `z` digits, a part-select, a concatenation, `**`.

The label `Mostly Done` is the closure of the grammar against itself (`RTL-CE-CLOSURE`): it parses what its own rules say. It does not say that the rules hold what RTLSyn asked for.

## Leaves

### `.1` — section 2.2, whole (`next`)

- The four refused constructs, with precedence and associativity of IEEE 1800 Table 11-2, and the evaluator crate `rtl_const_expr/` read against section 2.3: `$clog2(0)` is 0, division by zero and shift overflow are errors, short-circuit evaluation.
- ANVIL's constant expressions (`DONE-BAR.3a`) are read beside the list's texts: it is a generator that knows no grammar of ours.
- Done when each text of the list is accepted by the generated parser, the crate evaluates them, the contract and the book say so, and the texts are rows of a gate.

### `.2` — the reading with RTLSyn

- Its list is of March 2026. The director, 2026-12-16: its agent and Nexsim's can be asked directly once they and Reasonbraid are online again. To ask: what of the list still holds, and whether the refused forms that it does not name are wanted.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `RTL-CE-REQUIREMENTS.1` | `next` | Small, and RTLSyn's first wish; after `JSON-RFC8259`. |
| 2 | `.2` | `todo` | When its agent is online. |

## Log

- `2026-12-16` (`PGEN-REGEX-PCRE2-0103`): opened with the measurement above. No parser byte.
