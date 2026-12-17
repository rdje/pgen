# PGEN and the shared core doctrine: draft profile

A draft for discussion, 2026-12-17. PGEN has not adopted the doctrine. This page holds what is true of PGEN only, so that the doctrine stays neutral.

## Settled in the discussion with the director (2026-12-17)

| Subject | PGEN's value | Clause |
| --- | --- | --- |
| New directives and other additions that break nothing | the engine steward decides, and reports each one in plain words with an example; the director can overrule | SC-4.7 |
| Longest wait of a finished engine change for its batch | one day | SC-5.12 |
| The doctrine's text | neutral: it names no project | scope |

## Proposed, not settled

| Field | Proposal |
| --- | --- |
| Shared core | `rust/src` without `families/`, the meta grammars, the shared test infrastructure |
| Consumers | the parser families: `systemverilog`, `systemverilog_preprocessor`, `vhdl`, `regex`, `json`, `rtl_frontend`, `rtl_const_expr` |
| Consumer specification | the family's grammar, `grammars/NAME.ebnf` |
| Extension boundary | `rust/src/families/`, an exception with a plan to remove it (21,151 lines, most of them the SystemVerilog preprocessing stage) |
| External references | `regex`: PCRE2, pinned at 10.47. `json`: JSONTestSuite and Python's `json`. SystemVerilog, VHDL and the two RTL parsers: to be named family by family |
| Capability requests | the task tree `ENGINE-UNIVERSAL-SERVICES` |
| Enforced limit of a job | `scripts/run_with_memory_guard.sh` |
| Inert engine change | all generated parsers byte-identical, and no runtime source changed |
| When | after the regex and JSON releases and the repair of the memory of nested text (`ENGINE-UNIVERSAL-SERVICES.163`) |
| Pilot | one steward and one language agent, on VHDL or `rtl_const_expr` |

## Readings behind the changes of version 1.5

| Change | Reading |
| --- | --- |
| SC-5.12 | the last engine validation took 10 h 17 min, stops included, and a full CI replay 6 h 13 min. One change at a time would mean about one engine change a day for all agents together. The release of 2026-12-17 carries fourteen engine items in one validation |
| SC-5.13 | in December 2026, thirteen faults of the regex parser were found by asking PCRE2 about random patterns. Every gate had passed, and PCRE2's own patterns showed none of them |
| SC-6.1 | on 2026-12-17 one small test of deeply nested text took 302 GB within about a minute. An admission check would have let it start |
| SC-6.5 | ten minutes later a job of another project on the same host held 80 GB, and its session could not be reached |
| SC-2.2 | the engine had a working scan for language names. A reading of the whole source on 2026-12-16 still found thirteen pieces of knowledge about single languages |
| SC-1.3, SC-7.6 | about 40 % of the last 400 commits were housekeeping, neither parser nor engine |

**Not shown yet:** parallel mode itself. None of it has been tried on PGEN, and the number of agents one host can carry is unknown. A pilot with one steward and one consumer agent would give the first figures: how long a request waits, how often an agent is blocked, peak memory.
