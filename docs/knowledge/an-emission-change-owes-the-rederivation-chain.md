---
id: an-emission-change-owes-the-rederivation-chain
topic: release-and-ops
title: A generator change that moves the generated SystemVerilog parser's text owes the whole re-derivation chain before its commit — price it, batch it, and launch it with the tracked launcher
answers:
  - "why can I not commit a small generator change"
  - "PARSE-COST-RATCHET and PIPELINE-LANE-CURRENCY are red after I regenerated the parsers"
  - "how long does an engine emission change take to verify"
  - "how do I run the chain for an emission change"
  - "should two emission fixes be two commits"
  - "the chain stopped at parse_cost — is that a failure"
  - "what is the previous directory of the next chain"
tags: [process, codegen, emission, ceremony, cost]
date: 2026-11-12
provenance: ENGINE-UNIVERSAL-SERVICES.127 (PGEN-ENGINE-UNIVERSAL-SERVICES-0214), from the chain of PGEN-ENGINE-UNIVERSAL-SERVICES-0213
reverify: "bash scripts/emission_chain.sh --self-test   # EMISSION-CHAIN-SELF-TEST: pass=N fail=0; and: python3 scripts/svpp_ceremony_durations.py estimate"
---

# An emission change owes the re-derivation chain

**What happened.** `PGEN-ENGINE-UNIVERSAL-SERVICES-0213` added 75 lines to every generated parser (two blocks of 47
and 24 lines, four single lines), reworded one trace line and changed no rule body. Two pre-commit doctrines went red:
`PARSE-COST-RATCHET` and `PIPELINE-LANE-CURRENCY` each hold the digest of `generated/systemverilog_parser.rs`, and the
published lane reports name the probe built from it. The commit had to wait for the probes to be rebuilt and every
corpus reading to be taken again: 4 h 46 min. A second emission defect found on the way (`.126`) had been opened as
its own leaf; committed apart it would have cost a second chain.

**The rule.**

1. *Price it first.* Any change to `rust/src/ast_pipeline/ast_based_generator.rs`, or to anything else that moves the
   text of `generated/systemverilog_parser.rs`, costs the chain, however small. `python3
   scripts/svpp_ceremony_durations.py estimate` prints what the recorded runs took.
2. *Batch.* Every emission change found together goes into one chain and one commit. Each keeps its own leaf and its
   own acceptance checklist.
3. *Prove the emission before the chain.* Copy `generated/*.rs` aside before touching the generator. After the change:
   `make -C rust SHELL=/bin/bash regenerate_generated_parsers`, the reproducibility gate's `--rebaseline`, then write
   the change's declarations (the blocks, single lines and rewordings it adds) and let `scripts/emission_chain.sh prep`
   run `scripts/emission_delta.py` with both identities and its control. A change that rewrites rule bodies cannot be
   declared; it says so with `--undeclared-delta`, and the chain's AST sweeps are then its only evidence.
4. *Launch with the tracked launcher.* `scripts/emission_chain.sh prep`, then `run --reason … --entries
   identical|may-move`. The driver stops at `parse_cost` by design (the baseline names the generated parser); the
   launcher re-derives the baseline, checks the binding table against the declaration, and resumes. `--previous` is
   the last chain's scratch directory, which a disk census therefore keeps.
5. *While it runs:* no edit under `grammars/` or `rust/src`, no tracked-document edit, no commit. Use the wait to check
   every sentence of the drafted leaf text against a log on disk.
6. *After it:* `scripts/svpp_ceremony_durations.py record <scratch> --release <last release>-engine-NNNN`. The svpp
   book renders its durations block from the table when it is built (since `PGEN-REPO-HYGIENE-0070`).

**Why the chain is not shortened for a change that claims identity.** The three AST sweeps took 165 s of the 4 h 46
min, after a 25 min build. The rest re-reads the lanes, the family's gates and the tables on the new probes. Those
reports name the probe's digest, and a published reading is printed by the probe it names. Whether the sweeps imply
any of them has not been established, and nothing here claims it.

**What the first chain's own scripts got wrong.** They were scratch files holding that change's constants, and none of
their checks stopped anything: the previous binaries' verify read a breach at prep and the chain went on, and a moved
binding table would have been one more printed line. The launcher refuses live probes that are not the previous
chain's (prep copies them as the BEFORE of every sweep) and stops on each verdict. Its control and both identities are
verbs of the emission instrument, so a control cannot be run with another form of the script on another emission.

Related: [prove-a-generator-change-by-rebuilding-the-old-file](prove-a-generator-change-by-rebuilding-the-old-file.md),
[a-rule-method-that-fails-is-put-back-by-its-caller](a-rule-method-that-fails-is-put-back-by-its-caller.md).
