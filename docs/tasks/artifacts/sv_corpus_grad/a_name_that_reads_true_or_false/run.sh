#!/usr/bin/env bash
# ENGINE-UNIVERSAL-SERVICES.151 (ledger SV-0140) — a declared name that reads `true` or `false` in any case, and a use of it in
# another case. The standard: IEEE 1800-2017 5.6, "Identifiers shall be case sensitive."
# Each text is one line of this file: an id, the verdict wanted, the text. The `c` lines are the same texts with names that
# read nothing (`Tru`, `tru`): what they answer is what the `t` lines should answer.
# Usage: run.sh [probe, default rust/target/release/parseability_probe] [scratch directory]
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="${PGEN_ROOT:-$(cd "$HERE/../../../../.." && pwd)}"
cd "$ROOT" || exit 2
PROBE="${1:-rust/target/release/parseability_probe}"
OUT="${2:-rust/target/sv_a_name_that_reads_true_or_false}"
mkdir -p "$OUT"
[ -x "$PROBE" ] || { echo "no probe at $PROBE"; exit 2; }
echo "# probe sha256 $(shasum -a 256 "$PROBE" | cut -c1-12)"
readings=0; as_wanted=0
while IFS='|' read -r id want text; do
  [ -n "$id" ] || continue
  printf '%s\n' "$text" > "$OUT/$id.sv"
  for profile in sv_2017 sv_2023; do
    "$PROBE" --parse systemverilog "$OUT/$id.sv" --profile "$profile" > "$OUT/$id.$profile.log" 2>&1
    rc=$?
    got=refused; [ "$rc" = 0 ] && got=accepted
    ok=no; [ "$got" = "$want" ] && ok=yes
    readings=$((readings + 1)); [ "$ok" = yes ] && as_wanted=$((as_wanted + 1))
    printf 'TRUTH-WORD-NAME: text=%s profile=%s rc=%s wanted=%s as_wanted=%s\n' "$id" "$profile" "$rc" "$want" "$ok"
  done
done <<'TEXTS'
t01|refused|module m; typedef int True; true x; endmodule
c01|refused|module m; typedef int Tru; tru x; endmodule
t02|refused|module m; typedef int false; FALSE x; endmodule
c02|refused|module m; typedef int fals; FALS x; endmodule
t03|refused|class True; endclass module m; TRUE c; endmodule
c03|refused|class Tru; endclass module m; TRU c; endmodule
t04|accepted|module m; typedef int true; true x; endmodule
t05|accepted|module m; typedef int True; int true; initial true = 1; endmodule
t06|accepted|package true; function int f(); return 1; endfunction endpackage module m; typedef int True; int z = true::f(); endmodule
t07|accepted|module m; typedef int True; parameter true = 2; logic [3:0] x = true'(1); endmodule
TEXTS
printf 'TRUTH-WORD-NAME-TOTAL: readings=%s as_wanted=%s\n' "$readings" "$as_wanted"
[ "$readings" = "$as_wanted" ]
