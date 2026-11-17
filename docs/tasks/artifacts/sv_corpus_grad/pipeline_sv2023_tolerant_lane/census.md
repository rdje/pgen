# The sv_2023 × sv_2023_tolerant census of the preprocess→parse lane (SV-CORPUS-GRAD.43)

> DERIVED. Re-run: `python3 docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_lane/census.py --other sv_2023_tolerant`; `--check` re-derives and diffs.

Both readings run the SAME rows — every `.sv` / `.svh` / `.v` file under `stimuli/sv/subs` plus the folded `uvm-core` tree — through `parseability_probe --parse systemverilog <file> --profile <edition> --preprocess <the file's derived context> --lib-in <the reading's own library>`, with the same binary and the same context; only `--profile` differs (the library pass included). The tolerant profile is OPT-IN (`docs/decisions/project_sv_opt_in_tolerance_profile.md`): the primary reading stays `sv_2017`, the verdict-coverage tuple is defined over it, and this census moves no tuple.

## Instrument identity

> Re-hash the rows; if any differs, this census no longer describes your tree — re-run it, never quote it.

| input | repo-root-relative path | sha256 |
|---|---|---|
| parse binary | `rust/target/release/parseability_probe` | `675d1ee20713224895194a5a527560eb3b6d81aa6bb17f13a6a4d963244a9d76` |
| grammar raw ast | `grammars/systemverilog.ebnf` | `e880d4d69928f48d2241c644b461285015741317a849009b39c92cd4da9779d6` |
| sv_2023 pipeline results | `stimuli/sv/characterization/pipeline_results_sv2023.tsv` | `5789089b93395fe7ac5781769df0b2fca1e2b7b0fb7f720e4c54f2bfab148181` |
| sv_2023 library pass dump | `stimuli/sv/characterization/pipeline_library_sv2023.tsv` | `82cf10d0fca104dde7f16fbbb33aeb9f65ad318b2fd3c70db56db4de84a22560` |
| sv_2023_tolerant pipeline results | `stimuli/sv/characterization/pipeline_results_sv2023_tolerant.tsv` | `8916629494a74a43ec8b591d0283581e6fb33b62e5a9f2fe09f1e544986efe15` |
| sv_2023_tolerant library pass dump | `stimuli/sv/characterization/pipeline_library_sv2023_tolerant.tsv` | `057272b05cdf46d3b9efe1e48471fe1ad414862f205835e1f6f4dc44601b1315` |
| unit membership (both readings, byte-identical) | `stimuli/sv/characterization/pipeline_library_members_sv2023_tolerant.tsv` | `acac7a118b3cfe26a207b0d1bf64e5758093b730c825a75122d3c7fb1b6c3c6c` |
| sv_2017 re-adjudication table | `stimuli/sv/characterization/pipeline_readjudication.tsv` | `0c4e19521f3f1f16ffbe54f77d87aaa33cae8ba49f0731e4d25ad207803ba2be` |
| sv_2023 answer key | `stimuli/sv/characterization/adjudication_manifest_sv2023.tsv` | `b5c6488e3ea462235f2697cc579a401457814506e747ebfb41a555a4abab7a0d` |

The tolerant run's own parameters (its provenance sidecar): `timeout_s=600` `jobs=3` `files=16336`.

## The per-file matrix

| reading | `pass` | `fail` | `pp_fail` | `timeout` | `crash` |
|---|---:|---:|---:|---:|---:|
| `sv_2023` | 12740 | 3055 | 541 | 0 | 0 |
| `sv_2023_tolerant` | 12762 | 3041 | 533 | 0 | 0 |

Rows joined: **16336**; only in the sv_2023 reading: **0**; only in the sv_2023_tolerant reading: **0** (a non-zero here is a population breach, not a verdict).

| cell | rows | meaning |
|---|---:|---|
| `both_pass` | 12740 | parses under both profiles |
| `both_nonpass` | 3574 | parses under neither |
| `tolerant_only_pass` | 22 | text the standard does not derive and the opt-in tolerance profile accepts — the closed list of tool tolerances at work |
| `2023_only_pass` | 0 | the SUPERSET broken: `sv_2023` accepts it and the tolerant profile does not — must stay 0 |

### Status pairs (sv_2023, sv_2023_tolerant)

| sv_2023 | sv_2023_tolerant | rows |
|---|---|---:|
| `pass` | `pass` | 12740 |
| `fail` | `fail` | 3037 |
| `pp_fail` | `pp_fail` | 533 |
| `fail` | `pass` | 18 |
| `pp_fail` | `fail` | 4 |
| `pp_fail` | `pass` | 4 |

### Every row whose verdict differs

| cell | suite | rows |
|---|---|---:|
| `tolerant_only_pass` | `Surelog` | 2 |
| `tolerant_only_pass` | `opentitan` | 13 |
| `tolerant_only_pass` | `sv2v` | 1 |
| `tolerant_only_pass` | `verilator` | 6 |

The stop is the REJECTING reading's own origin and the source line there; the 2017 re-adjudication verdict and the 2023 key's ruling ride beside it.

| cell | suite | relpath | stop (origin) | text at the stop | 2017 re-adjudication | 2023 key |
|---|---|---|---|---|---|---|
| `tolerant_only_pass` | `Surelog` | `tests/ForeachSquare/dut.sv` | `dut.sv:7:32` | `foreach(array[i][j])` | `must_reject:match_under_expansion` | `must_reject / match` |
| `tolerant_only_pass` | `Surelog` | `tests/SynthForeach/dut.sv` | `dut.sv:4:31` | `foreach(data[i][j])` | `must_reject:match_under_expansion` | `must_reject / match` |
| `tolerant_only_pass` | `opentitan` | `hw/dv/sv/cip_lib/cip_base_pkg.sv` | `cip_base_vseq__tl_errors.svh:8: the formal argument list continues on the next line �` | - | `chained:accepted_under_expansion` | `chained_only / deferred:chained_only` |
| `tolerant_only_pass` | `opentitan` | `hw/dv/sv/sec_cm/sec_cm_pkg.sv` | `sec_cm_base_if_proxy.sv:21:46` | `pure virtual task automatic inject_fault();` | `chained:hollow` | `chained_must_accept / deferred:chained_only` |
| `tolerant_only_pass` | `opentitan` | `hw/dv/sv/tl_agent/tl_agent_pkg.sv` | `tl_seq_item.sv:190:18` | `extern function automatic logic [DataWidth-1:0] get_written_data();` | `chained:hollow` | `chained_must_accept / deferred:chained_only` |
| `tolerant_only_pass` | `opentitan` | `hw/ip/adc_ctrl/dv/env/adc_ctrl_env_pkg.sv` | `adc_ctrl_env_var_filter_cfg.sv:64:1` | `solve max_val, min_val, apply_max_v before filter_cfg[channel][filter].min_v;` | `chained:hollow` | `chained_must_accept / deferred:chained_only` |
| `tolerant_only_pass` | `opentitan` | `hw/ip/sysrst_ctrl/dv/env/sysrst_ctrl_env_pkg.sv` | `sysrst_ctrl_in_out_inverted_vseq.sv:49:39` | `key0_inXval: cross cp_key0_in, cfg.vif.key0_in;` | `chained:hollow` | `chained_must_accept / deferred:chained_only` |
| `tolerant_only_pass` | `opentitan` | `hw/ip_templates/flash_ctrl/dv/env/flash_ctrl_env_pkg.sv` | `flash_otf_read_entry.sv:129:30` | `foreach (prv_read[i][j]) begin` | `must_reject:match_under_expansion` | `must_accept / divergence:explained_svpp_include` |
| `tolerant_only_pass` | `opentitan` | `hw/ip_templates/flash_ctrl/dv/env/flash_ctrl_scoreboard.sv` | `flash_ctrl_scoreboard.sv:106:49` | `foreach (cfg.flash_ctrl_vif.hazard[i][j]) begin` | `-` | `no_unit / deferred:no_unit` |
| `tolerant_only_pass` | `opentitan` | `hw/top_earlgrey/ip_autogen/flash_ctrl/dv/env/flash_ctrl_env_pkg.sv` | `flash_otf_read_entry.sv:129:30` | `foreach (prv_read[i][j]) begin` | `must_reject:match_under_expansion` | `must_accept / divergence:explained_svpp_include` |
| `tolerant_only_pass` | `opentitan` | `hw/top_earlgrey/ip_autogen/flash_ctrl/dv/env/flash_ctrl_scoreboard.sv` | `flash_ctrl_scoreboard.sv:106:49` | `foreach (cfg.flash_ctrl_vif.hazard[i][j]) begin` | `chained:unreached_in_unit` | `chained_must_accept / deferred:chained_only` |
| `tolerant_only_pass` | `opentitan` | `hw/top_englishbreakfast/ip_autogen/flash_ctrl/dv/env/flash_ctrl_env_pkg.sv` | `flash_otf_read_entry.sv:129:30` | `foreach (prv_read[i][j]) begin` | `must_reject:match_under_expansion` | `must_accept / divergence:explained_svpp_include` |
| `tolerant_only_pass` | `opentitan` | `hw/top_englishbreakfast/ip_autogen/flash_ctrl/dv/env/flash_ctrl_scoreboard.sv` | `flash_ctrl_scoreboard.sv:106:49` | `foreach (cfg.flash_ctrl_vif.hazard[i][j]) begin` | `chained:unreached_in_unit` | `chained_must_accept / deferred:chained_only` |
| `tolerant_only_pass` | `opentitan` | `hw/vendor/lowrisc_ibex/dv/uvm/core_ibex/fcov/core_ibex_fcov_if.sv` | `core_ibex_fcov_if.sv:668:52` | `misaligned_insn_bus_err_cross: cross id_stage_i.instr_fetch_err_i,` | `chained:rejects_own_file` | `chained_must_accept / deferred:chained_only` |
| `tolerant_only_pass` | `opentitan` | `hw/vendor/lowrisc_ibex/dv/uvm/core_ibex/fcov/core_ibex_pmp_fcov_if.sv` | `core_ibex_pmp_fcov_if.sv:478:79` | `cross pmp_region_priv_bits, pmp_region_priv_bits_wr, csr_pmp_mseccfg.rlb iff` | `chained:rejects_own_file` | `chained_must_accept / deferred:chained_only` |
| `tolerant_only_pass` | `sv2v` | `test/core/dimensions.v` | `dimensions.v:13: the formal argument list continues on the next line — IEEE 1800-2023 §22.2: "Unless s` | - | `-` | `out_of_scope_with_cause:v2005_profile_lane / deferred:v2005_profile_lane` |
| `tolerant_only_pass` | `verilator` | `test_regress/t/t_array_pattern_concat.v` | `t_array_pattern_concat.v:8: the formal argument list continues on the next line — IEEE 1800-2` | - | `corroborated` | `out_of_scope_with_cause / deferred:svpp_owned` |
| `tolerant_only_pass` | `verilator` | `test_regress/t/t_foreach_array.v` | `t_foreach_array.v:64:44` | `foreach (queue[i]) foreach (queue[i][j]) exp_count_que++;` | `must_reject:match_under_expansion` | `must_reject / match` |
| `tolerant_only_pass` | `verilator` | `test_regress/t/t_foreach_nested.v` | `t_foreach_nested.v:14:31` | `foreach(this.foo.x[i][j])` | `must_reject:match_under_expansion` | `must_reject / match` |
| `tolerant_only_pass` | `verilator` | `test_regress/t/t_property_until.v` | `t_property_until.v:8: the formal argument list continues on the next line — IEEE 1800-2023 §` | - | `corroborated` | `out_of_scope_with_cause / deferred:svpp_owned` |
| `tolerant_only_pass` | `verilator` | `test_regress/t/t_randomize_array.v` | `t_randomize_array.v:51:36` | `foreach (unpacked_array[i][j]) begin` | `must_reject:match_under_expansion` | `out_of_scope_with_cause / deferred:svpp_owned` |
| `tolerant_only_pass` | `verilator` | `test_regress/t/t_randomize_solve_before_foreach.v` | `t_randomize_solve_before_foreach.v:40:26` | `foreach (data[i]) {` | `must_reject:match_under_expansion` | `out_of_scope_with_cause / deferred:svpp_owned` |

## The library pass

Package files joined: **407**; only in one reading: **0**. Packages published: **277** under `sv_2023`, **283** under `sv_2023_tolerant`.

| cell | package files |
|---|---:|
| `both_pass` | 381 |
| `both_nonpass` | 18 |
| `tolerant_only_pass` | 8 |
| `2023_only_pass` | 0 |

Published under `sv_2023_tolerant` only: `adc_ctrl_env_pkg` `cip_base_pkg` `flash_ctrl_env_pkg` `sec_cm_pkg` `sysrst_ctrl_env_pkg` `tl_agent_pkg`.

Published under `sv_2023` only: (none).

| cell | suite | package file | packages | stop (origin) | text at the stop |
|---|---|---|---|---|---|
| `tolerant_only_pass` | `opentitan` | `hw/dv/sv/cip_lib/cip_base_pkg.sv` | `cip_base_pkg` | `openti` | - |
| `tolerant_only_pass` | `opentitan` | `hw/dv/sv/sec_cm/sec_cm_pkg.sv` | `sec_cm_pkg` | `sec_cm_base_if_proxy.sv:21:46` | `pure virtual task automatic inject_fault();` |
| `tolerant_only_pass` | `opentitan` | `hw/dv/sv/tl_agent/tl_agent_pkg.sv` | `tl_agent_pkg` | `tl_seq_item.sv:190:18` | `extern function automatic logic [DataWidth-1:0] get_written_data();` |
| `tolerant_only_pass` | `opentitan` | `hw/ip/adc_ctrl/dv/env/adc_ctrl_env_pkg.sv` | `adc_ctrl_env_pkg` | `adc_ctrl_env_var_filter_cfg.sv:64:1` | `solve max_val, min_val, apply_max_v before filter_cfg[channel][filter].min_v;` |
| `tolerant_only_pass` | `opentitan` | `hw/ip/sysrst_ctrl/dv/env/sysrst_ctrl_env_pkg.sv` | `sysrst_ctrl_env_pkg` | `sysrst_ctrl_in_out_inverted_vseq.sv:49:39` | `key0_inXval: cross cp_key0_in, cfg.vif.key0_in;` |
| `tolerant_only_pass` | `opentitan` | `hw/ip_templates/flash_ctrl/dv/env/flash_ctrl_env_pkg.sv` | `flash_ctrl_env_pkg` | `flash_otf_read_entry.sv:129:30` | `foreach (prv_read[i][j]) begin` |
| `tolerant_only_pass` | `opentitan` | `hw/top_earlgrey/ip_autogen/flash_ctrl/dv/env/flash_ctrl_env_pkg.sv` | `flash_ctrl_env_pkg` | `flash_otf_read_entry.sv:129:30` | `foreach (prv_read[i][j]) begin` |
| `tolerant_only_pass` | `opentitan` | `hw/top_englishbreakfast/ip_autogen/flash_ctrl/dv/env/flash_ctrl_env_pkg.sv` | `flash_ctrl_env_pkg` | `flash_otf_read_entry.sv:129:30` | `foreach (prv_read[i][j]) begin` |

## The unit reading

A member file's verdict under the pipeline is its package unit's (`SVPP-EXPANSION.6d.2`). Of the rows the tracked 2017 re-adjudication reads:

| 2017 reading | rows | under `sv_2023_tolerant` |
|---|---:|---|
| `unreached_in_unit` | 261 | **261** are included by a unit that PASSES — reached |
| `accepted_in_unit` | 1492 | **0** have no passing unit — a regression candidate |

The members the tolerant reading reaches, by the passing unit that includes them (the per-member rows are in `census.tsv`, kind `member`):

| suite | unit (package file) | members reached |
|---|---|---:|
| `opentitan` | `hw/top_earlgrey/ip_autogen/flash_ctrl/dv/env/flash_ctrl_env_pkg.sv` | 76 |
| `opentitan` | `hw/top_englishbreakfast/ip_autogen/flash_ctrl/dv/env/flash_ctrl_env_pkg.sv` | 76 |
| `opentitan` | `hw/ip/sysrst_ctrl/dv/env/sysrst_ctrl_env_pkg.sv` | 22 |
| `opentitan` | `hw/ip/adc_ctrl/dv/env/adc_ctrl_env_pkg.sv` | 21 |
| `opentitan` | `hw/top_darjeeling/ip_autogen/rstmgr/dv/env/rstmgr_env_pkg.sv` | 17 |
| `opentitan` | `hw/top_earlgrey/ip_autogen/rstmgr/dv/env/rstmgr_env_pkg.sv` | 17 |
| `opentitan` | `hw/top_englishbreakfast/ip_autogen/rstmgr/dv/env/rstmgr_env_pkg.sv` | 17 |
| `opentitan` | `hw/dv/sv/tl_agent/tl_agent_pkg.sv` | 15 |
