#!/usr/bin/env bash
# scripts/run_with_room_guard.sh — one chain step under the RAM policy: wait for room, run under the memory guard, and when the
# guard stops the step for the host's sake, wait for room again and run it again.
#
# SV-CORPUS-GRAD.13c.2v.28 (2026-11-07), promoted from the scratch copy every svpp release cloned since OPS-MEMSAFE.8. The clones
# carried their own release's directory as a constant, and the same habit is what sent 1.0.12's re-key comparator to the wrong
# baseline. This one names no release.
#
# THE RULE (session directive §23): only the guard stops a job. It stops one when Memory Used is over 90 % and still rising (exit
# 93) and refuses a launch at 86 % (exit 96); either way nothing is wrong with the step, so wait until usage is back at or under the
# level and run it again, at most three times. Any other guard stop (95 disk, 97 the step's own RSS budget, 98 free floor) says
# the chain cannot go on as it is, so it leaves the halt marker and exits with that code. A child's own exit code passes through.
#
# ENVIRONMENT
#   ROOM_PCT            the Memory Used level a step may start at (default 80, the policy's restart level; the release build
#                       exports 50, from its measured 8.9-11.6 GB peak on this 24 GB host)
#   ROOM_HALT_MARKER    the file to touch when the chain must stop (optional; a chain checks it before its next step)
# USAGE: bash scripts/run_with_room_guard.sh --budget-mb N --timeout-s N -- <command…>   (the guard's own arguments)
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
halt() { [ -n "${ROOM_HALT_MARKER:-}" ] && touch "$ROOM_HALT_MARKER"; return 0; }
used() {
  local page total
  page=$(sysctl -n hw.pagesize); total=$(sysctl -n hw.memsize)
  vm_stat | awk -v p="$page" -v t="$total" '/Anonymous pages/{a=$3} /Pages purgeable/{g=$3} /wired down/{w=$4} /occupied by compressor/{c=$5} END{printf "%d",100*(a-g+w+c)*p/t}'
}
wait_room() {
  local level=$1 waited=0
  while [ "$(used)" -gt "$level" ]; do
    [ $((waited % 600)) = 0 ] && echo "room-guard: Memory Used $(used)% > ${level}%, waited ${waited}s" >&2
    sleep 30; waited=$((waited + 30))
  done
}
level=${ROOM_PCT:-80}
for attempt in 1 2 3; do
  wait_room "$level"
  bash "$ROOT/scripts/run_with_memory_guard.sh" "$@"; rc=$?
  case $rc in
    93|96) echo "room-guard: attempt $attempt stopped by the guard (rc=$rc); waiting for ${level}% again" >&2
           level=$(( level > 55 ? level - 5 : level )) ;;
    95|97|98) halt; echo "room-guard: rc=$rc — the chain stops at its next step" >&2; exit "$rc" ;;
    *) exit "$rc" ;;
  esac
done
halt; echo "room-guard: three stops — the chain stops at its next step" >&2; exit 93
