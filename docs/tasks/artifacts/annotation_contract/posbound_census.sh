#!/usr/bin/env bash
# ANNOTATION-CONTRACT.15 step 3: which shipped grammars hold a return template that references past its branch
# (W_RET_POS_RULE_BOUND) or that names $N on a branch with no sequence (W_RET_BRANCH_NOT_SEQUENCE).
# usage (from the repo root): bash docs/tasks/artifacts/annotation_contract/posbound_census.sh [GRAMMAR ...]
# Debug ast_pipeline, one grammar at a time under the memory guard; the trace is filtered on the fly (json's alone
# is 50 MB). Writes only under rust/target/annotation_contract/posbound/ (ignored).
set -euo pipefail
out=rust/target/annotation_contract/posbound
mkdir -p "$out"
grammars=("$@")
[ ${#grammars[@]} -eq 0 ] && grammars=(ebnf json regex return_annotation rtl_const_expr rtl_frontend semantic_annotation systemverilog_preprocessor vhdl)
for g in "${grammars[@]}"; do
  set +e
  bash scripts/run_with_memory_guard.sh --budget-mb "${PGEN_POSBOUND_BUDGET_MB:-4096}" --timeout-s 900 -- \
    bash -c "rust/target/debug/ast_pipeline grammars/$g.ebnf --generate-parser --trace -o $out/p.rs 2>&1 | grep 'W_RET_' > $out/$g.wret; exit \${PIPESTATUS[0]}" \
    > "$out/$g.guard" 2>&1
  rc=$?
  set -e
  counts=$(grep -o 'W_RET_[A-Z_]*' "$out/$g.wret" | sort | uniq -c | tr -s ' ' | tr '\n' ';' || true)
  echo "$g rc=$rc $counts"
  grep 'W_RET_POS_RULE_BOUND' "$out/$g.wret" | sed 's/.*\[rule=/  rule=/' | cut -c1-200 || true
done
