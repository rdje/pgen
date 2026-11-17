#!/usr/bin/env bash
# The certificate of a grammar over a range of seeds, every probe printed, then the table of probes that missed.
#   run.sh <ast_pipeline> <grammar.ebnf> <fresh output directory> [first seed] [last seed] [rule to class]
# From the repository root. The grammar file must carry the grammar's own name (the certificate finds the generated parser by
# it). The configurations are the release chain's: the base, and the union of sv_2023 and verilog_2005. One run takes 5 to
# 10 s on the debug pipeline. The output directory must not exist: nothing is overwritten and nothing is removed.
set -uo pipefail
[ $# -ge 3 ] || { echo "usage: run.sh <ast_pipeline> <grammar.ebnf> <fresh output directory> [first seed] [last seed] [rule to class]" >&2; exit 2; }
BIN="$1"; GRAMMAR="$2"; OUT="$3"; FIRST="${4:-0}"; LAST="${5:-31}"; RULE="${6:-}"
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
[ -x "$BIN" ] || { echo "run.sh: $BIN is not an executable" >&2; exit 2; }
[ -f "$GRAMMAR" ] || { echo "run.sh: $GRAMMAR is not a file" >&2; exit 2; }
[ ! -e "$OUT" ] || { echo "run.sh: $OUT exists: give a fresh directory" >&2; exit 2; }
mkdir -p "$OUT"
ENTRY=systemverilog_preprocessor_file
for seed in $(seq "$FIRST" "$LAST"); do
  PGEN_CERT_COVERAGE_DEBUG_PROBES=1 "$BIN" "$GRAMMAR" --report-certificate-coverage --entry-rule "$ENTRY" --count 40 --seed "$seed" \
    --cert-union-config "$ENTRY:sv_2023" --cert-union-config "$ENTRY:verilog_2005" > "$OUT/seed$seed.log" 2>&1
done
if [ -n "$RULE" ]; then
  python3 "$HERE/probe_table.py" --rule "$RULE" "$OUT"
else
  python3 "$HERE/probe_table.py" "$OUT"
fi
