# The certificate's probes that miss, per rule

Leaf `SV-CORPUS-GRAD.13c.2v.50` (release `1.0.21`), `ENGINE-UNIVERSAL-SERVICES.128`. Written on 2026-11-16, when the release
chain's first run stopped at its certificate sweep: 31 of 32 seeds fully certified, `macro_text_comment_continued` left
UNKNOWN at seed 20.

## Three terms

- The *certificate* reads a grammar at a seed: 40 generated samples, and every rule either proven unreachable or *witnessed*
  by a sample the parser read through it.
- A *probe* is a text the generator writes for a rule the 40 samples left without a witness. It forces the choices on the
  way from the entry rule to that rule and draws the rest.
- A probe *misses* when the parser accepts its text and reads it through other rules. A rule gets a bounded number of probes
  at a seed (ten for the rule above), so a live rule whose probes often miss can be left UNKNOWN at one seed.

## The instruments

- `run.sh <ast_pipeline> <grammar.ebnf> <fresh directory> [first seed] [last seed] [rule to class]` runs the certificate with
  every probe printed, in the release chain's configurations (the base, and the union of `sv_2023` and `verilog_2005`), then
  the table. It creates its directory and removes nothing.
- `probe_table.py [--rule NAME] DIR…` reads stored runs: one row per rule that some run probed three times without a witness
  or that no probe of its own witnessed in some run, and the `CERT-PROBE-MISSES:` line. With `--rule` it classes that rule's
  missed probes by what the sample holds before the rule's text: a `//` comment, or layout only.
- `seed_group_census.py` counts, in every grammar under `grammars/`, the rule alternatives that write an inline choice and a
  repeated or optional group right after it. It reads line by line: a shape written across two lines is not counted.

## Readings (128 seeds each, 0 to 127)

| what was read | probes of the rule | missed | after a `//` comment | after layout only | most misses in one run | base runs fully certified |
|---|---|---|---|---|---|---|
| the released grammar, `1.0.20` (the debug pipeline kept by service `1.1.2`'s chain) | 265 | 117 | 104 | 13 | 9 | 128 of 128 |
| release `1.0.21`'s first build (the debug pipeline its stopped chain kept) | 317 | 151 | 135 | 16 | 10 | 127 of 128 |
| release `1.0.21`'s grammar, the slash first (the sixth candidate, on the mini tree's debug pipeline, before the third chain; the fifth candidate read 176 probes and none missed) | 176 | 0 | 0 | 0 | 0 | 128 of 128 |

- `readings_released_1_0_20.txt`: `CERT-PROBE-CLASSES: rule=macro_text_comment_continued probes=265 witnessed=148 missed_after_a_line_comment=104 missed_after_layout_only=13 missed_otherwise=0`.
- `readings_first_build_1_0_21.txt`: `CERT-PROBE-CLASSES: rule=macro_text_comment_continued probes=317 witnessed=166 missed_after_a_line_comment=135 missed_after_layout_only=16 missed_otherwise=0`.
- `readings_1_0_21.txt`: `CERT-PROBE-CLASSES: rule=macro_text_comment_continued probes=176 witnessed=176 missed_after_a_line_comment=0 missed_after_layout_only=0 missed_otherwise=0`.
- The seed shape, 2026-11-16: `SEED-GROUP-CENSUS: grammars=17 sites=2`. Both sites are this grammar's two heads of a run of macro text.

## What the readings say

- The rule was never dead. Each missed probe parsed; the parser read the forced comment as the text of a `//` comment the
  probe had drawn before it, or as layout where the probe had drawn only comments and white space before it.
- The released grammar missed as large a share. One of its runs found its witness at its tenth and last probe. Its sweep of
  32 seeds read 32 of 32 in its own release chain; that was not a margin.
- With the one-character alternative first in the head, a probe writes `/ ` and the comment, and the parser reads the rule.
- Three rules stand in every table: `group_lexical_line`, `group_lexeme` and `pp_malformed_directive`. No probe of their own
  witnesses them and no run leaves them UNKNOWN: other samples witness them at every seed read here. The release chain's
  steered-generation step says the same of the malformed directive, and the bank pins it (`SV-CORPUS-GRAD.13c.2v.44`).

## The readings files are not in Git

Since 2026-11-18 (`REPO-HYGIENE.3`: generated artifacts stay out of Git) the `readings_*.txt` files this page names are local
outputs. The bundle's runner writes a reading again on the probe you give it. A reading on an older release needs that
release's probe, which is not kept: for those, the totals and rows quoted in this page are the record.

The last line of each reading whose line is quoted nowhere else in this page, as it stood when the file left Git:

- `readings_1_0_21.txt`: `CERT-PROBE-MISSES: logs=128 base_runs=128 base_fully_certified=128 runs_with_a_refused_sample=0 runs_with_probes=256 rules_probed=151 rules_with_three_misses_in_a_run=3 rules_no_probe_witnessed_in_some_run=3 rules_left_unknown=0`
- `readings_first_build_1_0_21.txt`: `CERT-PROBE-MISSES: logs=128 base_runs=128 base_fully_certified=127 runs_with_a_refused_sample=0 runs_with_probes=256 rules_probed=150 rules_with_three_misses_in_a_run=4 rules_no_probe_witnessed_in_some_run=4 rules_left_unknown=1`
- `readings_released_1_0_20.txt`: `CERT-PROBE-MISSES: logs=128 base_runs=128 base_fully_certified=128 runs_with_a_refused_sample=0 runs_with_probes=256 rules_probed=130 rules_with_three_misses_in_a_run=5 rules_no_probe_witnessed_in_some_run=3 rules_left_unknown=0`
