# json_corpus_bundle

The **external** test-corpus surface for PGEN's `json` parser — the outside-derived half of the
[external-corpus doctrine](../docs/decisions/project_external_corpus_doctrine.md): *every PGEN parser is
exercised by BOTH the internal stimuli generator AND an officially-recognized external corpus.* This
bundle mirrors the `regex_corpus_bundle/` (PCRE2) precedent for JSON.

Owned by the `EXTERNAL-CORPUS` task tree (`docs/tasks/EXTERNAL-CORPUS.md`), leaf `.2`.

## Layout

```
json_corpus_bundle/
├── README.md                                    (this file)
├── scripts/run_json_corpus.sh                   (the reproducible runner)
├── results/
│   ├── characterization.md                      (the reading of 2026-06-08, before the grammar was the standard)
│   └── json_corpus_results.tsv                  (per-file: name, class, outcome, exit code; the runner writes it:
│                                                 a local output, not in Git since 2026-11-19)
└── third_party/upstream/JSONTestSuite/          (immutable vendored snapshot)
    ├── PROVENANCE.md                            (upstream URL, pinned commit, license)
    ├── LICENSE                                  (MIT, © 2016 Nicolas Seriot)
    └── test_parsing/                            (318 files: 95 y_ / 188 n_ / 35 i_)
```

## The corpus

[**JSONTestSuite**](https://github.com/nst/JSONTestSuite) — Nicolas Seriot's *"Parsing JSON is a
Minefield"* (MIT). The de-facto recognized JSON conformance corpus. Each `test_parsing/` file's prefix is
the fix-independent **oracle**:

- `y_*` — a conforming parser **MUST accept**
- `n_*` — a conforming parser **MUST reject**
- `i_*` — **implementation-defined** (either outcome is acceptable)

## Run it

```bash
# 1) build the json parser + the probe (heavy parsers skipped)
make -C rust SHELL=/bin/bash focus_json
cd rust && PGEN_SYSTEMVERILOG_PARSER_PATH=/nonexistent PGEN_VHDL_PARSER_PATH=/nonexistent \
  PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_PATH=/nonexistent PGEN_RTL_CONST_EXPR_PARSER_PATH=/nonexistent \
  PGEN_RTL_FRONTEND_PARSER_PATH=/nonexistent PGEN_REGEX_PARSER_PATH=/nonexistent \
  cargo build --features generated_parsers,ebnf_dual_run --bin parseability_probe && cd ..

# 2) characterize
PGEN_PARSEABILITY_PROBE=./rust/target/debug/parseability_probe \
  json_corpus_bundle/scripts/run_json_corpus.sh --tsv json_corpus_bundle/results/json_corpus_results.tsv
```

## What it measures

Since json release `1.0.0` (`JSON-RFC8259.3`) the grammar is the whole standard, and the suite is a **gate**
(`make -C rust SHELL=/bin/bash json_conformance_gate`): every `y_` file accepted, every `n_` file refused.

Read with `json` `1.0.0` (2026-12-17), profile `rfc_8259`:

| Files | accepted | refused |
| --- | --- | --- |
| `y_`, 95 | 95 | 0 |
| `n_`, 188 | 0 | 188 |
| `i_`, 35 | 21 | 14 |

No file ends the process, the one with 100,000 opening brackets included.

Beside the suite, `scripts/json_against_reference.py compare --probe parseability_probe --kind values|edited|short` holds the parser against
Python's `json` reader on texts made at random: the same verdict, and the same value read from the tree. It is run before a release of the
parser; no gate runs it.

Until then the grammar was a small subset, and the suite a characterization of its distance (2026-06-08: 81 of 95 and 158 of 188, three
crashes). That reading, with the cause of each difference, is kept:
[`results/characterization.md`](results/characterization.md).
