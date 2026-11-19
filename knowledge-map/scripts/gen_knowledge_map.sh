#!/usr/bin/env bash
# Generate the bounded Knowledge Map root and topic shards from the fact cards.
# Both are LOCAL VIEWS: ignored by Git, never staged. Deterministic (no timestamp), so "regenerate and compare"
# is a valid freshness check (check_knowledge_map.sh).
set -euo pipefail

# shellcheck source=knowledge_map_env.sh
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/knowledge_map_env.sh"

case "${1:-}" in
  --print-map-path) printf '%s\n' "$KM_OUTPUT"; exit 0 ;;
  --print-shard-dir) printf '%s\n' "$KM_SHARD_DIR"; exit 0 ;;
  --print-generated-paths) printf '%s\n%s\n' "$KM_OUTPUT" "$KM_SHARD_DIR"; exit 0 ;;
  '') ;;
  *) printf 'Usage: %s [--print-map-path|--print-shard-dir|--print-generated-paths]\n' "$0" >&2; exit 2 ;;
esac

exec perl "$KM_CORE" generate
