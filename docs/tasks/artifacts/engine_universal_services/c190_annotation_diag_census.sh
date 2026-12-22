#!/usr/bin/env bash
# ENGINE-UNIVERSAL-SERVICES.190: how many error- and warning-class annotation diagnostics each shipped grammar prints
# when its parser is generated, in the default mode and in strict mode (PGEN_STRICT_ANNOTATION_VALIDATION=1).
# usage (from the repo root): bash docs/tasks/artifacts/engine_universal_services/c190_annotation_diag_census.sh [GRAMMAR ...]
# Debug ast_pipeline under --trace, one run at a time under the memory guard. The trace is filtered on the fly (regex's
# is 3.9 GB) with grep -a, because regex's trace holds bytes that are not UTF-8. Writes only under rust/target/eus190/.
set -euo pipefail
out=rust/target/eus190
mkdir -p "$out"
grammars=("$@")
[ ${#grammars[@]} -eq 0 ] && grammars=(ebnf json regex return_annotation rtl_const_expr rtl_frontend semantic_annotation systemverilog_preprocessor vhdl)
for g in "${grammars[@]}"; do
  for mode in default strict; do
    sv=0; [ "$mode" = strict ] && sv=1
    set +e
    bash scripts/run_with_memory_guard.sh --budget-mb "${PGEN_C190_BUDGET_MB:-4096}" --timeout-s 900 -- \
      bash -c "env -u CI PGEN_STRICT_ANNOTATION_VALIDATION=$sv rust/target/debug/ast_pipeline grammars/$g.ebnf --generate-parser --trace -o $out/p.rs 2>&1 | LC_ALL=C grep -a -E 'annotation-validator\]\[(error|warning)\]|Annotation validation failed' > $out/$g.$mode.diag; exit \${PIPESTATUS[0]}" \
      > "$out/$g.$mode.guard" 2>&1
    rc=$?
    set -e
    e=$(LC_ALL=C grep -ac 'annotation-validator\]\[error\]' "$out/$g.$mode.diag" || true)
    w=$(LC_ALL=C grep -ac 'annotation-validator\]\[warning\]' "$out/$g.$mode.diag" || true)
    note=""; grep -qi 'binary file' "$out/$g.$mode.guard" && note=" (a grep read binary input; not measured)"
    echo "$g $mode rc=$rc errors=$e warnings=$w$note"
  done
done
