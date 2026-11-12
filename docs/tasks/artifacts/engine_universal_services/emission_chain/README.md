# The chain an emission change owes

Leaf `ENGINE-UNIVERSAL-SERVICES.127` (`docs/tasks/ENGINE-UNIVERSAL-SERVICES.md`). The toolbox entry is `TOOLBOX.md`
§1.4c; the book paragraph is *Inside the Parser § What a generator change owes before its commit*; the card is
`docs/knowledge/an-emission-change-owes-the-rederivation-chain.md`.

## The terms

| Term | What it is |
|---|---|
| emission | the text the generator writes: the eleven files of `generated/` (not tracked; the reproducibility baseline tracks each one's digest) |
| emission change | a change to the generator, or to anything else, that moves that text |
| declarations | a JSON file saying what an emission change adds to every artifact: blocks, single lines with their counts, rewordings |
| emission delta | per artifact, whether the old text equals the new one minus the declared material, with each rewording put back, byte for byte |
| identity (of an emission) | that a directory holds the emission a commit pinned: every parser digest of the reproducibility baseline at that commit is the sha256 of one of its files |
| control | a reading the instrument must refuse: one byte changed at three places in a copy of each artifact, outside everything declared |
| re-derivation chain | the release ceremony's driver run on probes built from the new emission: the builds, the family's gates, the library suite, the lanes, the AST sweeps against the previous probe, the tables |
| planned stop | the driver's stop at its step `parse_cost`: the parse-cost baseline names the generated SystemVerilog parser and is re-derived there |
| binding table | `parse_cost_ratchet/entries.tsv`, the rule-entry counts the ratchet binds on |

## What is here

| File | What it is |
|---|---|
| `reread_0213.txt` | `scripts/emission_delta.py` on the change `PGEN-ENGINE-UNIVERSAL-SERVICES-0213` committed, with both identities and the control: BEFORE is the copy of `generated/` taken before that change, held to the baseline at the parent commit; AFTER is `generated/`, held to the baseline in the tree. Its thirteen reading lines equal the first form's (`../l5_speculative_entry/emission_delta_0213.txt`) |
| `commands_0213.txt` | what `scripts/emission_chain.sh` would run with that chain's parameters. The driver's three invocations and the rebaseline's four commands are the ones the chain ran from its scratch scripts |

## The instrument

```bash
python3 -I scripts/emission_delta.py --declarations <file> --before-dir <copy of generated/ from before the change> \
  --before-baseline-rev HEAD --after-baseline --red-control
python3 -I scripts/emission_delta.py --self-test
```

`generated/` is not tracked, so BEFORE is a copy taken before the generator is touched. `--before-baseline-rev`
says which emission that copy is; without it the tool prints that the identity was not asked for. The control is
read only after a reading that holds, by the same run on the same files.

## The launcher

```bash
bash scripts/emission_chain.sh prep --scratch rust/target/<dir> --previous <the last chain's scratch> \
  --declarations <file> --before-dir <copy>
bash scripts/emission_chain.sh run --scratch rust/target/<dir> --previous <the last chain's scratch> \
  --reason "<why the SystemVerilog parser's text moves>" --entries identical|may-move
bash scripts/emission_chain.sh commands run …      # prints, runs nothing
bash scripts/emission_chain.sh --self-test
```

`prep` runs the instrument, checks that the live probes are the previous chain's, and runs the driver's prep.
`run` runs the driver, re-derives the parse-cost baseline at the planned stop, checks the binding table against
`--entries`, and resumes the driver. Every check stops the chain on its own printed verdict.

The launcher has not yet run a whole chain. It is held by its self-test, which drives it against a stand-in driver
(the stops, the rebaseline's verdicts, the resume), and by `commands_0213.txt`.
