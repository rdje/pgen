# The svpp dropped-text census

`SV-CORPUS-GRAD.13c.2v.35`. Which comments on a directive's line are in no string of the
`systemverilog_preprocessor` tree.

- **What it does.** `census.py` writes 22 short directive texts, each with a numbered block comment
  (`/*cN*/`) in every gap between its tokens and a line comment (`//eN`) at each line end. It parses
  each with the probe, reads the tree the probe dumps, and lists the markers found in no string of it.
- **Run.** `python3 docs/tasks/artifacts/sv_corpus_grad/svpp_dropped_text_census/census.py --probe rust/target/release/parseability_probe --profile sv_2017`
  (also `sv_2023`, `sv_2023_tolerant`, `verilog_2005`). The work files go under `rust/target/svpp_dropped_text_census/`.
- **Read.** One line per case, then `SVPP-DROPPED-TEXT-CENSUS-TOTAL: profile=… parsed=… refused=… markers=… missing=… cases_missing=…`.
  A case the profile refuses is counted and judged by nothing here.
- **`--check`** exits 1 when a parsed case misses a marker. It is the form a gate takes once the
  release that holds every comment has shipped; on release `1.0.16` it fails by design.
- **What it does not measure.** Text other than comments, and the corpus. The round trip from the
  tree back to the source bytes, owed with the fix, measures both.
