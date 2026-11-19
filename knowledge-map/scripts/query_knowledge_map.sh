#!/usr/bin/env bash
# Ask the Knowledge Map a question: a case-insensitive search of the question keys, one line per match
# (question <TAB> fact ids <TAB> the cards' paths). Missing local views are generated on first use.
#   query_knowledge_map.sh 'question words'      query_knowledge_map.sh --all      (--no-cache reads the shards directly)
set -euo pipefail

# shellcheck source=knowledge_map_env.sh
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/knowledge_map_env.sh"

exec perl "$KM_CORE" query "$@"
