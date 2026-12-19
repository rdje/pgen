#!/usr/bin/env bash
# ENGINE-UNIVERSAL-SERVICES.165: every family but SystemVerilog and its preprocessor, read by two probes (before, after).
#   bash docs/tasks/artifacts/engine_universal_services/family_tree_sweep/run_all.sh BEFORE_PROBE AFTER_PROBE WORK_DIR
# SystemVerilog and its preprocessor are read by the emission chain (scripts/emission_chain.sh), against its own before-probe.
# Both probes must be built with the features "generated_parsers ebnf_dual_run" (without the second there is no `ebnf`
# adapter, and its rows read as errors). Inputs: the tracked lists and contracts named below; the VHDL corpus
# (stimuli/vhdl/subs, fetched, not tracked) and the PCRE2 compile oracle
# (regex_corpus_bundle/corpus/pcre2/canonical/pcre2_compile_oracle_cases.jsonl, written by
# regex_corpus_bundle/scripts/normalize_pcre2_compile_oracle.py) are local; a run without them says so and stops.
# Prints one FAMILY-TREE-SWEEP line per family and profile; a TSV of every text that moved per family in WORK_DIR.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
[ $# -eq 3 ] || { sed -n 2,3p "$0"; exit 2; }
A=$1 B=$2 W=$3
ORACLE=regex_corpus_bundle/corpus/pcre2/canonical/pcre2_compile_oracle_cases.jsonl
[ -f "$ORACLE" ] || { echo "missing $ORACLE: python3 regex_corpus_bundle/scripts/normalize_pcre2_compile_oracle.py"; exit 2; }
[ -d stimuli/vhdl/subs ] || { echo "missing stimuli/vhdl/subs (the VHDL corpus)"; exit 2; }
mkdir -p "$W"
S=(python3 docs/tasks/artifacts/engine_universal_services/family_tree_sweep/sweep.py --a "$A" --b "$B" --work "$W" --jobs 3)
C=rust/test_data/ast_shape_contract
worst=0
run(){ "${S[@]}" "$@"; rc=$?; [ $rc -gt $worst ] && worst=$rc; }
run --grammar json --profile rfc_8259 --profile rfc_4627 --out "$W/json.tsv" \
    --dir json_corpus_bundle/third_party/upstream/JSONTestSuite/test_parsing --ext .json --samples $C/json_v1.json
mapfile -t LISTS < <(git ls-files 'docs/tasks/artifacts/regex_pcre2_fidelity/*.txt')
run --grammar regex --profile pcre2 --profile relaxed --out "$W/regex.tsv" \
    "${LISTS[@]/#/--lines=}" --oracle-jsonl "$ORACLE" --samples $C/regex_v1.json
run --grammar vhdl --out "$W/vhdl.tsv" --dir stimuli/vhdl/subs --ext .vhd,.vhdl --samples $C/vhdl_v1.json
run --grammar rtl_frontend --out "$W/rtl_frontend.tsv" \
    --samples rust/test_data/grammar_quality/rtl_frontend_generated_parity_contract_v0.json --samples $C/rtl_frontend_v1.json
run --grammar rtl_const_expr --out "$W/rtl_const_expr.tsv" \
    --samples rust/test_data/parse_harness/curated/rtl_const_expr.json --samples $C/rtl_const_expr_v1.json
run --grammar ebnf --out "$W/ebnf.tsv" --dir grammars --ext .ebnf
exit $worst
