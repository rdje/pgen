#!/usr/bin/env bash
# ANNOTATION-CONTRACT.15 step 3: which shipped grammars hold a return template that references past its branch
# (W_RET_POS_RULE_BOUND) or that names $N on a branch with no sequence (W_RET_BRANCH_NOT_SEQUENCE).
# usage (from the repo root): bash docs/tasks/artifacts/annotation_contract/posbound_census.sh [GRAMMAR ...]
# Debug ast_pipeline, one grammar at a time under the memory guard; the trace is filtered on the fly (json's alone
# is 50 MB). Writes only under rust/target/annotation_contract/posbound/ (ignored).
# Every grep reads text with -a: regex's trace holds bytes that are not UTF-8, and without -a GNU grep prints no line,
# only "binary file matches" on standard error (found 2026-12-22, when regex first read as having no warning).
# The validator's lines are trace level Low, so the trace runs at PGEN_TRACE_VERBOSITY=low: json's falls from 50 MB to
# 17.7 MB with the same row (4 W_RET_BRANCH_NOT_SEQUENCE). systemverilog is not in the default list: name it
# (`posbound_census.sh systemverilog`, measured 459 s and 1,797 MB, a 2.8 GB trace, all 1,055 rows `up to $1`).
set -euo pipefail
out=rust/target/annotation_contract/posbound
mkdir -p "$out"
grammars=("$@")
[ ${#grammars[@]} -eq 0 ] && grammars=(ebnf json regex return_annotation rtl_const_expr rtl_frontend semantic_annotation systemverilog_preprocessor vhdl)
for g in "${grammars[@]}"; do
  set +e
  bash scripts/run_with_memory_guard.sh --budget-mb "${PGEN_POSBOUND_BUDGET_MB:-4096}" --timeout-s 900 -- \
    bash -c "PGEN_TRACE_VERBOSITY=low rust/target/debug/ast_pipeline grammars/$g.ebnf --generate-parser --trace -o $out/p.rs 2>&1 | LC_ALL=C grep -a 'W_RET_' > $out/$g.wret; exit \${PIPESTATUS[0]}" \
    > "$out/$g.guard" 2>&1
  rc=$?
  set -e
  counts=$(LC_ALL=C grep -ao 'W_RET_[A-Z_]*' "$out/$g.wret" | sort | uniq -c | tr -s ' ' | tr '\n' ';' || true)
  echo "$g rc=$rc $counts"
  if grep -qi 'binary file' "$out/$g.guard"; then echo "  $g: a grep read binary input; this row is not measured"; fi
  LC_ALL=C grep -a 'W_RET_POS_RULE_BOUND' "$out/$g.wret" | sed 's/.*\[rule=/  rule=/' | cut -c1-200 || true
done
