#!/usr/bin/env bash
# scripts/engine_mini_tree.sh — the crate, built without the family parsers (ENGINE-UNIVERSAL-SERVICES.123).
#
# WHY. A build with `generated_parsers` compiles every file in generated/, and the SystemVerilog parser alone is
# 144 MB: the debug `ast_pipeline` takes 8.6–9 GB and rebuilds the debug pair the lanes pin. Most engine work needs
# none of that. `build.rs` registers a parser for each `generated/<name>_parser.rs` it finds, so a tree whose
# generated/ holds only the meta parsers builds `ast_pipeline` in about 40 s at 2.7 GB, beside other sessions under
# the RAM policy (docs/decisions/feedback_host_ram_budget_all_jobs.md), and touches no pinned binary.
#
# WHAT. rust/target/engine_mini/ holds the crate through symlinks, so edits to rust/src are live, plus its own
# generated/ and target directory. The tests that name a family's parser do not compile or do not pass there: use it
# for the engine and for one family at a time, and leave the whole-tree verdict to the release chain.
#
# USAGE.
#   scripts/engine_mini_tree.sh setup [family ...]   build the tree; each family's parser is copied in from generated/
#   scripts/engine_mini_tree.sh build [cargo args]   cargo build, guarded (default: --bin ast_pipeline)
#   scripts/engine_mini_tree.sh test  <cargo test args>   cargo test --lib, guarded, against the tree's own ast_pipeline
#   scripts/engine_mini_tree.sh parser <grammar.ebnf>     emit a candidate grammar's parser into the tree
#   scripts/engine_mini_tree.sh path                 print the tree's ast_pipeline
#
# A generated test harness reads PGEN_AST_PIPELINE_BIN; `test` sets it. Peak 2.7–5 GB; the guard's budget is 6,144 MB.
set -uo pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
TREE="$ROOT/rust/target/engine_mini"
BIN="$TREE/tgt/debug/ast_pipeline"
GUARD="$ROOT/scripts/run_with_memory_guard.sh"
FEATURES="generated_parsers ebnf_dual_run"

die() { echo "engine_mini_tree: $*" >&2; exit 2; }

setup() {
  mkdir -p "$TREE/rust" "$TREE/generated" || die "cannot create $TREE"
  local item
  for item in src build.rs Cargo.toml Cargo.lock examples benches tests test_data; do
    [ -e "$ROOT/rust/$item" ] && ln -sfn "$ROOT/rust/$item" "$TREE/rust/$item"
  done
  for item in docs grammars parser_libs stimuli; do
    ln -sfn "$ROOT/$item" "$TREE/$item"
  done
  local file
  for file in ebnf.rs return_annotation_parser.rs semantic_annotation_parser.rs; do
    [ -f "$ROOT/generated/$file" ] || die "generated/$file is missing: make -C rust SHELL=/bin/bash regenerate_generated_parsers"
    cp "$ROOT/generated/$file" "$TREE/generated/$file" || die "cannot copy $file"
  done
  for file in "$ROOT"/generated/*_return_annotations.json "$ROOT"/generated/return_annotation.json \
              "$ROOT"/generated/semantic_annotation.json "$ROOT"/generated/ebnf.json; do
    [ -f "$file" ] && cp "$file" "$TREE/generated/"
  done
  local family
  for family in "$@"; do
    [ -f "$ROOT/generated/${family}_parser.rs" ] || die "generated/${family}_parser.rs is missing"
    cp "$ROOT/generated/${family}_parser.rs" "$TREE/generated/" || die "cannot copy ${family}_parser.rs"
  done
  echo "engine_mini_tree: $TREE ($(ls "$TREE/generated" | grep -c '_parser\.rs$') parsers)"
}

in_tree() {
  [ -e "$TREE/rust/Cargo.toml" ] || die "no tree yet: scripts/engine_mini_tree.sh setup"
  cd "$TREE/rust" || die "cannot enter $TREE/rust"
  export CARGO_TARGET_DIR="$TREE/tgt"
}

command=${1:-}
[ $# -gt 0 ] && shift
case "$command" in
  setup)
    setup "$@"
    ;;
  build)
    in_tree
    if [ $# -eq 0 ]; then set -- --bin ast_pipeline; fi
    "$GUARD" --budget-mb 6144 --timeout-s 1800 -- cargo build --offline --features "$FEATURES" "$@"
    ;;
  test)
    in_tree
    export PGEN_AST_PIPELINE_BIN="$BIN"
    "$GUARD" --budget-mb 6144 --timeout-s 1800 -- cargo test --offline --features "$FEATURES" --lib "$@"
    ;;
  parser)
    [ $# -eq 1 ] || die "usage: scripts/engine_mini_tree.sh parser <grammar.ebnf>"
    grammar=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
    [ -x "$BIN" ] || die "no ast_pipeline yet: scripts/engine_mini_tree.sh build"
    stem=$(basename "$grammar" .ebnf)
    in_tree
    "$BIN" "$grammar" --generate-parser --eliminate-left-recursion -o "../generated/${stem}_parser.rs"
    ;;
  path)
    echo "$BIN"
    ;;
  *)
    sed -n '2,/^set -uo pipefail$/p' "${BASH_SOURCE[0]}" | grep -E '^# ?' | sed 's/^# \{0,1\}//'
    [ -z "$command" ] && exit 2
    die "unknown command '$command'"
    ;;
esac
