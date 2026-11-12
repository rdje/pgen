#!/usr/bin/env bash
# run.sh [ast_pipeline] — ENGINE-UNIVERSAL-SERVICES.126: what a second whole parse on ONE generated parser reads.
#
# Emits the parser of reuse.ebnf with the given ast_pipeline (default: the mini tree's, scripts/engine_mini_tree.sh),
# builds main.rs against it in a throwaway crate under rust/target/parser_reuse_probe/ (the repository's volume),
# under the memory guard, and runs it. Prints one PARSER-REUSE line per parse.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../../../../.." && pwd)"
BIN="${1:-$ROOT/rust/target/engine_mini/tgt/debug/ast_pipeline}"
WORK="$ROOT/rust/target/parser_reuse_probe"
[ -x "$BIN" ] || { echo "run.sh: no ast_pipeline at $BIN (scripts/engine_mini_tree.sh build)" >&2; exit 2; }
mkdir -p "$WORK/src" || exit 2
cp "$HERE/main.rs" "$WORK/src/main.rs" || exit 2
cat > "$WORK/Cargo.toml" <<TOML
[package]
name = "parser_reuse_probe"
version = "0.0.0"
edition = "2024"

[[bin]]
name = "parser_reuse_probe"
path = "src/main.rs"

[dependencies]
pgen = { path = "$ROOT/rust" }
rustc-hash = "2.1"
smallvec = "1"
regex = "1.7"
serde_json = "1.0"

[workspace]
TOML
"$BIN" "$HERE/reuse.ebnf" --generate-parser --eliminate-left-recursion -o "$WORK/reuse_parser.rs" > "$WORK/emit.log" 2>&1 \
  || { echo "run.sh: codegen failed, see $WORK/emit.log" >&2; exit 1; }
PARSER_REUSE_PROBE_DIR="$WORK" CARGO_TARGET_DIR="$WORK/target" \
  "$ROOT/scripts/run_with_memory_guard.sh" --budget-mb 6144 --timeout-s 1800 -- \
  cargo build --offline --quiet --manifest-path "$WORK/Cargo.toml" > "$WORK/build.log" 2>&1 \
  || { echo "run.sh: the probe did not build, see $WORK/build.log" >&2; exit 1; }
"$WORK/target/debug/parser_reuse_probe"
