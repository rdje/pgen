#!/usr/bin/env bash
# ENGINE-UNIVERSAL-SERVICES.121 L5 — one more release test binary of the mini tree, from a candidate grammar: the
# tracked svpp grammar with a patch applied in scratch. The binary sits beside build_pair.sh's `base` and is compared
# with it, so the source tree must be the one `base` was built from (build_pair.sh records a stamp of it; this script
# refuses another).
# No tracked file and no pinned binary moves; the mini tree's parser is put back when the script leaves.
# Usage: build_candidate.sh <name> <patch>      scratch: PGEN_L5_OUT (default rust/target/svpp93/l5)
#   <patch> is a unified diff against grammars/systemverilog_preprocessor.ebnf, read with `patch -p1`.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../../../.." && pwd)"
OUT="${PGEN_L5_OUT:-$ROOT/rust/target/svpp93/l5}"
name="$1"
patch_file="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
MINI="$ROOT/rust/target/engine_mini"
PIPELINE="$MINI/tgt/debug/ast_pipeline"
STEM=systemverilog_preprocessor
TRACKED="$ROOT/generated/${STEM}_parser.rs"
DRIVER="$ROOT/docs/tasks/artifacts/svpp_expansion/whole_unit_cost/two_readings.sh"
[ -x "$PIPELINE" ] || { echo "no mini tree: scripts/engine_mini_tree.sh setup $STEM && scripts/engine_mini_tree.sh build"; exit 2; }
[ -x "$OUT/base_bin" ] || { echo "no base binary: build_pair.sh first"; exit 2; }
stamp="$(cd "$ROOT" && git ls-files -z rust/src rust/Cargo.toml rust/build.rs | xargs -0 cat | shasum -a 256 | cut -c1-16)"
[ "$stamp" = "$(cat "$OUT/source_stamp" 2>/dev/null)" ] || { echo "rust/ is not the tree base was built from (build_pair.sh records it): rebuild the pair"; exit 2; }
work="$OUT/$name"
mkdir -p "$work/grammars" "$OUT/${name}b"
cp "$ROOT/grammars/$STEM.ebnf" "$work/grammars/$STEM.ebnf"
( cd "$work" && patch -p1 --quiet <"$patch_file" ) || { echo "the patch does not apply to the tracked grammar"; exit 2; }
( cd "$MINI/rust" && "$PIPELINE" "$work/grammars/$STEM.ebnf" --generate-parser --eliminate-left-recursion \
    -o "$work/${STEM}_parser.rs" >"$work/emit.log" 2>&1 ) || { echo "emission failed: $work/emit.log"; exit 2; }
( cd "$MINI/rust" && "$PIPELINE" "$work/grammars/$STEM.ebnf" --report-fusibility-census >"$work/census.txt" 2>&1 )
grep -E '^CASCADE-PLAN-B' "$work/census.txt" | cut -c1-200
restore() {
  cp "$TRACKED" "$MINI/generated/${STEM}_parser.rs"
  cmp -s "$TRACKED" "$MINI/generated/${STEM}_parser.rs" && echo "mini tree parser put back: same bytes as generated/"
}
trap restore EXIT
cp "$work/${STEM}_parser.rs" "$MINI/generated/${STEM}_parser.rs"
echo "$(date '+%H:%M:%S') $name build"
PGEN_TWO_READINGS_OUT="$OUT/${name}b" "$DRIVER" build || { echo "$name build failed"; exit 3; }
cp "$(cat "$OUT/${name}b/test_binary.path")" "$OUT/${name}_bin" || exit 3
echo "$OUT/${name}_bin" >"$OUT/${name}b/test_binary.path"
shasum -a 256 "$OUT/base_bin" "$OUT/${name}_bin" | cut -c1-12,65-
echo "$(date '+%H:%M:%S') $name built"
