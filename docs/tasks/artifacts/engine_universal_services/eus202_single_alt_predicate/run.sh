#!/usr/bin/env bash
# ENGINE-UNIVERSAL-SERVICES.202: each guard form on the two texts, with the interpreter.
# Usage: bash docs/tasks/artifacts/engine_universal_services/eus202_single_alt_predicate/run.sh [AST_PIPELINE]
# A guard that works refuses in_typedef.txt (furthest_position=6, before `x::`) and accepts in_other.txt.
set -uo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
bin="${1:-rust/target/debug/ast_pipeline}"
for g in inline_branch inline_post above_branch above_post two_alt; do
  for i in in_typedef in_other; do
    r=$("$bin" "$here/$g.ebnf" --interpret-parse "$here/$i.txt" 2>&1 | grep -a -o -E 'accepted=[a-z]+ furthest_position=[0-9]+' | head -1)
    echo "$g $i: ${r:-no reading}"
  done
done
