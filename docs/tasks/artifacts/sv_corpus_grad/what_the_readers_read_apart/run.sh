#!/usr/bin/env bash
# SV-CORPUS-GRAD.13c.2v.72 (ledger SVPP-0073, SVPP-0074, SVPP-0075) — three texts on which the preprocessor parser, the
# default reader and the older reader of the preprocessing service part, found by the readers' test of white space of
# release 1.0.28 (none of them is about white space). The standards, in their own words:
#   IEEE 1800-2017 22.6 Syntax 22-5, IEEE 1364-2005 19.4 Syntax 19-5   `ifdef text_macro_identifier
#   IEEE 1800-2023 22.6                                                `ifdef ifdef_condition, an ifdef_macro_expression:
#                                                                      a name, a parenthesised expression, !, &&, ||, ->, <->
#   IEEE 1800 5.6.1, IEEE 1364-2005 3.7.1   an escaped identifier holds "any of the printable ASCII characters ...
#                                           (the decimal values 33 through 126)"
# Every text is written here, by printf, so its bytes are in this file (\v is the vertical tab, \001 the byte 0x01).
#   c0  control: `ifdef X ... `endif : accepted.
#   c1  `ifdef +X ... `endif : refused under every edition (no name, and no expression of 1800-2023).
#   c2  `ifdef (X) ... `endif : refused under 1364-2005 and 1800-2017; accepted under 1800-2023 (an expression).
#   c3  `define ZERO, then `ifdef ( ZERO ) around the line `module m;` : refused under 1364-2005 and 1800-2017 (the condition);
#       accepted under 1800-2023, where the group is kept (a reader that skips it leaves `endmodule` alone, which the
#       SystemVerilog parser refuses).
#   n1  in a block the compiler ignores, `\<VT>x : refused (a vertical tab is no character of an escaped name).
#   n2  the same with the byte 0x01 : refused.
#   d0  control: `define M 1 on its own line, the macro used on the next: accepted.
#   d1  `define M 1 after `wire w;` on one line, the macro used on the next: accepted.
# One line per text, reader and profile: the exit code and whether the verdict is the one wanted.
# Usage: run.sh [probe, default rust/target/release/parseability_probe] [scratch directory]
# Exit codes of the probe: 0 passed, 1 refused by the parser, 3 refused by the preprocessor, 101 a panic.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="${PGEN_ROOT:-$(cd "$HERE/../../../../.." && pwd)}"
cd "$ROOT" || exit 2
PROBE="${1:-rust/target/release/parseability_probe}"
OUT="${2:-rust/target/svpp_what_the_readers_read_apart}"
mkdir -p "$OUT/texts"
[ -x "$PROBE" ] || { echo "no probe at $PROBE"; exit 2; }
echo "# probe sha256 $(shasum -a 256 "$PROBE" | cut -c1-12)"
T="$OUT/texts"
printf '`ifdef X\nwire x;\n`endif\nmodule m; endmodule\n' > "$T/c0.sv"
printf '`ifdef +X\nwire x;\n`endif\nmodule m; endmodule\n' > "$T/c1.sv"
printf '`ifdef (X)\nwire x;\n`endif\nmodule m; endmodule\n' > "$T/c2.sv"
printf '`define ZERO\n`ifdef ( ZERO )\nmodule m;\n`endif\nendmodule\n' > "$T/c3.sv"
printf '`ifdef X\n`\\\vx\n`endif\nmodule m; endmodule\n' > "$T/n1.sv"
printf '`ifdef X\n`\\\001x\n`endif\nmodule m; endmodule\n' > "$T/n2.sv"
printf '`define M 1\nmodule m; wire [`M:0] a; endmodule\n' > "$T/d0.sv"
printf 'module m; wire w; `define M 1\nwire [`M:0] a; endmodule\n' > "$T/d1.sv"
wanted() {  # text profile
  case "$1" in
    c1|n1|n2) echo refused ;;
    c2|c3) if [ "$2" = sv_2023 ]; then echo accepted; else echo refused; fi ;;
    *) echo accepted ;;
  esac
}
readings=0; as_wanted=0
one() {  # text reader profile rc
  local want ok=no
  want="$(wanted "$1" "$3")"
  case "$want" in
    accepted) [ "$4" = 0 ] && ok=yes ;;
    refused) case "$2" in pipeline_*) [ "$4" = 3 ] && ok=yes ;; *) [ "$4" = 1 ] && ok=yes ;; esac ;;
  esac
  readings=$((readings + 1)); [ "$ok" = yes ] && as_wanted=$((as_wanted + 1))
  printf 'READ-APART: text=%s reader=%s profile=%s rc=%s wanted=%s as_wanted=%s\n' "$1" "$2" "$3" "$4" "$want" "$ok"
}
for profile in verilog_2005 sv_2017 sv_2023; do
  for id in c0 c1 c2 c3 n1 n2 d0 d1; do
    "$PROBE" --parse systemverilog_preprocessor "$T/$id.sv" --profile "$profile" >"$OUT/$id.$profile.parser.log" 2>&1
    one "$id" parser "$profile" "$?"
    for reader in tree stage; do
      "$PROBE" --parse systemverilog "$T/$id.sv" --profile "$profile" --preprocess --expander "$reader" >"$OUT/$id.$profile.$reader.log" 2>&1
      one "$id" "pipeline_$reader" "$profile" "$?"
    done
  done
done
printf 'READ-APART-TOTAL: readings=%s as_wanted=%s\n' "$readings" "$as_wanted"
[ "$readings" = "$as_wanted" ]
