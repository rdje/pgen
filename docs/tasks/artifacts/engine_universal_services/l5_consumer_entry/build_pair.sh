#!/usr/bin/env bash
# ENGINE-UNIVERSAL-SERVICES.121 L5 — two release test binaries of the mini tree (scripts/engine_mini_tree.sh) from ONE
# source tree, differing only in the generated svpp parser:
#   base  the tracked grammar's emission (held byte-identical to generated/ before anything is built)
#   sub   the tracked grammar plus consumer_entries.ebnf.fragment: pp_item, pp_group_item, pp_if_keyword,
#         if_condition and conditional_tail become plan sub-roots
# One build at a time, each under the guard (two_readings.sh build: about 5 min, 6.3 GB). The mini tree's parser is
# put back when the script leaves, whatever the outcome. No tracked file and no pinned binary moves.
# Usage: build_pair.sh            scratch: PGEN_L5_OUT (default rust/target/svpp93/l5)
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../../../.." && pwd)"
OUT="${PGEN_L5_OUT:-$ROOT/rust/target/svpp93/l5}"
MINI="$ROOT/rust/target/engine_mini"
PIPELINE="$MINI/tgt/debug/ast_pipeline"
TRACKED="$ROOT/generated/systemverilog_preprocessor_parser.rs"
DRIVER="$ROOT/docs/tasks/artifacts/svpp_expansion/whole_unit_cost/two_readings.sh"
STEM=systemverilog_preprocessor
[ -x "$PIPELINE" ] || { echo "no mini tree: scripts/engine_mini_tree.sh setup $STEM && scripts/engine_mini_tree.sh build"; exit 2; }
mkdir -p "$OUT/ctl" "$OUT/sub" "$OUT/base" "$OUT/subb"
source_stamp() { ( cd "$ROOT" && git ls-files -z rust/src rust/Cargo.toml rust/build.rs | xargs -0 cat | shasum -a 256 | cut -c1-16 ); }
source_stamp >"$OUT/source_stamp"
cp "$ROOT/grammars/$STEM.ebnf" "$OUT/ctl/$STEM.ebnf"
cat "$ROOT/grammars/$STEM.ebnf" "$HERE/consumer_entries.ebnf.fragment" >"$OUT/sub/$STEM.ebnf"
for side in ctl sub; do
  ( cd "$MINI/rust" && "$PIPELINE" "$OUT/$side/$STEM.ebnf" --generate-parser --eliminate-left-recursion \
      -o "$OUT/$side/${STEM}_parser.rs" >"$OUT/$side/emit.log" 2>&1 ) || { echo "$side emission failed"; exit 2; }
done
cmp -s "$OUT/ctl/${STEM}_parser.rs" "$TRACKED" || { echo "the control emission is not generated/'s parser: stop"; exit 2; }
echo "control emission: same bytes as generated/${STEM}_parser.rs"
for rule in pp_item pp_group_item pp_if_keyword if_condition conditional_tail; do
  printf 'orchestrator cascade_%s: base=%s sub=%s\n' "$rule" \
    "$(grep -c -E "^    fn cascade_${rule}\(" "$OUT/ctl/${STEM}_parser.rs")" \
    "$(grep -c -E "^    fn cascade_${rule}\(" "$OUT/sub/${STEM}_parser.rs")"
done
restore() {
  cp "$TRACKED" "$MINI/generated/${STEM}_parser.rs"
  cmp -s "$TRACKED" "$MINI/generated/${STEM}_parser.rs" && echo "mini tree parser put back: same bytes as generated/"
}
trap restore EXIT
cp "$TRACKED" "$MINI/generated/${STEM}_parser.rs"
echo "$(date '+%H:%M:%S') base build"
PGEN_TWO_READINGS_OUT="$OUT/base" "$DRIVER" build || { echo "base build failed"; exit 3; }
cp "$(cat "$OUT/base/test_binary.path")" "$OUT/base_bin" || exit 3
echo "$OUT/base_bin" >"$OUT/base/test_binary.path"
echo "$(date '+%H:%M:%S') sub build"
cp "$OUT/sub/${STEM}_parser.rs" "$MINI/generated/${STEM}_parser.rs"
PGEN_TWO_READINGS_OUT="$OUT/subb" "$DRIVER" build || { echo "sub build failed"; exit 4; }
cp "$(cat "$OUT/subb/test_binary.path")" "$OUT/sub_bin" || exit 4
echo "$OUT/sub_bin" >"$OUT/subb/test_binary.path"
shasum -a 256 "$OUT/base_bin" "$OUT/sub_bin" | cut -c1-12,65-
echo "$(date '+%H:%M:%S') both built"
