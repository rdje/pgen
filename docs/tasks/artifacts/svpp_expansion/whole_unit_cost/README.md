# The tree reader's cost in a whole compile unit

Leaf `SVPP-EXPANSION.9.3`(d) part 3 (`docs/tasks/SVPP-EXPANSION.md`). What the SystemVerilog preprocess → parse
pipeline costs under each reader of the directives: the **stage** (`--expander stage`, the line-oriented scanner, the
default) and the **tree** (`--expander tree`, the expander over the `systemverilog_preprocessor` grammar's AST).

## What is measured

One process per run, the pinned release probe `rust/target/release/parseability_probe`, the lane's own context for
the row (include directories, predefined symbols, unit predecessors). Each run is read three ways from
`/usr/bin/time -l`:

| Reading | What it is | How it behaves on a loaded host |
|---|---|---|
| cpu s | user + system seconds of the process | drifts with the load; the lowest of the rounds is the nearest to a quiet host |
| cycles elapsed | processor cycles the process ran for | close to the seconds, a little steadier |
| instructions retired | machine instructions the process executed | the same to about 1 % from run to run, whatever the load; a count of work, not of time |

The three do not move together: the tree executes more instructions per cycle than the stage does, so a ratio in
instructions is larger than the same ratio in seconds. The time a user waits is the seconds; the instructions say
whether two runs did the same work.

Every row also checks that both readers wrote the same preprocessed bytes (`cmp`), and reads a third run, `bare`: the
SystemVerilog parse of those bytes with no preprocessing. A reader's own share of the pipeline is its run minus the
bare run.

## The files

| File | What it is |
|---|---|
| `row.sh` | one corpus row under one reader; prints the verdict and the three readings |
| `reading.sh` | several rows, several rounds, the readers alternating; writes the table |
| `summarize.py` | the lowest and the median per row and reader, the tree / stage ratios, each reader's share |
| `nesting.sh` | the UVM macro headers wrapped in zero to three more `` `ifndef `` groups, both readers |
| `whole_unit.tsv` | `reading.sh`'s table, five rounds over five rows, sv_2023 |
| `nesting.tsv` | `nesting.sh`'s table, three rounds |
| `whole_unit_after_slice_b.tsv` | the same five rows on a release probe built from the slice-B commit (`PGEN_ROW_PROBE`); its stage and bare rows are the control that holds the two builds equal |
| `nesting_after_slice_b.tsv` | `nesting.sh` on that probe |
| `whole_unit_release_1015.tsv` | the same five rows on the release probe of svpp `1.0.15` (`46e145fe2d63`), five rounds |
| `whole_unit_release_1018.tsv` | the same five rows on the release probe of svpp `1.0.18` (`8f99c99d317f`), five rounds (`ENGINE-UNIVERSAL-SERVICES.121` L5, 2026-11-12) |
| `whole_unit_release_1015_pinmux.tsv` | `pinmux_reg_top.sv` alone on that probe, nine rounds: its seconds were the noisiest of the five |
| `nesting_release_1015.tsv` | `nesting.sh` on that probe |
| `two_readings.sh` | slice B's driver: the tree's two readings of a conditional (read once / parsed whole and re-read) compared row by row, and clocked, in one release test binary of the mini tree |
| `two_readings_clock.tsv` | `two_readings.sh clock`'s rows: the 196-row lane sample and the four nesting files, three rounds |

## Running it

```bash
D=docs/tasks/artifacts/svpp_expansion/whole_unit_cost
$D/reading.sh 5 $D/whole_unit.tsv sv_2023 <repo-relative file> [<file> ...]
python3 $D/summarize.py $D/whole_unit.tsv
$D/nesting.sh 3 $D/nesting.tsv
```

The context rows are a scratch table, `rust/target/svpp93/context_rows.tsv` (one `<file>\t<flag>\t<value>` row per
context argument, rendered from `stimuli/sv/pipeline_context_args.sh context_args`); `PGEN_WHOLE_UNIT_CONTEXT` names
another. Scratch output goes to `rust/target/svpp93/p14` (`PGEN_WHOLE_UNIT_OUT`). `PGEN_ROW_PROBE` names another probe.

Run one reading at a time: the UVM package row peaks at about 6.3 GB.
