#!/usr/bin/env bash
# scripts/replay_doctrines_fresh_clone.sh — the doctrines, run where the hosted runner runs them: in a clone of ONE
# commit that has built nothing and generated nothing.
#
# CI-PARITY-GATE-ROT.129 (2026-12-08). The hosted job `memory-architecture-gate` runs `bash scripts/check_doctrines.sh` in
# a fresh checkout. The pre-commit hook runs the same driver in the working tree, where the frontend binary is built and
# `generated/` holds the parsers. A doctrine that passes only with those is green at every commit and red at the push.
# Measured twice, each time by the hosted run and after the commits were published: leaf .121 (2026-10-19, five
# instruments) and leaf .129 (2026-12-08, two). This script is that hosted run made on this machine: it clones the
# commit, runs the driver in the clone and reports the driver's verdict. `.githooks/pre-push` calls it for each commit a
# push would publish, so the red is read before the publication and not after. Its self-test runs at every commit
# (doctrine SV-CEREMONY-INSTRUMENTS), and that gate refuses a hook that no longer calls it.
#
# USAGE (from anywhere inside the repository)
#   bash scripts/replay_doctrines_fresh_clone.sh [COMMIT]    # default HEAD
#   bash scripts/replay_doctrines_fresh_clone.sh --self-test
#
# EXIT 0 the driver passes in the clone (the clone is removed); 1 it fails there (the clone and the log are kept, and
# their paths printed); 2 the commit cannot be read or the clone cannot be made.
#
# WHAT IT IS NOT. The hosted runner: this is the same commit, the same driver, nothing built, nothing generated, no
# submodule content, but this machine's system, shell tools and Python. A defect that needs Linux, GNU tools or the
# runner's Python to show is not seen here (leaf .119(c) keeps that part).
#
# KNOBS, for the self-test: PGEN_FRESH_CLONE_ROOT (the repository to clone; default: the one this script is in),
# PGEN_FRESH_CLONE_DRIVER (the command run in the clone; default: bash scripts/check_doctrines.sh).
set -u
TAG="FRESH-CLONE-DOCTRINES"
# Git exports GIT_DIR and friends to a hook; a clone and the commands inside it must not inherit them.
clean() { env -u GIT_DIR -u GIT_INDEX_FILE -u GIT_WORK_TREE -u GIT_PREFIX -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES "$@"; }

replay() { # replay COMMIT — prints the verdict line; returns 0, 1 or 2
  local root commit sha short work log rc start secs
  root="${PGEN_FRESH_CLONE_ROOT:-$(clean git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel 2>/dev/null)}"
  [ -n "$root" ] && [ -d "$root" ] || { echo "$TAG: REFUSED — no repository found" >&2; return 2; }
  commit="${1:-HEAD}"
  sha=$(clean git -C "$root" rev-parse --verify --quiet "$commit^{commit}") ||
    { echo "$TAG: REFUSED — \`$commit\` names no commit of $root" >&2; return 2; }
  short=$(printf '%s' "$sha" | cut -c1-9)
  work="$root/rust/target/fresh_clone_doctrines/$short.$$"
  log="$work/doctrines.log"
  rm -rf "$work"; mkdir -p "$work" || { echo "$TAG: REFUSED — cannot create $work" >&2; return 2; }
  start=$(date +%s)
  clean git clone --quiet --no-checkout "$root" "$work/clone" 2>"$work/clone.err" &&
    clean git -C "$work/clone" checkout --quiet --detach "$sha" 2>>"$work/clone.err" ||
    { echo "$TAG: REFUSED — the clone of $short could not be made: $(tail -1 "$work/clone.err")" >&2; return 2; }
  # stdin is closed: under the push hook it holds the refs the hook's loop has yet to read.
  (cd "$work/clone" && clean ${PGEN_FRESH_CLONE_DRIVER:-bash scripts/check_doctrines.sh}) >"$log" 2>&1 </dev/null
  rc=$?
  secs=$(( $(date +%s) - start ))
  if [ "$rc" = 0 ]; then
    grep -E '^scope: ' "$log" | sed 's/^/  /' >&2
    rm -rf "$work"
    rmdir "$root/rust/target/fresh_clone_doctrines" 2>/dev/null
    echo "$TAG: OK commit=$short the doctrines pass in a clone that has built and generated nothing (${secs}s)"
    return 0
  fi
  # the failing lines: a refusal arm that passed also holds these words, behind a tick
  grep -E '✗|BREACH —|REFUSED —' "$log" | grep -v '✓' | cut -c1-400 | sed 's/^/  /' >&2
  echo "$TAG: FAILED commit=$short the driver exited $rc in a clone that has built and generated nothing (${secs}s); the hosted doctrine job would be red on this commit. Kept: $work/clone and $log" >&2
  return 1
}

selftest() {
  local t pass=0 fail=0 out rc here
  # The scratch repository lives under this repository's ignored build directory: project data stays on its volume.
  here=$(clean git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel 2>/dev/null) ||
    { echo "$TAG: REFUSED — the self-test finds no repository to hold its scratch directory" >&2; return 2; }
  t="$here/rust/target/fresh_clone_selftest.$$"
  rm -rf "$t"; mkdir -p "$t" || return 2
  arm() { # title want-rc got-rc
    if [ "$3" = "$2" ]; then pass=$((pass + 1)); echo "  ✓ $1 rc=$3"; else fail=$((fail + 1)); echo "  ✗ $1 rc=$3 (want $2)"; fi
  }
  # A scratch repository of one commit. Its driver passes only where `built_marker` is absent: the marker is in the
  # scratch work tree and untracked, as a built binary is, so a pass proves the driver ran in the clone.
  mkdir -p "$t/repo/scripts" "$t/repo/rust" && (
    cd "$t/repo" && clean git init --quiet . && clean git config user.email selftest@example.invalid &&
    clean git config user.name selftest &&
    printf '%s\n' '#!/usr/bin/env bash' 'if [ -e built_marker ]; then echo "ran where the marker is"; exit 1; fi' \
      'echo "scope: the stub driver ran in $(basename "$PWD")"; exit 0' > scripts/check_doctrines.sh &&
    printf 'target/\n' > rust/.gitignore && : > tracked.txt &&
    clean git add scripts/check_doctrines.sh rust/.gitignore tracked.txt &&
    clean git -c core.hooksPath=/dev/null -c commit.gpgsign=false commit --quiet -m one && : > built_marker
  ) || { echo "  ✗ the scratch repository could not be made"; rm -rf "$t"; return 2; }
  out=$(PGEN_FRESH_CLONE_ROOT="$t/repo" replay HEAD 2>&1); rc=$?
  arm "a driver that passes in the clone: OK" 0 "$rc"
  printf '%s\n' "$out" | grep -q "^$TAG: OK commit=" ; arm "the OK line is printed" 0 "$?"
  [ ! -e "$t/repo/rust/target/fresh_clone_doctrines" ]; arm "a passing clone is removed" 0 "$?"
  out=$(cd "$t/repo" && bash scripts/check_doctrines.sh 2>&1); arm "control: the same driver fails in the work tree, where the marker is" 1 "$?"
  out=$(PGEN_FRESH_CLONE_ROOT="$t/repo" PGEN_FRESH_CLONE_DRIVER=false replay HEAD 2>&1); rc=$?
  arm "a driver that fails in the clone: FAILED" 1 "$rc"
  printf '%s\n' "$out" | grep -q "^$TAG: FAILED commit=.*Kept: " ; arm "the FAILED line names what is kept" 0 "$?"
  ls -d "$t"/repo/rust/target/fresh_clone_doctrines/*/clone >/dev/null 2>&1; arm "a failing clone is kept" 0 "$?"
  out=$(PGEN_FRESH_CLONE_ROOT="$t/repo" replay no-such-commit-here 2>&1); arm "a name that is no commit REFUSES" 2 "$?"
  out=$(PGEN_FRESH_CLONE_ROOT="$t/no-such-directory" replay HEAD 2>&1); arm "no repository REFUSES" 2 "$?"
  rm -rf "$t"
  echo "FRESH-CLONE-DOCTRINES-SELF-TEST: pass=$pass fail=$fail"
  [ "$fail" = 0 ]
}

case "${1:-}" in
  --self-test) selftest; exit $? ;;
  -*) echo "$TAG: REFUSED — unknown option \`$1\`" >&2; exit 2 ;;
  *) replay "${1:-HEAD}"; exit $? ;;
esac
