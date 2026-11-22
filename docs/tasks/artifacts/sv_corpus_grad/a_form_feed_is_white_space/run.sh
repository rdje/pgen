#!/usr/bin/env bash
# SV-CORPUS-GRAD.13c.2v.71 and ENGINE-UNIVERSAL-SERVICES.129 (ledger SVPP-0072, SV-0139, VHDL-0008) — which characters are white
# space between lexical tokens, by the preprocessor parser alone, by each reader of the preprocessing service followed by the
# SystemVerilog parser, by the SystemVerilog parser alone and by the VHDL parser. The standards, in their own words:
#   IEEE 1800-2017 5.3    "White space shall contain the characters for spaces, tabs, newlines, and formfeeds."
#   IEEE 1800-2023 5.3    "White space shall contain the characters for spaces, tabs, newlines, formfeeds, and end of file."
#   IEEE 1364-2005 3.2    "White space shall contain the characters for spaces, tabs, newlines, and formfeeds."
#   IEEE 1800 5.6.1       an escaped identifier shall "end with white space".
#   IEEE 1076-2019 15.3   "A separator is either a space character (SPACE or NBSP), a format effector, or the end of a line."
#   IEEE 1076-2019 15.2   "Format effectors are the ISO/IEC (and ASCII) characters called horizontal tabulation, vertical
#                          tabulation, carriage return, line feed, and form feed."
# Every text is written here, by printf, so its bytes are in this file: \f is the form feed (0x0C), \v the vertical tab (0x0B),
# \302\240 the no-break space in UTF-8.
#   p01  `define<FF>M 1, then the macro used in a module: accepted (a form feed separates the directive's word and its name).
#   p02  `ifdef<FF>X ... `endif: accepted.
#   p03  `timescale 1ns<FF>/<FF>1ps: accepted.
#   p04  in a block the compiler ignores, `\<FF>x : refused, as p06 (an escaped name ends with white space and holds at
#        least one character before it, so the grave accent begins nothing).
#   p05  control, p01 with a space: accepted.
#   p06  control, p04 with a space: refused.
#   p07  a form feed before `define, the macro then used: accepted (the directive is read, the macro defined).
#   p08  a form feed inside a macro's formal list and its actual list: accepted.
#   p09  `undef<FF>M and `line<FF>3 "f.v" 0: accepted.
#   p10  `define<VT>M 1: refused (a vertical tab is no white space, 5.3 does not name it).
#   p11  `define<NBSP>M 1: refused (nor is a no-break space).
#   p12  `undef<VT>M: refused (the vertical tab is no white space, so the directive has no name after it).
#   s01  a form feed between a module's items: accepted.
#   s02  a form feed between the tokens of a declaration and of an assignment: accepted.
#   s03  wire \abc<FF>; : accepted (the escaped name ends at the form feed).
#   s04  wire \abc<FF>, d; : accepted.
#   s05  control, a vertical tab between two items: refused (5.3 names no vertical tab).
#   s06  control, s01 with spaces: accepted.
#   v01  a form feed between VHDL lexical elements: accepted.     v02  a vertical tab: accepted.
#   v03  a no-break space: accepted.                               v04  control, spaces: accepted.
# One line per text, reader and profile: the exit code and whether the verdict is the one wanted.
# Usage: run.sh [probe, default rust/target/release/parseability_probe] [scratch directory]
# Exit codes of the probe: 0 passed, 1 refused by the parser, 3 refused by the preprocessor, 101 a panic.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="${PGEN_ROOT:-$(cd "$HERE/../../../../.." && pwd)}"
cd "$ROOT" || exit 2
PROBE="${1:-rust/target/release/parseability_probe}"
OUT="${2:-rust/target/svpp_a_form_feed_is_white_space}"
mkdir -p "$OUT/texts"
[ -x "$PROBE" ] || { echo "no probe at $PROBE"; exit 2; }
echo "# probe sha256 $(shasum -a 256 "$PROBE" | cut -c1-12)"
T="$OUT/texts"
printf '`define\fM 1\nmodule m; wire [`M:0] a; endmodule\n' > "$T/p01.sv"
printf '`ifdef\fX\nwire x;\n`endif\nmodule m; endmodule\n' > "$T/p02.sv"
printf '`timescale 1ns\f/\f1ps\nmodule m; endmodule\n' > "$T/p03.sv"
printf '`ifdef X\n`\\\fx\n`endif\nmodule m; endmodule\n' > "$T/p04.sv"
printf '`define M 1\nmodule m; wire [`M:0] a; endmodule\n' > "$T/p05.sv"
printf '`ifdef X\n`\\ x\n`endif\nmodule m; endmodule\n' > "$T/p06.sv"
printf '\f`define M 1\nmodule m; wire [`M:0] a; endmodule\n' > "$T/p07.sv"
printf '`define M(a,\fb) a+b\nmodule m; wire x, y, z; assign z = `M(x\f,\fy); endmodule\n' > "$T/p08.sv"
printf '`define M 1\n`undef\fM\n`line\f3 "f.v" 0\nmodule m; endmodule\n' > "$T/p09.sv"
printf '`define\vM 1\nmodule m; wire [`M:0] a; endmodule\n' > "$T/p10.sv"
printf '`define\302\240M 1\nmodule m; wire [`M:0] a; endmodule\n' > "$T/p11.sv"
printf '`define M 1\n`undef\vM\nmodule m; endmodule\n' > "$T/p12.sv"
printf 'module m;\fwire a;\f\nendmodule\n' > "$T/s01.sv"
printf 'module m;\nwire\fa;\nassign\fa\f=\f1;\nendmodule\n' > "$T/s02.sv"
printf 'module m;\nwire \\abc\f;\nendmodule\n' > "$T/s03.sv"
printf 'module m;\nwire \\abc\f, d;\nendmodule\n' > "$T/s04.sv"
printf 'module m;\vwire a;\nendmodule\n' > "$T/s05.sv"
printf 'module m; wire a; \nendmodule\n' > "$T/s06.sv"
printf 'entity e is\f\nend\fentity;\n' > "$T/v01.vhd"
printf 'entity e is\v\nend\ventity;\n' > "$T/v02.vhd"
printf 'entity\302\240e is\nend entity;\n' > "$T/v03.vhd"
printf 'entity e is\nend entity;\n' > "$T/v04.vhd"
wanted() {
  case "$1" in
    p04|p06|p10|p11|p12|s05) echo refused ;;
    *) echo accepted ;;
  esac
}
readings=0; as_wanted=0
one() {  # family text reader profile rc
  local want ok=no
  want="$(wanted "$2")"
  case "$want" in
    accepted) [ "$5" = 0 ] && ok=yes ;;
    refused) case "$3" in pipeline_*) [ "$5" = 3 ] && ok=yes ;; *) [ "$5" = 1 ] && ok=yes ;; esac ;;
  esac
  readings=$((readings + 1)); [ "$ok" = yes ] && as_wanted=$((as_wanted + 1))
  printf 'WHITE-SPACE: family=%s text=%s reader=%s profile=%s rc=%s wanted=%s as_wanted=%s\n' "$1" "$2" "$3" "$4" "$5" "$want" "$ok"
}
total() {  # family
  printf 'WHITE-SPACE-TOTAL: family=%s readings=%s as_wanted=%s\n' "$1" "$readings" "$as_wanted"
  all_readings=$((all_readings + readings)); all_as_wanted=$((all_as_wanted + as_wanted)); readings=0; as_wanted=0
}
all_readings=0; all_as_wanted=0
for profile in verilog_2005 sv_2017 sv_2023; do
  for id in p01 p02 p03 p04 p05 p06 p07 p08 p09 p10 p11 p12; do
    "$PROBE" --parse systemverilog_preprocessor "$T/$id.sv" --profile "$profile" >"$OUT/$id.$profile.parser.log" 2>&1
    one systemverilog_preprocessor "$id" parser "$profile" "$?"
    for reader in tree stage; do
      "$PROBE" --parse systemverilog "$T/$id.sv" --profile "$profile" --preprocess --expander "$reader" >"$OUT/$id.$profile.$reader.log" 2>&1
      one systemverilog_preprocessor "$id" "pipeline_$reader" "$profile" "$?"
    done
  done
done
total systemverilog_preprocessor
for profile in verilog_2005 sv_2017 sv_2023; do
  for id in s01 s02 s03 s04 s05 s06; do
    "$PROBE" --parse systemverilog "$T/$id.sv" --profile "$profile" >"$OUT/$id.$profile.parser.log" 2>&1
    one systemverilog "$id" parser "$profile" "$?"
  done
done
total systemverilog
for id in v01 v02 v03 v04; do
  "$PROBE" --parse vhdl "$T/$id.vhd" >"$OUT/$id.parser.log" 2>&1
  one vhdl "$id" parser - "$?"
done
total vhdl
printf 'WHITE-SPACE-ALL: readings=%s as_wanted=%s\n' "$all_readings" "$all_as_wanted"
[ "$all_readings" = "$all_as_wanted" ]
