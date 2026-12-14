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
#   ROOM_DEADLINE_EPOCH the end of a granted window, in epoch seconds (optional; OPS-MEMSAFE.14, 2026-12-14). On the shared
#                       host a workload runs in a window with an end, and this wrapper used to wait for room and to retry
#                       without a bound. With a deadline it stops waiting, and starts no attempt, once fewer than
#                       ROOM_MIN_STEP_S seconds are left (exit 92, halt marker), and it caps the guard's --timeout-s at the
#                       seconds left, adding one when the step has none. Unset or 0: as before, statement for statement.
#   ROOM_MIN_STEP_S     the least time worth starting a step in (default 60, at least 1)
# EXIT 92 is this wrapper's own: the window closed before the step could start. Proof of the deadline's behaviour:
# python3 scripts/room_guard_deadline_probe.py
# USAGE: bash scripts/run_with_room_guard.sh --budget-mb N --timeout-s N -- <command…>   (the guard's own arguments)
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
halt() { [ -n "${ROOM_HALT_MARKER:-}" ] && touch "$ROOM_HALT_MARKER"; return 0; }
used() {
  local page total
  page=$(sysctl -n hw.pagesize); total=$(sysctl -n hw.memsize)
  vm_stat | awk -v p="$page" -v t="$total" '/Anonymous pages/{a=$3} /Pages purgeable/{g=$3} /wired down/{w=$4} /occupied by compressor/{c=$5} END{printf "%d",100*(a-g+w+c)*p/t}'
}
deadline=${ROOM_DEADLINE_EPOCH:-0}; min_step=${ROOM_MIN_STEP_S:-60}
for v in "$deadline" "$min_step"; do
  case "$v" in ''|*[!0-9]*) echo "room-guard: ROOM_DEADLINE_EPOCH and ROOM_MIN_STEP_S are whole seconds, not '$v'" >&2; exit 2 ;; esac
done
[ "$min_step" -ge 1 ] || min_step=1
left() { echo $(( deadline - $(date +%s) )); }
window_closed() { [ "$deadline" -gt 0 ] && [ "$(left)" -lt "$min_step" ]; }
stop_window() {
  halt; echo "room-guard: $(left)s before the deadline, under ${min_step}s — the step is not started; the chain stops at its next step" >&2
  exit 92
}
# The guard's arguments with --timeout-s capped at $1 seconds (added when the step has none), left in ARGS.
cap_timeout() {
  local cap=$1 seen=0 v; shift
  ARGS=()
  while [ $# -gt 0 ]; do
    case "$1" in
      --timeout-s) v=${2:-0}; case "$v" in ''|*[!0-9]*) v=0 ;; esac
                   { [ "$v" -gt 0 ] && [ "$v" -le "$cap" ]; } || v=$cap
                   ARGS+=(--timeout-s "$v"); seen=1; shift; [ $# -gt 0 ] && shift ;;
      --) [ "$seen" = 1 ] || ARGS+=(--timeout-s "$cap"); ARGS+=("$@"); return 0 ;;
      *) ARGS+=("$1"); shift ;;
    esac
  done
}
wait_room() {
  local level=$1 waited=0
  while [ "$(used)" -gt "$level" ]; do
    window_closed && return 1
    [ $((waited % 600)) = 0 ] && echo "room-guard: Memory Used $(used)% > ${level}%, waited ${waited}s" >&2
    sleep 30; waited=$((waited + 30))
  done
}
level=${ROOM_PCT:-80}
for attempt in 1 2 3; do
  wait_room "$level" || stop_window
  if [ "$deadline" -gt 0 ]; then
    window_closed && stop_window
    cap_timeout "$(left)" "$@"
    bash "$ROOT/scripts/run_with_memory_guard.sh" "${ARGS[@]}"; rc=$?
  else
    bash "$ROOT/scripts/run_with_memory_guard.sh" "$@"; rc=$?
  fi
  case $rc in
    93|96) echo "room-guard: attempt $attempt stopped by the guard (rc=$rc); waiting for ${level}% again" >&2
           level=$(( level > 55 ? level - 5 : level )) ;;
    95|97|98) halt; echo "room-guard: rc=$rc — the chain stops at its next step" >&2; exit "$rc" ;;
    *) exit "$rc" ;;
  esac
done
halt; echo "room-guard: three stops — the chain stops at its next step" >&2; exit 93
