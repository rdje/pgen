# JSON-RFC8259 — the parser read against the standards

`read_the_rows.py PROBE` gives a built parser the 264 texts of `rust/test_data/json_conformance/standard_rows.tsv` and prints, for each
section of RFC 8259, how many got the verdict the standard gives them. The texts and their verdicts were written by hand from the
sentences of RFC 8259, ECMA-404 (2nd edition) and RFC 4627, never from a parser's answer. Two readers of other makers, Python's `json` and
Node's `JSON.parse`, give the same verdict on every row.

```bash
# a parser from release json 1.0.0 on: both profiles
python3 docs/tasks/artifacts/json_rfc8259/read_the_rows.py rust/target/release/parseability_probe
# a parser from before it, which knows no JSON profile
python3 docs/tasks/artifacts/json_rfc8259/read_the_rows.py PROBE --no-profiles --show
```

`read_json_checker.py PROBE` gives the parser the 36 texts of json.org's `JSON_checker` and one of simplejson. They are not kept here: CPython
carries them in its own test suite, and the script takes them from the Python that runs it. Two names of that set do not say what the
standards say (`fail1`, a string alone; `fail18`, 20 nested arrays); the script's head says how they are read, and why.

The output of both is not kept in Git; the figures that matter stand in `docs/tasks/JSON-RFC8259.md`.
