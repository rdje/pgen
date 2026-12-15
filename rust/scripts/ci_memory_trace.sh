#!/usr/bin/env bash
# ci_memory_trace.sh [--interval-s N] -- COMMAND [ARG ...]
# ci_memory_trace.sh --self-test
#
# CI-PARITY-GATE-ROT.130 (d), 2026-12-15. Runs COMMAND and, while it runs, prints one line about the HOST's memory
# every N seconds (default 30), the first one before COMMAND starts:
#
#   memory-trace: 14:55:58 total_mb=15995 available_mb=2110 swap_used_mb=3890 largest_rss_mb=11230 largest=rustc
#
# and at the end one line with the lowest `available_mb` and the highest `largest_rss_mb` it saw. COMMAND's exit
# status is this script's; its output is not touched.
#
# WHY. On 2026-12-08 the hosted unit-test job lost its runner twice in one compile (the crate with every family's
# generated parser). Both logs stop minutes before the runner went away and neither holds one figure about memory,
# so the cause could only be named as a candidate. With this trace the log shows what the runner held every 30 s up
# to its last uploaded line, on a job that is lost as on one that ends.
#
# WHO RUNS IT. The hosted regeneration step (`.github/actions/regenerate-parsers/action.yml`), the hosted
# unit-test step (`.github/workflows/lib-unit-test-gate.yml`), and the local mirror for the same two commands
# (`rust/scripts/ci_workflow_local_gate.sh`), so every mirror run executes this file as a runner would.
#
# WHAT IT IS NOT. It is not a guard: it stops nothing and has no budget (`scripts/run_with_memory_guard.sh` is the
# guard, and it reads macOS). It reads Linux from /proc/meminfo and macOS from sysctl and memory_pressure; where a
# figure cannot be read it prints `unreadable` for the line and goes on. A failure in here never fails COMMAND.
# `available_mb` is the kernel's MemAvailable on Linux; on macOS it is the free percentage of memory_pressure, which
# counts cached pages as free, so the two are not one quantity. The trace is written for the runner.
set -u

usage() {
  echo "usage: $0 [--interval-s N] -- COMMAND [ARG ...]   |   $0 --self-test" >&2
  exit 64
}

# One portable reading of the largest process: `ps axo` in the BSD spelling is read by Linux's procps and by macOS.
# On Linux `comm` is the program's name, on macOS its path, so the directories are cut off.
largest_process() {
  ps axo rss=,comm= 2>/dev/null | sort -rn |
    awk 'NR==1{rss=$1; $1=""; sub(/^ +/,""); n=$0; sub(/.*\//,"",n); gsub(/ /,"_",n);
               printf " largest_rss_mb=%d largest=%s", rss/1024, n; exit}'
}

sample() {
  local total free_pct swap
  if [[ -r "$MEMINFO" ]]; then
    awk '/^MemTotal:/{t=$2} /^MemAvailable:/{a=$2} /^SwapTotal:/{st=$2} /^SwapFree:/{sf=$2}
         END{printf "total_mb=%d available_mb=%d swap_used_mb=%d", t/1024, a/1024, (st-sf)/1024}' "$MEMINFO"
  else
    total="$(sysctl -n hw.memsize 2>/dev/null)" || return 1
    total=$(( total / 1048576 ))
    free_pct="$(memory_pressure 2>/dev/null | sed -n 's/.*free percentage: \([0-9]*\)%.*/\1/p' | tail -n 1)"
    [[ -n "$free_pct" ]] || return 1
    swap="$(sysctl -n vm.swapusage 2>/dev/null | sed -n 's/.*used = \([0-9]*\).*/\1/p')"
    printf 'total_mb=%d available_mb=%d swap_used_mb=%d' "$total" $(( total * free_pct / 100 )) "${swap:-0}"
  fi
  largest_process
}

emit_sample() {
  local line
  line="$(sample 2>/dev/null)" || line=""
  [[ "$line" == total_mb=*largest=* ]] || line="unreadable"
  line="memory-trace: $(date -u '+%H:%M:%S') $line"
  echo "$line"
  [[ -z "$STATE" ]] || echo "$line" >>"$STATE" 2>/dev/null
}

# The first sample is taken by the caller before COMMAND starts, so the loop sleeps first. The sleep is a child that
# is killed with the loop: an orphaned `sleep 30` would hold the log's pipe open for half a minute after COMMAND.
sampler() {
  local nap=""
  trap '[[ -z "$nap" ]] || kill "$nap" 2>/dev/null; exit 0' TERM
  while :; do
    sleep "$INTERVAL" >/dev/null 2>&1 &
    nap=$!
    wait "$nap"
    emit_sample
  done
}

self_test() {
  local me="$0" out rc fails=0 started lines canned
  check() {
    if eval "$2"; then echo "  ok    $1"; else echo "  FAIL  $1"; fails=$((fails + 1)); fi
  }
  local sample_re='^memory-trace: [0-9]{2}:[0-9]{2}:[0-9]{2} total_mb=[0-9]+ available_mb=[0-9]+ swap_used_mb=[0-9]+ largest_rss_mb=[0-9]+ largest=[^ ]+$'

  out="$(bash "$me" -- bash -c 'echo to-stdout; echo to-stderr >&2; exit 0' 2>&1)"; rc=$?
  check "a command that ends 0 gives 0" '[[ $rc -eq 0 ]]'
  check "its two streams pass through" 'grep -qx "to-stdout" <<<"$out" && grep -qx "to-stderr" <<<"$out"'
  check "a start line names the processors, the interval and the command" \
    'grep -Eq "^memory-trace: start cpus=[0-9]+ interval_s=30 cmd: bash -c " <<<"$out"'
  check "the first sample is printed although the command ended at once, every figure a number" \
    'grep -Eq "$sample_re" <<<"$out"'
  check "the last line reads exit=0 with a lowest available and a highest largest process" \
    'tail -n 1 <<<"$out" | grep -Eq "^memory-trace: done exit=0 elapsed_s=[0-9]+ samples=[1-9][0-9]* min_available_mb=[1-9][0-9]* peak_largest_rss_mb=[1-9][0-9]* largest=[^ ]+$"'

  out="$(bash "$me" -- bash -c 'exit 7' 2>&1)"; rc=$?
  check "a command that ends 7 gives 7" '[[ $rc -eq 7 ]]'
  check "and the last line reads exit=7" 'tail -n 1 <<<"$out" | grep -q "^memory-trace: done exit=7 "'

  out="$(bash "$me" --interval-s 1 -- sleep 3 2>&1)"; rc=$?
  lines="$(grep -Ec "$sample_re" <<<"$out")"
  check "a command of three seconds at a one-second interval gives three samples or more (read: $lines)" \
    '[[ $rc -eq 0 && $lines -ge 3 ]]'
  check "and its last line counts as many as were printed" \
    'tail -n 1 <<<"$out" | grep -q " samples=$lines "'

  mkdir -p "$STATE_DIR"
  canned="$STATE_DIR/self_test_meminfo.$$"
  printf '%s\n' 'MemTotal:       16379520 kB' 'MemFree:          301200 kB' 'MemAvailable:    2161459 kB' \
    'SwapCached:        91000 kB' 'SwapTotal:       4194300 kB' 'SwapFree:         210000 kB' >"$canned"
  out="$(PGEN_CI_MEMORY_TRACE_MEMINFO="$canned" bash "$me" -- true 2>&1)"
  rm -f "$canned"
  check "a runner's /proc/meminfo is read: 16379520, 2161459 and 4194300 less 210000 kB give 15995, 2110 and 3890 MB" \
    'grep -Eq "^memory-trace: [0-9:]{8} total_mb=15995 available_mb=2110 swap_used_mb=3890 largest_rss_mb=[0-9]+ largest=[^ ]+$" <<<"$out"'

  started=$SECONDS
  out="$(bash "$me" --interval-s 30 -- true 2>&1 | cat)"
  check "nothing of the trace outlives the command: a pipe on its output closes at once ($((SECONDS - started)) s, under 10)" \
    '[[ $((SECONDS - started)) -lt 10 ]]'

  bash "$me" >/dev/null 2>&1; rc=$?
  check "no command is refused with 64" '[[ $rc -eq 64 ]]'
  bash "$me" -- >/dev/null 2>&1; rc=$?
  check "an empty command is refused with 64" '[[ $rc -eq 64 ]]'
  bash "$me" --interval-s soon -- true >/dev/null 2>&1; rc=$?
  check "an interval that is no number is refused with 64" '[[ $rc -eq 64 ]]'
  bash "$me" --interval-s 0 -- true >/dev/null 2>&1; rc=$?
  check "an interval of zero is refused with 64" '[[ $rc -eq 64 ]]'
  bash "$me" -- /nonexistent/command >/dev/null 2>&1; rc=$?
  check "a command that cannot be run gives the shell's 127" '[[ $rc -eq 127 ]]'

  if [[ $fails -eq 0 ]]; then
    echo "CI-MEMORY-TRACE-SELF-TEST: OK"
  else
    echo "CI-MEMORY-TRACE-SELF-TEST: FAIL ($fails)"
    return 1
  fi
}

INTERVAL=30
# The samples are also kept in a file of the repository's ignored log directory (a runner uploads that directory),
# and the last line is computed from it.
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
STATE_DIR="${PGEN_CI_MEMORY_TRACE_DIR:-$ROOT/rust/target/generated_logs/ci_memory_trace}"
# A runner's figures are Linux's /proc/meminfo. The variable is the self-test's way to read that half on a Mac.
MEMINFO="${PGEN_CI_MEMORY_TRACE_MEMINFO:-/proc/meminfo}"
if [[ "${1:-}" == "--self-test" ]]; then
  self_test
  exit $?
fi
if [[ "${1:-}" == "--interval-s" ]]; then
  INTERVAL="${2:-}"
  shift 2 || usage
fi
[[ "$INTERVAL" =~ ^[1-9][0-9]*$ ]] || usage
[[ "${1:-}" == "--" ]] || usage
shift
[[ $# -gt 0 ]] || usage

STATE=""
if mkdir -p "$STATE_DIR" 2>/dev/null; then
  STATE="$STATE_DIR/trace.$(date -u '+%Y%m%dT%H%M%SZ').$$.log"
  : >"$STATE" 2>/dev/null || STATE=""
fi

echo "memory-trace: start cpus=$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 0) interval_s=$INTERVAL cmd: $*"
started=$SECONDS
emit_sample
sampler &
SAMPLER=$!
trap 'kill "$SAMPLER" 2>/dev/null' EXIT

"$@"
rc=$?

kill "$SAMPLER" 2>/dev/null
wait "$SAMPLER" 2>/dev/null
trap - EXIT
summary="samples=0"
if [[ -n "$STATE" && -s "$STATE" ]]; then
  summary="$(awk '
    { for (i = 1; i <= NF; i++) {
        split($i, kv, "=")
        if (kv[1] == "available_mb") { n++; if (low == "" || kv[2] + 0 < low) low = kv[2] + 0 }
        if (kv[1] == "largest_rss_mb" && kv[2] + 0 >= high) { high = kv[2] + 0; who = $(i + 1) }
      } }
    END { printf "samples=%d min_available_mb=%d peak_largest_rss_mb=%d %s", n, low, high, who }' "$STATE")"
fi
echo "memory-trace: done exit=$rc elapsed_s=$((SECONDS - started)) $summary"
exit "$rc"
