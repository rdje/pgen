#!/usr/bin/env bash
# HANDOFF BACKGROUND-JOB CENSUS — director standing rule, 2026-08-30.
#
#   "at a handoff point, that is whenever I am ready to /exit, ensure there is
#    no background job running."
#
# WHY THIS EXISTS. PGEN-ENGINE-UNIVERSAL-SERVICES-0134 opened on a tree that layer A
# said was clean and that was in fact being REWRITTEN under it: a chain.sh from a
# session that no longer existed had been running for 1 h 24 m and was overwriting
# three TRACKED artifacts of an already-CLOSED leaf, at a different measurement
# configuration, with its log gone with the session. A background job outlives the
# session that spawned it, and its output paths are files the next session trusts (tracked files then).
#
# ⛔ HOW IT DETECTS — PATTERN-FREE, and that is the whole point (`.77`(b)).
# The first cut matched COMMAND LINES against a list of project tokens, and the director
# refuted it in one question: `caffeinate -i -t 300`, spawned by this session with its cwd
# inside the repo, was invisible to it because "caffeinate" was not on the list. A census
# built from a list of things you thought of cannot see the thing you did not.
#
# So detection is now a property, not a vocabulary — ONE `lsof` call over this uid:
#   * OPEN HANDLE under the repo (any fd, including `txt`, the executing image) -> PROJECT WORK
#   * command line naming this checkout                                          -> PROJECT WORK
#   * cwd under the repo but ZERO handles and no project token                   -> ADVISORY
# ⭐ The cwd/handle split is the discriminator that stops it crying wolf, and it is principled
# rather than an allowlist: **cwd is INHERITED**, so every shell and helper this session spawns
# has one, while a process actually doing project work holds a FILE. Measured: `caffeinate`
# reports `fd=cwd` under the repo and zero handles.
#
# ⛔ SCOPE — a HANDOFF check, deliberately NOT a doctrine and NOT wired into .githooks/pre-commit.
# A commit may legitimately land while a job runs: the pause-signal directive's own rule 3 says to
# commit completed work FIRST and then wait. A commit-blocking form would punish exactly the
# behaviour that directive asks for.
#
# HONEST LIMIT, stated so a green verdict is not over-read: it censuses THIS uid's processes, so a
# project job running as another user is not seen; and a process that has finished its writes and
# closed every handle, with a command line naming no repo path and a cwd outside, is invisible to
# both arms. It excludes the caller's own ancestry, and this script plus the harness wrapper are
# also excluded by name because that ancestry walk can truncate when an intermediate shell exits.
#
# Usage:  bash scripts/check_no_background_jobs.sh [--all]
#   --all  also list ADVISORY rows (inherited-cwd session infrastructure); never changes the exit code
# Exit:   0 = no project work running · 1 = project work still running · 2 = usage error, or a control of this
#         reader read wrongly (it then says nothing about the host)

set -uo pipefail

SHOW_ALL=""
case "${1:-}" in
  -h|--help) sed -n '2,40p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; exit 0 ;;
  --all) SHOW_ALL=1 ;;
  "") : ;;
  *) printf 'usage: bash scripts/check_no_background_jobs.sh [--all]\n' >&2; exit 2 ;;
esac

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)" || exit 2

# The caller's own ancestry: this script, the shell that ran it, the harness above that.
# ⚠️ This walk CAN TRUNCATE if an intermediate shell has already exited and the caller is
# reparented (observed once, not reliably reproducible) — hence the by-name arm further down.
ancestry() {
  local p="${1:-$$}" guard=0
  while [ -n "$p" ] && [ "$p" -gt 1 ] 2>/dev/null && [ "$guard" -lt 64 ]; do
    printf '%s\n' "$p"
    p="$(ps -o ppid= -p "$p" 2>/dev/null | tr -d '[:space:]')"
    guard=$((guard + 1))
  done
}
EXCLUDE=" $(ancestry "$$" | tr '\n' ' ') "

# ⛔ ENGINE-UNIVERSAL-SERVICES.77, resolved 2026-09-24 (routed by SV-CORPUS-GRAD.31): a process that holds a repo
# handle is the right signal, and TWO classes of it are not jobs — the terminal's own git-badge probe
# (iTerm's `pidinfo --git-state <repo>`, a ~3 s helper respawned with a NEW pid on every poll) and git's
# own post-commit `maintenance run --auto` (detached, seconds). Both were read as `STILL RUNNING` on idle,
# clean trees at every handoff of 2026-09-24. The discriminator is LIFETIME, never a token list: the
# census samples TWICE, ${PGEN_HANDOFF_RESAMPLE_S:-5} s apart, and a candidate is a JOB only when the
# same pid with the same command is present in both samples; one seen once is reported as transient.
# RED control (measured): `tail -f README.md &` is present at both samples and blocks; a `cat README.md`
# reader is gone by the second and does not.
# ⛔ OPS-MEMSAFE.12 (2026-11-19, `PGEN-OPS-MEMSAFE-0040`). "The command line names a repo path" was a substring test over
# the whole line, and ANOTHER repository's guarded job read as this project's: `<other>/scripts/host_guard.py run --root
# <other> -- /usr/bin/env -i PATH=…:<repo>/fx/perl/bin:<repo>/tools:… make …`, its cwd in the other repository and no
# handle here; the user's PATH holds three directories of this repository. The line is now read WORD BY WORD:
#   * in a word, the repository root must END the word, or be followed by `/` or by a closing delimiter: a sibling
#     directory whose name merely starts with this one's is another place;
#   * an environment assignment handed on (`NAME=value`, the name a shell identifier) whose value, read as a
#     `:`-separated list, has an element OUTSIDE this repository is the user's environment passing through (a search
#     path), not a pointer at this project: that word is not read. A property, not a list of variable names: an
#     assignment whose every element is under the repository (`HOME=<repo>`, `PGEN_PARSER_LIBS_DIR=<repo>/parser_libs`,
#     `X=<repo>/a:<repo>/b`) still names it. (A one-element value outside the repository is skipped too, and names
#     nothing either way: a "two or more elements" test was written first and a mutant showed it decides nothing.)
word_names_repo() { # $1 = one word (or one list element); 0 when it names this repository or a path under it
  local rest="$1"
  while :; do
    case "$rest" in *"$REPO_ROOT"*) ;; *) return 1 ;; esac
    rest="${rest#*"$REPO_ROOT"}"
    case "$rest" in ''|/*|[\"\':\)\],\;]*) return 0 ;; esac
  done
}
mixed_list() { # $1 = an assignment's value; 0 when one of its `:`-separated elements is outside this repository
  local part parts outside=0
  IFS=':' read -r -a parts <<< "$1"
  [ "${#parts[@]}" -gt 0 ] || return 1 # an empty value; and bash 3.2 under `set -u` refuses to expand an empty array
  for part in "${parts[@]}"; do
    [ -n "$part" ] || continue
    word_names_repo "$part" || outside=1
  done
  [ "$outside" = 1 ]
}
names_repo_of() { # $1 = a command line as ps prints it; 0 when one of its words names this repository
  local word words
  case "$1" in *"$REPO_ROOT"*) ;; *) return 1 ;; esac
  read -r -a words <<< "$1"
  [ "${#words[@]}" -gt 0 ] || return 1
  for word in "${words[@]}"; do
    case "$word" in
      [A-Za-z_]*=*)
        case "${word%%=*}" in
          *[!A-Za-z0-9_]*) ;;
          *) if mixed_list "${word#*=}"; then continue; fi ;;
        esac ;;
    esac
    word_names_repo "$word" && return 0
  done
  return 1
}

# The reader's ground truth, on EVERY invocation (milliseconds): a control that reads wrongly REFUSES before any
# process is judged. `@R@` is the repository root; the first cell is whether the line names the repository.
names_repo_controls() {
  local want line got
  while IFS='|' read -r want line; do
    [ -n "$line" ] || continue
    line="${line//@R@/$REPO_ROOT}"
    if names_repo_of "$line"; then got=1; else got=0; fi
    if [ "$got" != "$want" ]; then
      printf 'handoff: REFUSED (2) — control: `%s` read named=%s, wanted %s; nothing is said about the host\n' "$line" "$got" "$want" >&2
      exit 2
    fi
  done <<'CONTROLS'
0|python3 -I -B /elsewhere/guard.py run --root /elsewhere -- /usr/bin/env -i PATH=/usr/bin:@R@/fx/perl/bin:@R@/tools make all
0|tool --lib=/elsewhere PERL5LIB=/opt/lib:@R@/fx/perl/lib run
0|tail -f @R@2/README.md
0|tool @R@2/x:@R@-old/y
1|/usr/bin/env -i HOME=@R@ true
1|timeout 600 env PGEN_PARSER_LIBS_DIR=@R@/parser_libs tool
1|env PGEN_DIRS=@R@/a:@R@/b tool
1|bash @R@/scripts/check_doctrines.sh
1|FOO=1 bash @R@/scripts/x.sh
1|FOO= bash @R@/scripts/x.sh
1|python3 tool.py --root=@R@
1|tool --dirs=@R@:/elsewhere
1|tool @R@2/x:@R@
1|caffeinate -i -t 300 @R@
1|python3 -c os.chdir('@R@')
CONTROLS
}
names_repo_controls

sample() {
# ONE lsof call, pattern-free: which pids hold a repo FILE, and which merely inherited a repo cwd.
LSOF="$(lsof -u "$(id -u)" -Fpfn 2>/dev/null | awk -v R="$REPO_ROOT/" -v RE="$REPO_ROOT" '
  /^p/ { pid = substr($0, 2); next }
  /^f/ { fd  = substr($0, 2); next }
  /^n/ { n = substr($0, 2)
         if (index(n, R) == 1 || n == RE) { if (fd == "cwd") c[pid] = 1; else h[pid]++ } }
  END  { for (p in c) printf "%s cwd %d\n", p, h[p] + 0
         for (p in h) if (!(p in c)) printf "%s hnd %d\n", p, h[p] }')"

cwd_in_repo()  { printf '%s\n' "$LSOF" | grep -q "^$1 cwd "; }
handles_of()   { printf '%s\n' "$LSOF" | awk -v p="$1" '$1==p {print $3; exit}'; }

SNAP="$(ps -Ao pid=,etime=,command= 2>/dev/null)"
BLOCKING=""; ADVISORY=""

while IFS= read -r line; do
  line="${line#"${line%%[![:space:]]*}"}"     # ps PADS its pid column; without this trim the pid
  [ -n "$line" ] || continue                  # below is EMPTY and the exclusion silently never fires
  pid="${line%% *}"
  case "$pid" in ''|*[!0-9]*) continue ;; esac
  case "$EXCLUDE" in *" $pid "*) continue ;; esac
  cmd="${line#* }"; cmd="${cmd#* }"
  case "$cmd" in
    *check_no_background_jobs.sh*|*.claude/shell-snapshots*) continue ;;
  esac

  h="$(handles_of "$pid")"; h="${h:-0}"
  incwd=0; cwd_in_repo "$pid" && incwd=1
  names_repo=0; names_repo_of "$cmd" && names_repo=1

  if [ "$h" -gt 0 ] || [ "$names_repo" = 1 ]; then
    BLOCKING="${BLOCKING}${line}"$'\n'
  elif [ "$incwd" = 1 ]; then
    ADVISORY="${ADVISORY}[inherited cwd, 0 repo handles] ${line}"$'\n'
  fi
done < <(printf '%s\n' "$SNAP")

BLOCKING="$(printf '%s' "$BLOCKING" | sed '/^$/d')"
ADVISORY="$(printf '%s' "$ADVISORY" | sed '/^$/d')"
}
sample
TRANSIENT=""
if [ -n "$BLOCKING" ]; then
  FIRST="$BLOCKING"
  sleep "${PGEN_HANDOFF_RESAMPLE_S:-5}"
  sample
  SECOND="$BLOCKING"; BLOCKING=""
  # a job is present in BOTH samples: same pid, same command (etime differs, so compare without it)
  # a row is `pid etime command…`; the command is everything after the two leading fields (etime moves between samples)
  cmd_of() { printf '%s' "$1" | awk '{ $1 = ""; $2 = ""; sub(/^[ \t]+/, ""); print }'; }
  while IFS= read -r line; do
    [ -n "$line" ] || continue
    pid="${line%% *}"; cmd="$(cmd_of "$line")"; persistent=0
    while IFS= read -r l2; do
      [ -n "$l2" ] || continue
      [ "${l2%% *}" = "$pid" ] || continue
      [ "$(cmd_of "$l2")" = "$cmd" ] && persistent=1
    done < <(printf '%s\n' "$SECOND")
    if [ "$persistent" = 1 ]; then BLOCKING="${BLOCKING}${line}"$'\n'; else TRANSIENT="${TRANSIENT}${line}"$'\n'; fi
  done < <(printf '%s\n' "$FIRST")
  BLOCKING="$(printf '%s' "$BLOCKING" | sed '/^$/d')"
  TRANSIENT="$(printf '%s' "$TRANSIENT" | sed '/^$/d')"
fi

if [ -n "$BLOCKING" ]; then
  printf 'handoff: %s project-owned process(es) STILL RUNNING — not handoff-ready:\n\n' \
    "$(printf '%s\n' "$BLOCKING" | wc -l | tr -d ' ')"
  printf '%s\n' "$BLOCKING" | sed 's/^/  /'
  printf '\nKill them AND THEIR CHILDREN — a parent'"'"'s death does not propagate (measured: killing\n'
  printf 'a ladder left two probe children running) — then re-run this until it is empty.\n'
  exit 1
fi

printf 'handoff: OK — no project-owned background job is running (repo %s)\n' "$REPO_ROOT"
if [ -n "$TRANSIENT" ]; then
  printf '  (transient: %s process(es) held a repo handle at the first sample and were gone %ss later — a terminal git-badge probe or git'"'"'s own post-commit maintenance, not a job:)\n' "$(printf '%s\n' "$TRANSIENT" | wc -l | tr -d ' ')" "${PGEN_HANDOFF_RESAMPLE_S:-5}"
  printf '%s\n' "$TRANSIENT" | sed 's/^/    /'
fi
if [ -n "$ADVISORY" ]; then
  n="$(printf '%s\n' "$ADVISORY" | wc -l | tr -d ' ')"
  if [ -n "$SHOW_ALL" ]; then
    printf '  advisory: %s session process(es) hold an inherited cwd but no repo handle:\n' "$n"
    printf '%s\n' "$ADVISORY" | sed 's/^/    /'
  else
    printf '  (advisory: %s session process(es) with an inherited repo cwd and 0 repo handles; --all to list)\n' "$n"
  fi
fi
exit 0
