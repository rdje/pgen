# A rule method that fails, and the speculative entry

Leaf `ENGINE-UNIVERSAL-SERVICES.121`, lever L5's last item (`docs/tasks/ENGINE-UNIVERSAL-SERVICES.md`), and the
finding it opened and closed in the same commit, leaf `.126` (one parser, one whole parse). The book chapter is
*Embedding and Downstream Integration § Driving A Generated Parser Rule By Rule*.

## The terms

| Term | What it is |
|---|---|
| rule method | `parse_<rule>()`: the public method a generated parser has for each rule of its grammar |
| cursor | the byte the next rule method reads from; `position()` returns it |
| residue | what a rule method that failed leaves changed in the parser: the cursor, facts in the semantic store, entries on the coverage stack |
| speculative entry | a rule method run through `speculate(…)`: if it fails, the parser is put back as it stood |
| whole parse | a call of `parse()`, `parse_from(entry)`, `parse_full()` or `parse_full_from(entry)` |
| emission delta | per generated artifact, what a generator change did to the emitted text |

## What is here

| File | What it is |
|---|---|
| `driven_entry_readings.txt` | the lines `parse_harness_driven_entry_suite` prints. Nine `DRIVEN-ENTRY:` lines: three grammars, three set-ups of the parser; in each, what a failed direct call left and what a failed speculative call left. Fifty-four `PARSER-REUSE:` lines: two whole parses in a row on one parser, and what the second read |
| `declarations_0213.json` | what `PGEN-ENGINE-UNIVERSAL-SERVICES-0213` declares it added to every generated artifact: two blocks with their hashes, three single lines with their counts, one rewording. It is the input of `scripts/emission_delta.py` |
| `emission_delta_0213.txt` | the output of the instrument's first form for `-0213`, eleven artifacts; then its RED control (one byte changed inside the rule method `parse_value` of a copy of `json_parser.rs` reads `rebuilt_equals_before=NO`) and the same pair without the changed byte. The first form was a script in this directory that held the declarations as constants; it is in commit `36cd08a1b`. The tracked tool reads the same thirteen lines from the same pair (`../emission_chain/reread_0213.txt`) |
| `parser_reuse/` | leaf `.126`: a scratch grammar, a stand-alone probe, and its readings before the guard (`readings_before.txt`) and after (`readings_after.txt`) |

## The driven-entry readings

```bash
scripts/engine_mini_tree.sh build
scripts/engine_mini_tree.sh test parse_harness_driven_entry_suite -- --nocapture
```

The suite's first test drives each grammar's generated parser three ways, each on a fresh parser: the failing rule
called directly and then a rule that matches at byte 0 (the control); the failing rule through `speculate` twice
and then the matching rule; the matching rule alone (the reference). It fails unless a speculative failure leaves
cursor 0, 0 facts and no covered rule, returns the direct call's error, and lets the next rule read what the
reference reads.

Its second test runs two whole parses in a row on one parser, in the three orders of `parse_full` and
`parse_full_from`, on a text the grammar accepts and on one it refuses. It fails unless the second is refused by
name and leaves the cursor, the facts, the coverage and `furthest_position` as the first left them.

With an `ast_pipeline` built before `-0213` as the codegen (`PGEN_AST_PIPELINE_BIN`), the suite fails to compile its
probe: ``error[E0599]: no method named `position` ``. That is its RED control.

## The emission delta

```bash
mkdir -p rust/target/emission_before && cp generated/*.rs rust/target/emission_before/   # before the generator change
make -C rust SHELL=/bin/bash regenerate_generated_parsers                                 # after it, under the memory guard
python3 -I scripts/emission_delta.py \
  --declarations docs/tasks/artifacts/engine_universal_services/l5_speculative_entry/declarations_0213.json \
  --before-dir rust/target/emission_before --before-baseline-rev HEAD --after-baseline --red-control
```

For each artifact it finds the declared blocks in the new text (each must be there exactly once) and the declared
single lines (each as often as declared), takes them out, puts the old trace wording back on the reworded lines,
and compares the result with the old artifact byte for byte. It prints one line per artifact and exits 0 only if
every artifact holds and each block is the same text in all of them.

The first form of this check hashed the lines `diff` marks as added. `diff` may attribute either of two identical
`}` lines to an insertion, and it did so differently in five artifacts: two hashes for one text. Rebuilding the old
file asks the question directly.

Since `ENGINE-UNIVERSAL-SERVICES.127` the instrument is `scripts/emission_delta.py` and a change is its
declarations file: another generator change writes its own declarations and copies no script. The tool, its
identity checks, its control and the chain's launcher are described in `../emission_chain/README.md`.

## The parser-reuse probe (`.126`)

```bash
docs/tasks/artifacts/engine_universal_services/l5_speculative_entry/parser_reuse/run.sh [ast_pipeline]
```

It emits the parser of `reuse.ebnf` with the given `ast_pipeline` (the mini tree's by default), builds `main.rs`
against it under `rust/target/parser_reuse_probe/`, and calls `parse_full()` twice on one parser and once on a
fresh one, for an accepted text and a refused one. `readings_before.txt` holds what it printed with the generator
as it was before the guard: the second parse of the accepted text reads `Backtrack at position 2`.
`readings_after.txt` holds what it prints now: the second parse is refused by name.

## The readings files are not in Git

Since 2026-11-18 (`REPO-HYGIENE.3`: generated artifacts stay out of Git) `parser_reuse/readings_before.txt` and
`parser_reuse/readings_after.txt` are local outputs. `parser_reuse/run.sh` writes the second again. The first cannot be written
again without an `ast_pipeline` built before the whole-parse guard, which is not kept. Its lines, for the record: on `ab`, the
second `parse_full()` on one parser returned `Err("Backtrack at position 2")` where a fresh parser returned `Ok((0, 2))`; on
`a(b` the second returned `Err("Backtrack at position 1")`. After the guard the second parse is refused by name: "a second
whole parse on one parser is refused, build a new parser to parse again".
