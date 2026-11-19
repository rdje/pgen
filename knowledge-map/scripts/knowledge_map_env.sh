# knowledge_map_env.sh — the configuration the three wrappers share. Sourced, never run.
#
# The repository root is found from this file's own place (two directories up), not by asking Git: a tree with no
# `.git` of its own (an exported copy, a tarball) inside another repository would be answered for that other
# repository. Precedence of every setting:  environment  >  repo-root `.knowledge_map.conf`  >  the bundle's default.
KM_SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$KM_SCRIPT_DIR/../.." && pwd)"

# shellcheck disable=SC1091
[ -f "$ROOT/.knowledge_map.conf" ] && source "$ROOT/.knowledge_map.conf"
# shellcheck source=knowledge_map.conf
[ -f "$KM_SCRIPT_DIR/knowledge_map.conf" ] && source "$KM_SCRIPT_DIR/knowledge_map.conf"
: "${KM_SCAN_DIRS:=docs/knowledge docs/decisions}"
: "${KM_OUTPUT:=KNOWLEDGE_MAP.md}"
: "${KM_SHARD_DIR:=knowledge-map/generated}"
: "${KM_QUERY_CACHE_DIR:=.artifacts/knowledge-map/query}"
: "${KM_TITLE:=Knowledge Map}"
: "${KM_TOPIC_FIELD:=}"
: "${KM_TOPIC_REGISTER:=}"

export KM_ROOT="$ROOT" KM_SCAN_DIRS KM_OUTPUT KM_SHARD_DIR KM_QUERY_CACHE_DIR KM_TITLE KM_TOPIC_FIELD
KM_CORE="$KM_SCRIPT_DIR/knowledge_map.pl"
