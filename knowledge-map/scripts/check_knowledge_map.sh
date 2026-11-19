#!/usr/bin/env bash
# Hold the Knowledge Map: the core's provenance, the local views, and the closed register of topics.
#
#   (1) PROVENANCE. This bundle's core (knowledge_map.pl) is a copy of the policy repository's file with ONE recorded
#       change (core_delta.patch: a card may declare its topic). The patch is taken back out of the local core and the
#       result must have the checksum canonical_core.tsv records: the copy is the canonical file plus that patch and
#       nothing else. An update of the bundle is: copy the new file, re-apply the patch, record the new checksum.
#   (2) LOCAL VIEWS. The root and the shards are ignored files. A checkout that has none (a fresh clone, CI) gets them
#       written; one that has them is held to the cards by the core's own `check` (cards valid and within their bounds,
#       root and shards fresh and bounded, every question and fact in exactly one shard, cached query = direct query).
#   (3) TOPICS. When a topic field and a register are configured (this repository: `topic`, knowledge-map/topics.tsv),
#       the shards on disk are exactly the register's rows: a card that declares an unregistered topic, a card that
#       declares none (the core then falls back to the first two words of its id) and a row no card uses all fail.
#
# Exit 0 held, 1 a breach (named on stderr), 2 the check itself could not run.
#   check_knowledge_map.sh               the three arms above
#   check_knowledge_map.sh --self-test   eleven arms on a scratch repository under rust/target (KNOWLEDGE-MAP-SELF-TEST)
set -euo pipefail

# shellcheck source=knowledge_map_env.sh
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/knowledge_map_env.sh"
BUNDLE="$(cd "$KM_SCRIPT_DIR/.." && pwd)"
SCRATCH="$ROOT/rust/target/knowledge-map"

sha256_of() { shasum -a 256 "$1" | cut -d' ' -f1; }

check_provenance() {
  local record="$BUNDLE/canonical_core.tsv" patch_file="$BUNDLE/core_delta.patch" row file commit want tmp got
  [ -f "$record" ] && [ -f "$patch_file" ] || { echo "knowledge-map: BREACH (1): canonical_core.tsv or core_delta.patch is missing: the core has no provenance" >&2; return 1; }
  row="$(grep -v '^#' "$record" | grep -v '^[[:space:]]*$' || true)"
  [ "$(printf '%s\n' "$row" | wc -l | tr -d ' ')" = 1 ] || { echo "knowledge-map: BREACH (1): canonical_core.tsv must hold exactly one row" >&2; return 1; }
  IFS=$'\t' read -r file commit want <<<"$row"
  [ "$file" = "knowledge-map/scripts/knowledge_map.pl" ] && [[ "$want" =~ ^[0-9a-f]{64}$ ]] && [ -n "$commit" ] \
    || { echo "knowledge-map: BREACH (1): canonical_core.tsv row is not <core path><TAB><commit><TAB><sha256>" >&2; return 1; }
  mkdir -p "$SCRATCH"
  tmp="$SCRATCH/canonical.$$.pl"
  if ! patch -R -s -o "$tmp" "$KM_CORE" "$patch_file" >/dev/null 2>&1; then
    rm -f "$tmp" "$tmp.rej" "$tmp.orig"
    echo "knowledge-map: BREACH (1): core_delta.patch does not come back out of scripts/knowledge_map.pl: the core holds a change the patch does not record" >&2
    return 1
  fi
  got="$(sha256_of "$tmp")"; rm -f "$tmp" "$tmp.rej" "$tmp.orig"
  if [ "$got" != "$want" ]; then
    echo "knowledge-map: BREACH (1): scripts/knowledge_map.pl is not the canonical core ($commit, sha256 ${want:0:12}…) plus core_delta.patch: without the patch it reads ${got:0:12}…" >&2
    return 1
  fi
  PROVENANCE_NOTE="the core is the canonical file of $commit plus the recorded patch"
}

check_topics() {
  TOPICS_NOTE="no topic register is configured"
  [ -n "$KM_TOPIC_FIELD" ] && [ -n "$KM_TOPIC_REGISTER" ] || return 0
  local register="$ROOT/$KM_TOPIC_REGISTER" rc=0 used registered t
  [ -f "$register" ] || { echo "knowledge-map: BREACH (3): the topic register $KM_TOPIC_REGISTER is missing" >&2; return 1; }
  registered="$(grep -v '^#' "$register" | cut -f1 | grep -v '^[[:space:]]*$' | LC_ALL=C sort)"
  if [ -n "$(printf '%s\n' "$registered" | uniq -d)" ]; then
    echo "knowledge-map: BREACH (3): $KM_TOPIC_REGISTER names a topic twice: $(printf '%s\n' "$registered" | uniq -d | tr '\n' ' ')" >&2; rc=1
  fi
  used="$(find "$ROOT/$KM_SHARD_DIR" -maxdepth 1 -type f -name '*.md' -exec basename {} .md \; | LC_ALL=C sort)"
  while IFS= read -r t; do
    [ -n "$t" ] || continue
    echo "knowledge-map: BREACH (3): topic \`$t\` is not a row of $KM_TOPIC_REGISTER. A card declares it in \`$KM_TOPIC_FIELD:\`, or a card declares no topic and the core fell back to the first two words of its id Read $KM_SHARD_DIR/$t.md for the card." >&2; rc=1
  done < <(LC_ALL=C comm -23 <(printf '%s\n' "$used") <(printf '%s\n' "$registered" | uniq))
  while IFS= read -r t; do
    [ -n "$t" ] || continue
    echo "knowledge-map: BREACH (3): $KM_TOPIC_REGISTER registers \`$t\` and no card declares it: remove the row, or it describes cards that do not exist" >&2; rc=1
  done < <(LC_ALL=C comm -13 <(printf '%s\n' "$used") <(printf '%s\n' "$registered" | uniq))
  TOPICS_NOTE="$(printf '%s\n' "$registered" | grep -c .) topics, each registered and used"
  return "$rc"
}

run_check() {
  local rc=0 PROVENANCE_NOTE="" TOPICS_NOTE=""
  check_provenance || rc=1
  if [ ! -e "$ROOT/$KM_OUTPUT" ] && [ -z "$(find "$ROOT/$KM_SHARD_DIR" -maxdepth 1 -type f -name '*.md' 2>/dev/null | head -1)" ]; then
    echo "knowledge-map: the local views were absent: they are written (a local view is never in Git)" >&2
    perl "$KM_CORE" generate >/dev/null 2>"$SCRATCH/generate.$$.err" || { cat "$SCRATCH/generate.$$.err" >&2; rm -f "$SCRATCH/generate.$$.err"; return 1; }
    rm -f "$SCRATCH/generate.$$.err"
  fi
  perl "$KM_CORE" check || rc=1
  check_topics || rc=1
  [ "$rc" -eq 0 ] && echo "knowledge-map: OK ($PROVENANCE_NOTE; $TOPICS_NOTE)" >&2
  return "$rc"
}

self_test() {
  local T="$SCRATCH/selftest.$$" pass=0 fail=0 out rc
  rm -rf "$T"; mkdir -p "$T/repo/docs/knowledge" "$T/repo/knowledge-map"
  # a scratch repository: this bundle's own scripts and records, three cards, a register of two topics
  cp -R "$BUNDLE/scripts" "$T/repo/knowledge-map/scripts"
  cp "$BUNDLE/canonical_core.tsv" "$BUNDLE/core_delta.patch" "$T/repo/knowledge-map/"
  printf '# topic\twhat\nalpha\tfirst\nbeta\tsecond\n' >"$T/repo/knowledge-map/topics.tsv"
  card() { # id topic-line title
    printf -- '---\nid: %s\n%stitle: %s\nanswers:\n  - "what is %s"\ndate: 2026-01-01\nevidence: >-\n  a file\n  and another\n---\n\nbody\n' "$1" "$2" "$3" "$1" >"$T/repo/docs/knowledge/$1.md"
  }
  card one-fact $'topic: alpha\n' "One"; card two-fact $'topic: alpha\n' "Two"; card three-fact $'topic: beta\n' "Three"
  local CHECK=(env -u KM_ROOT -u KM_SCAN_DIRS -u KM_OUTPUT -u KM_SHARD_DIR -u KM_QUERY_CACHE_DIR -u KM_TITLE -u KM_TOPIC_FIELD -u KM_TOPIC_REGISTER -u KM_DEST_ROOT bash "$T/repo/knowledge-map/scripts/check_knowledge_map.sh")
  local QUERY=(env -u KM_ROOT -u KM_SCAN_DIRS -u KM_OUTPUT -u KM_SHARD_DIR -u KM_QUERY_CACHE_DIR -u KM_TITLE -u KM_TOPIC_FIELD -u KM_TOPIC_REGISTER -u KM_DEST_ROOT bash "$T/repo/knowledge-map/scripts/query_knowledge_map.sh")
  arm() { # title want_rc needle
    if [ "$rc" = "$2" ] && printf '%s' "$out" | grep -qF -- "$3"; then pass=$((pass + 1)); echo "  PASS  $1"
    else fail=$((fail + 1)); echo "  FAIL  $1 (rc=$rc, wanted $2 and \`$3\`)"; printf '%s\n' "$out" | tail -4 | sed 's/^/        /'; fi
  }
  run() { rc=0; out="$("${CHECK[@]}" 2>&1)" || rc=$?; }

  run; arm "a checkout with no local view gets one written and is held: three cards, two topics" 0 "the local views were absent"
  [ -f "$T/repo/knowledge-map/generated/alpha.md" ] && [ -f "$T/repo/knowledge-map/generated/beta.md" ] && [ -f "$T/repo/KNOWLEDGE_MAP.md" ] || { fail=$((fail + 1)); echo "  FAIL  the views are not where the scratch repository is"; }
  run; arm "with the views present the check passes and names the provenance and the topics" 0 "plus the recorded patch; 2 topics, each registered and used"
  rc=0; out="$("${QUERY[@]}" 'what is two' 2>&1)" || rc=$?; arm "a question is answered from the shards with its card's path" 0 "docs/knowledge/two-fact.md"

  sed -i.bak 's/^title: Two$/title: Two, edited/' "$T/repo/docs/knowledge/two-fact.md"
  run; arm "RED: a card edited after the views were written: the views are out of sync" 1 "out of sync with canonical facts"
  mv "$T/repo/docs/knowledge/two-fact.md.bak" "$T/repo/docs/knowledge/two-fact.md"

  card two-fact $'topic: gamma\n' "Two"; rm -rf "$T/repo/knowledge-map/generated" "$T/repo/KNOWLEDGE_MAP.md"
  run; arm "RED: a card declares a topic the register does not hold" 1 "topic \`gamma\` is not a row of knowledge-map/topics.tsv"
  card two-fact "" "Two"; rm -rf "$T/repo/knowledge-map/generated" "$T/repo/KNOWLEDGE_MAP.md"
  run; arm "RED: a card declares no topic: the fallback (the first two words of its id) is not a registered topic" 1 "topic \`two-fact\` is not a row"
  card two-fact $'topic: alpha\n' "Two"; card three-fact $'topic: alpha\n' "Three"; rm -rf "$T/repo/knowledge-map/generated" "$T/repo/KNOWLEDGE_MAP.md"
  run; arm "RED: a registered topic no card declares" 1 "registers \`beta\` and no card declares it"
  card three-fact $'topic: beta\n' "Three"; rm -rf "$T/repo/knowledge-map/generated" "$T/repo/KNOWLEDGE_MAP.md"

  printf '\n# a line the patch does not record\n' >>"$T/repo/knowledge-map/scripts/knowledge_map.pl"
  run; arm "RED: the core holds a change the patch does not record" 1 "is not the canonical core"
  cp "$BUNDLE/scripts/knowledge_map.pl" "$T/repo/knowledge-map/scripts/knowledge_map.pl"
  sed -i.bak 's/^my \$topic_field = .*$/my $topic_field = q{topic};/' "$T/repo/knowledge-map/scripts/knowledge_map.pl"
  run; arm "RED: a line the patch added is changed: the patch does not come back out" 1 "does not come back out"
  cp "$BUNDLE/scripts/knowledge_map.pl" "$T/repo/knowledge-map/scripts/knowledge_map.pl"; rm -f "$T/repo/knowledge-map/scripts/knowledge_map.pl.bak"

  printf -- '---\nid: long-fact\ntopic: beta\ntitle: Long\nanswers:\n  - "what is long"\ndate: 2026-01-01\nevidence: %s\n---\n' "$(head -c 900 /dev/zero | tr '\0' 'x')" >"$T/repo/docs/knowledge/long-fact.md"
  run; arm "RED: a card with a line over the bound is refused by the core" 1 "card line width"
  rm -f "$T/repo/docs/knowledge/long-fact.md"
  run; arm "back to the first state: the check passes again" 0 "knowledge-map: OK"

  rm -rf "$T"
  echo "KNOWLEDGE-MAP-SELF-TEST: pass=$pass fail=$fail"
  [ "$fail" -eq 0 ]
}

case "${1:-}" in
  --self-test) self_test ;;
  '') run_check ;;
  *) printf 'Usage: %s [--self-test]\n' "$0" >&2; exit 2 ;;
esac
