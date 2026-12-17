# Conformance

Two banks hold the parser to the standards, and both look in both directions: a text of the language must be accepted, any other text must be
refused.

## 1. The rows written from the standards

`rust/test_data/json_conformance/standard_rows.tsv` has 264 texts, each with the section it comes from and its verdict under each
profile. The verdicts were written from the sentences of RFC 8259, ECMA-404 and RFC 4627, before any parser was asked.

| Section | What its rows ask |
| --- | --- |
| §2 | white space, the six structural characters, what a text is |
| §3 | the three literal names, and their look-alikes |
| §4, §5 | objects and arrays: commas, colons, names that are not strings |
| §6 | numbers: leading zeros, signs, points, exponents, digits of other scripts |
| §7 | strings: each escape, each control character, each malformed `\u` |
| §8.2 | strings that name no Unicode character |
| ECMA-404 §2 | extensions: comments, a text with something after it |

## 2. JSONTestSuite

Nicolas Seriot's suite, *"Parsing JSON is a Minefield"* (MIT), vendored under `json_corpus_bundle/` at the upstream commit `1ef36fa0`. The
name of a file is its verdict: `y_` must be accepted, `n_` must be refused, `i_` is the implementation's choice.

| Files | accepted | refused |
| --- | --- | --- |
| `y_`, 95 | 95 | 0 |
| `n_`, 188 | 0 | 188 |
| `i_`, 35 | 21 | 14 |

No file ends the process, the one with 100,000 opening brackets included.

## Run them

```bash
make -C rust SHELL=/bin/bash json_conformance_gate
```

or one after the other, the suite with a line for each file:

```bash
PGEN_PARSEABILITY_PROBE=./rust/target/debug/parseability_probe \
  json_corpus_bundle/scripts/run_json_corpus.sh --tsv json_corpus_bundle/results/json_corpus_results.tsv
```

## The same value as a second reader

A verdict says nothing about the tree. `json_corpus_bundle/scripts/json_against_reference.py` makes texts at random and reads each twice, with
this parser and with Python's `json` module, its three extra names `NaN`, `Infinity` and `-Infinity` switched off. The verdicts have to agree, and where both accept, the
value written in the tree has to be the one Python reads: the spelling of each number, each string with its escapes resolved, the members in their
order, a repeated name as often as it stands.

```bash
python3 json_corpus_bundle/scripts/json_against_reference.py compare \
  --probe rust/target/debug/parseability_probe --kind values --seed 1 --count 20000
```

`values` are texts built from the rules of the standard, `edited` the same and JSONTestSuite's after a few random edits, `short` a few pieces of the
syntax side by side.

With release `1.0.0`:

```text
JSON-AGAINST-REFERENCE: OK kind=values seed=1 profile=rfc_8259 texts=20000 same_value=20000 both_refuse=0 refused_wrongly=0 accepted_wrongly=0 other_value=0
JSON-AGAINST-REFERENCE: OK kind=values seed=2 profile=rfc_4627 texts=20000 same_value=10127 both_refuse=9873 refused_wrongly=0 accepted_wrongly=0 other_value=0
JSON-AGAINST-REFERENCE: OK kind=edited seed=3 profile=rfc_8259 texts=20000 same_value=2673 both_refuse=17327 refused_wrongly=0 accepted_wrongly=0 other_value=0
JSON-AGAINST-REFERENCE: OK kind=edited seed=4 profile=rfc_4627 texts=20000 same_value=1670 both_refuse=18330 refused_wrongly=0 accepted_wrongly=0 other_value=0
JSON-AGAINST-REFERENCE: OK kind=short seed=5 profile=rfc_8259 texts=20000 same_value=104 both_refuse=19896 refused_wrongly=0 accepted_wrongly=0 other_value=0
JSON-AGAINST-REFERENCE: OK kind=short seed=6 profile=rfc_4627 texts=20000 same_value=27 both_refuse=19973 refused_wrongly=0 accepted_wrongly=0 other_value=0
```

## The `i_` files

The standard leaves these open, and this parser has one answer to each, the same in every release unless the contract says otherwise: numbers
of any size are accepted, strings with lone or inverted surrogate escapes are accepted, and files that are not UTF-8 or that begin with a byte order mark
are refused. [Grammar and Scope](grammar-and-scope.md) gives the reasons.
