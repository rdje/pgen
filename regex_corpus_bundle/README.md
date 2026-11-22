# regex_corpus_bundle

Repo-ready starter bundle for a **PCRE2-first** regex corpus pipeline.

Included:

- `docs/regex_corpus_plan.md`
- `manifests/upstreams.lock.json`
- `manifests/licenses.json`
- `schemas/regex_case.schema.json`
- `scripts/fetch_regex_corpora.py`
- `scripts/normalize_pcre2_testdata.py`
- `scripts/normalize_pcre2_compile_oracle.py`

Current role in PGEN:

- this bundle is the maintained **PCRE2-first** acquisition/inventory starter for future regex hardening beyond the currently closed `regex` family row
- it does **not** reopen `regex: Done` by itself
- current preflight contract:
  - `make -C rust regex_corpus_bundle_contract_gate`
- current external hardening measurements:
  - `make -C rust regex_pcre2_textsafe_corpus_gate`
  - `make -C rust regex_pcre2_compile_oracle_gate`

## Quick start

```bash
make -C rust regex_corpus_bundle_contract_gate
python3 scripts/fetch_regex_corpora.py --all
make -C rust regex_pcre2_textsafe_corpus_gate
make -C rust regex_pcre2_compile_oracle_gate
```

This fetches the pinned upstream sources, extracts only the relevant subsets, and writes file-level inventories under `corpus/pcre2/`.

**What is in Git, and what is a local output (since 2026-11-19).** In Git: the vendored upstream trees under `third_party/`, the lock file, the schemas and these scripts. Not in Git: everything the scripts write under `corpus/` (the four inventories; the compile-oracle cases, skips and summary). They are derived from the vendored trees with no network, in under a second:

```bash
python3 regex_corpus_bundle/scripts/fetch_regex_corpora.py --inventory-only     # the four inventories
python3 regex_corpus_bundle/scripts/normalize_pcre2_compile_oracle.py        # the compile-oracle cases, skips and summary
```

Both were checked on 2026-11-19 to write the files Git held until then, byte for byte. Since 2026-11-22 the normalizer reads `testinput2` as `pcre2test` reads it (fifteen delimiters, patterns over several lines; a later stage's failure is not a compile error), and asks each pattern under PCRE2's default options, so its files differ from those: 2,309 cases where there were 2,189. The default-option verdicts that are not the expected output's are in `manifests/pcre2_default_option_verdicts.tsv`, an adopted record in Git: `--adopt-default-options` writes it from a `pcre2test` that reproduces the expected output (a deliberate act, run by no gate), and `--verify-default-options` measures it again. `python3 regex_corpus_bundle/scripts/normalize_pcre2_compile_oracle.py --self-test` checks the reader on texts it writes. `scripts/check_corpus_census.sh regex` writes the oracle files itself when they are absent, and compares them with a fresh normalization when they are present.

Implemented case-level normalizers now include:

- PCRE2 text-safe syntax slice from `testdata/testinput*`
- PCRE2 compile-oracle slice from `testdata/testinput2` + `testdata/testoutput2`

The next normalization step is still:

- PHP `ext/pcre/tests/*.phpt`
