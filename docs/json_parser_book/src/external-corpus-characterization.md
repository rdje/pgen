# External-Corpus Characterization

Per PGEN's external-corpus doctrine, every parser is proven by **two** independent oracles: the internal
stimuli generator (it manufactures inputs from the grammar) **and** an officially-recognized **external**
corpus (authored independently of the grammar, so it exposes the gap between the grammar and the real
language). For `json` the external corpus is **JSONTestSuite** (Nicolas Seriot, *"Parsing JSON is a
Minefield"*, MIT), vendored under `json_corpus_bundle/`.

## How to reproduce

```bash
PGEN_PARSEABILITY_PROBE=./rust/target/debug/parseability_probe \
  json_corpus_bundle/scripts/run_json_corpus.sh
```

The corpus's filename prefix is the fix-independent oracle: `y_*` must be accepted, `n_*` must be
rejected, `i_*` is implementation-defined.

## Measured (2026-12-16, pinned upstream commit `1ef36fa0`)

| Class | Files | Parser result | Conformance |
| --- | --- | --- | --- |
| `y_` MUST accept | 95 | 81 accept / 14 reject | **81 / 95** |
| `n_` MUST reject | 188 | 163 reject / 25 accept | **163 / 188** |
| `i_` impl-defined | 35 | 26 accept / 9 reject | n/a |
| crashes, timeouts (any class) | — | none | — |

So the simplified grammar is **right on the common JSON core** but diverges from the standard exactly where
[Grammar and Scope](grammar-and-scope.md) says it would:

- **14 `y_` wrongly rejected** — all number-exponent forms (`y_number_0e1`, `…_real_exponent`, …) plus two
  escaped-string cases (`y_string_allowed_escapes`, `y_string_backslash_doublequotes`).
- **25 `n_` wrongly accepted** — 3 leading-zero numbers, 21 invalid strings (raw control chars / bad
  escapes / bad `\u` surrogates), and one form feed as white space.

**What moved since the first reading (2026-06-08: `n_` 158 / 188, three files crashed).** Five documents with a comment in
them are refused now, for example `{"a":"b"}#{}` and `{"a":/*comment*/"b"}`. The grammar never had a comment; until
2026-12-16 every generated parser skipped `#`, `//` and `/* */` whatever its language (ledger `JSON-0001`). The parser skips
the comments a grammar declares with `@comments:`, and `json.ebnf` declares none. And each of the three files that crashed
gets a verdict: the two with 100,000 opening brackets are refused, 500 nested arrays are accepted.

These are **grammar-scope limits, not engine bugs**: the PEG engine faithfully implements `json.ebnf`. The
root-cause analysis is in `json_corpus_bundle/results/characterization.md`. The full per-file results (one line per
corpus file: its name, its class, the parser's verdict, the exit code) are written by the runner,
`json_corpus_bundle/scripts/run_json_corpus.sh --tsv json_corpus_bundle/results/json_corpus_results.tsv`; that table
is a file a command writes, so it is not kept in Git (since 2026-11-19) and is produced again by that command.

## Roadmap

- **`JSON-RFC8259`** (ordered 2026-12-16, next after the release of 2026-12-17) — `json.ebnf` equals RFC 8259 (number exponent, `0|[1-9][0-9]*`,
  escaped-string production, exact whitespace, strict no-trailing). Acceptance metric = re-running this
  characterization (target `y_` 95/95, `n_` 188/188).
- **`EXTERNAL-CORPUS.2b`** — deep nesting is *rejected*, not *crashed*: reached by the engine, see above.
