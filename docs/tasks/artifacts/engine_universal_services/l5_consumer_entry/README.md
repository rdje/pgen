# What it costs a consumer to enter a grammar one rule at a time

Leaf `ENGINE-UNIVERSAL-SERVICES.121`, lever L5 (`docs/tasks/ENGINE-UNIVERSAL-SERVICES.md`). The SystemVerilog
expander does not parse a file through the preprocessor grammar's entry rule. It calls the generated method of one
rule, `pp_item`, once per item, and reads each node as it comes. This directory measures what that way of entering
the grammar costs, and what one candidate lever would give back.

## The terms

| Term | What it is |
|---|---|
| protocol form | a rule's generated method, `parse_<rule>`: the parse logic inside a frame (recursion guard, entry counter, coverage, trace scope, memo) |
| fused form | the same parse logic with the frame removed, `cascade_match_<rule>` and `cascade_build_<rule>` |
| plan sub-root | a fused rule that something outside the fused graph calls. Its method switches to the fused form when nothing observes the frame; it has an orchestrator, `cascade_<rule>`, that returns the node |
| plan-internal rule | a fused rule only fused rules call. It has no orchestrator, and its method has no switch: called directly, it runs the protocol form |
| `file` | the entry rule called once on the whole file (`parse()`) |
| `items` | `pp_item` called once per item, as the expander's loop calls it (`parse_items`) |

`pp_item` is plan-internal. So a consumer that calls it directly runs its body, and every internal rule below it,
in the protocol form, down to the first sub-root.

## What is measured

Two release test binaries of the mini tree (`scripts/engine_mini_tree.sh`), built from one source tree by
`build_pair.sh`. They differ only in the generated preprocessor parser:

| Binary | Parser |
|---|---|
| `base` | the tracked grammar's emission. The script first holds it byte-identical to `generated/systemverilog_preprocessor_parser.rs` |
| `sub` | the tracked grammar plus `consumer_entries.ebnf.fragment`: one rule that is never entered and that references `pp_item`, `pp_group_item`, `pp_if_keyword`, `if_condition` and `conditional_tail` from outside the fused graph. That makes each of the five a plan sub-root |

`sub` is a pricing device. It is not a proposed grammar change.

`entry_clock.sh` runs the harness reading `clock_entry` (`rust/src/families/systemverilog/expander/harness.rs`, test
code only) in each binary under each mode, one process per reading, and reads each process three ways from
`/usr/bin/time -l`: cpu seconds, cycles elapsed, instructions retired. Instructions repeat to well under 1 % on a
loaded host; they count work, not time. Each run also prints how many files tiled and how many items it read, so two
modes that read the files differently would show.

## The files

| File | What it is |
|---|---|
| `consumer_entries.ebnf.fragment` | the rule `build_pair.sh` appends to a scratch copy of the grammar |
| `build_pair.sh` | emits both parsers, checks the control, builds both binaries under the guard, puts the mini tree's parser back |
| `entry_clock.sh` | the clock: rounds × binaries × modes |
| `entry_clock_startup.tsv` | the clock on an empty list: what a run costs before it parses anything |
| `entry_clock_plain.tsv` | OpenTitan `pinmux_reg_top.sv`, 42,192 lines with no directive of its own |
| `entry_clock_uvm_macros.tsv` | the sixteen UVM macro headers, 283,414 bytes of defines and conditionals |
| `entry_clock_uvm_src.tsv` | every `.sv` and `.svh` under the UVM library's `src`, 170 files, 2,743,148 bytes |
| `context_clock.txt` | `two_readings.sh clock` (the tree reader alone, in the lane's context) in each binary, on the five whole-unit rows and the 196-row lane sample |
| `pinmux_rule_entries.tsv` | every rule's entry count for the preprocessor parse of `pinmux_reg_top.sv` (`--dump-rule-entry-counts-json`) |
| `uvm_macros_rule_entries.tsv` | the same for the sixteen UVM macro headers |
| `make_guard_grammar.py` | writes the trial grammar: `pp_item`'s sixteen directive alternatives behind one lookahead |
| `directive_guard.ebnf.patch` | that trial grammar as a patch against the tracked grammar. Not applied to `grammars/` |
| `build_candidate.sh` | one more test binary from a patched grammar, beside `base` and from the same source tree |
| `guard_digests.tsv` | the digest of every item's kind and body: base and guard, `file` and `items`, four profiles, the three lists and the 12,308-row corpus sample |
| `guard_clock_plain.tsv`, `guard_clock_uvm_macros.tsv`, `guard_clock_uvm_src.tsv` | the clock, base against guard |
| `guard_context_clock.txt` | the tree reader alone in the lane's context, base against guard |
| `make_fragment_grammar.py` | writes the second trial grammar: the guard, plus the layout before a macro body's fragment read once |
| `fragment_layout.ebnf.patch` | that grammar as a patch against the tracked one. Not applied to `grammars/` |
| `fragment_digests.tsv` | the digests, base against the second trial grammar |
| `three_clock_plain.tsv`, `three_clock_uvm_macros.tsv`, `three_clock_uvm_src.tsv` | the clock on the three parsers in one run: tracked, guard, both findings |
| `three_clock_no_backtick.tsv` | the same on an 80,000-line file with no backtick, where the three parsers run the same rules |
| `fragment_context_clock.txt` | the tree reader alone in the lane's context, base against both findings |
| `four_clock_plain.tsv`, `four_clock_uvm_macros.tsv`, `four_clock_uvm_src.tsv` | the clock on four parsers in one run: `1.0.14`, both findings, both with every follow restriction removed, and the `1.0.15` release parser (findings 1 to 3 on the L6 engine) |
| `release_parser_digests.tsv` | the digests, `1.0.14` against the `1.0.15` release parser: 16 cells |
| `release_parser_context_clock.txt` | the tree reader alone in the lane's context, `1.0.14` against the `1.0.15` release parser |

## Running it

```bash
D=docs/tasks/artifacts/engine_universal_services/l5_consumer_entry
S=rust/target/svpp93/l5
$D/build_pair.sh
find stimuli/sv/uvm/uvm-core-2020.3.1/src -type f \( -name '*.sv' -o -name '*.svh' \) | sort >$S/uvm_src.list
$D/entry_clock.sh 3 $S/entry_uvm_src.tsv sv_2023 "$PWD/$S/uvm_src.list" 3 base="$PWD/$S/base_bin" sub="$PWD/$S/sub_bin"
```

A candidate grammar is one more binary, compared with `base`:

```bash
$D/build_candidate.sh guard $D/directive_guard.ebnf.patch
PGEN_SVPP_ENTRY_DIGEST=1 $D/entry_clock.sh 1 $S/digest.tsv sv_2023 "$PWD/$S/uvm_src.list" 1 base="$PWD/$S/base_bin" guard="$PWD/$S/guard_bin"
```

With `PGEN_SVPP_ENTRY_DIGEST=1` each run also prints a digest of every item's kind and body. Read the digests before a
price: two readings can tile the same files with the same item counts and hold different values. A digest run does extra
work, so it is not a clocked run. `build_pair.sh` records a stamp of the Rust sources it built from, and
`build_candidate.sh` refuses another tree.

The list and the binaries are named by absolute path, because the clock runs from the mini tree. The list's own rows
are repo-relative under `stimuli/`. The third argument after the list is the number of passes over the list in one
process; the first is the number of rounds. Each build peaks at about 6.2 GB, so the script runs them one after the
other.
