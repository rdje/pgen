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
# ⛔ OPS-MEMSAFE.15 (2026-12-14, `PGEN-OPS-MEMSAFE-0057`) — A PATH WATCH IS NOT A HELD FILE. An agent harness started
# Git's file-system monitor on this repository (`git … fsmonitor--daemon run`, a child of the harness, alive as long as
# the session) and the check blocked every handoff on it. What that process holds is what the system's file-event
# stream opens to notice a rename along a watched path: a read-only descriptor on the repository's ROOT directory and
# one on the root's PARENT directory. It holds no file of the repository, its working directory is outside, and its
# command line names no path here. That handle set is its own class, by property and not by the program's name:
#   * read-only handle on the root AND on the root's parent, nothing under the root,
#     cwd outside the repository, command line naming no path here                -> PATH WATCH (listed, not blocking)
# Each condition is needed (a control per condition, read on every invocation): the root held open WITHOUT its parent
# is a directory handle a job may write through (`openat`), and still blocks; so does a watch from a cwd inside the
# repository, a watch beside any handle under the root, and a watch whose command line names the repository.
# ⛔ OPS-MEMSAFE.16 (2026-12-19, `PGEN-OPS-MEMSAFE-0063`) — A WATCH HOLDS THE WHOLE CHAIN OF ITS ROOT'S ANCESTORS. The same
# monitor, started on a clone nested under rust/target, held read-only handles on the clone's root and on every directory
# above it: rust/target, rust, this root, its parent and beyond. Its handles under this root are then not the root alone,
# and the check blocked the §8 pass on it. The class now takes such a chain, by property:
#   * read-only DIRECTORY handles under the root that form ONE chain, each the parent of the next, from the root down,
#     with the root and its parent held as above and nothing else under the root                -> PATH WATCH
# A chain with a gap, two branches, a file in it, a write handle in it, a file beside it, no parent, or a cwd inside the
# repository still blocks (a control each). Whether the chain's end holds a `.git` is not asked (the controls would need a
# repository on disk to read it), so a chain of directories opened read-only from outside, ending anywhere, with nothing
# else held, reads as a watch: listed at every run, never hidden, like the root and parent alone.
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
# A PATH WATCH says what a process holds, not what it does with the events: a watcher that starts work on a change
# is seen through that work (the child holds a file, or runs from the repository). And a process that opened the root
# and the root's parent read-only from outside, holds nothing else at both samples and writes through the root's
# descriptor in between has the watch's handle set: it is listed as a path watch, never hidden, and read by a person.
#
# Usage:  bash scripts/check_no_background_jobs.sh [--all]
#   --all  also list ADVISORY rows (inherited-cwd session infrastructure); never changes the exit code
# Exit:   0 = no project work running · 1 = project work still running · 2 = usage error, or a control of one of
#         this check's two readers (command lines, handle sets) read wrongly (it then says nothing about the host)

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

# The handle reader (OPS-MEMSAFE.15). Standard input: `lsof -F pfan` records (per process `p<pid>`; per descriptor
# `f<fd>`, `a<access>`, `n<name>`, the name last). Output, one line per process that touches the repository:
#   <pid> cwd <handles>   its working directory is in the repository; <handles> counts every other descriptor there
#   <pid> hnd <handles>   working directory elsewhere, and it holds <handles> descriptors in the repository
#   <pid> wat <watches>   a PATH WATCH and nothing else: read-only descriptors on the repository's root and on the
#                         root's parent directory, under the root only read-only directories forming one chain from the
#                         root down (OPS-MEMSAFE.16), working directory elsewhere; <watches> counts the root and the chain
# A root descriptor that is not part of such a watch is a handle like any other. "Read-only descriptor" is `lsof`'s
# access mode `r`: a working directory, a program image and a root directory are printed with a blank mode, so a
# process that merely STANDS in the root's parent does not hold it. `acc` is emptied at each descriptor, so a mode
# `lsof` did not print is never read from the descriptor before it. (A type test, `DIR`, was written first and removed:
# the root and its parent are directories wherever the repository stands, so it decided nothing.)
REPO_PARENT="$(dirname "$REPO_ROOT")"
classify_handles() {
  awk -v R="$REPO_ROOT/" -v RE="$REPO_ROOT" -v UP="$REPO_PARENT" '
  function chain_ok(p,   n, i, j, k, t, e, parent) {
    # the directories under the root that p holds read-only: ONE chain, each the parent of the next, from the root down
    k = split(ch[p], e, SUBSEP)
    n = 0; for (i = 2; i <= k; i++) e[++n] = e[i]      # ch[p] begins with SUBSEP: e[1] is empty
    for (i = 2; i <= n; i++) for (j = i; j > 1 && length(e[j]) < length(e[j - 1]); j--) { t = e[j]; e[j] = e[j - 1]; e[j - 1] = t }
    parent = RE
    for (i = 1; i <= n; i++) {
      t = e[i]; sub(/\/[^\/]*$/, "", t)
      if (t != parent) return 0
      parent = e[i] }
    return 1 }
  /^p/ { pid = substr($0, 2); next }
  /^f/ { fd  = substr($0, 2); acc = ""; typ = ""; next }
  /^a/ { acc = substr($0, 2); next }
  /^t/ { typ = substr($0, 2); next }
  /^n/ { n = substr($0, 2); ro = (acc == "r")
         if (n == UP && ro) up[pid] = 1
         if (index(n, R) == 1 || n == RE) {
           if (fd == "cwd") c[pid] = 1
           else if (n == RE && ro) w[pid]++
           else if (ro && typ == "DIR") { ch[pid] = ch[pid] SUBSEP n; k[pid]++ }
           else h[pid]++ } }
  END  { for (p in c) seen[p]; for (p in h) seen[p]; for (p in w) seen[p]; for (p in k) seen[p]
         for (p in seen) {
           held = h[p] + 0; watch = w[p] + 0; links = k[p] + 0
           if (links > 0) {
             if (watch > 0 && (p in up) && !(p in c) && held == 0 && chain_ok(p)) watch += links
             else held += links }
           if (watch > 0 && !((p in up) && !(p in c) && held == 0)) { held += watch; watch = 0 }
           if (p in c)        printf "%s cwd %d\n", p, held
           else if (held > 0) printf "%s hnd %d\n", p, held
           else               printf "%s wat %d\n", p, watch } }'
}

# Its ground truth, on EVERY invocation like the command-line reader's: a handle set that classifies wrongly REFUSES
# before any process is judged. A record's lines are joined by `;`; `@R@` is the repository root, `@U@` its parent
# directory; the first cell is the expected output, its lines sorted and joined by a space.
handle_controls() {
  local want record got
  while IFS='|' read -r want record; do
    [ -n "$record" ] || continue
    record="${record//@R@/$REPO_ROOT}"; record="${record//@U@/$REPO_PARENT}"
    got="$(printf '%s\n' "$record" | tr ';' '\n' | classify_handles | LC_ALL=C sort | tr '\n' ' ')"; got="${got% }"
    if [ "$got" != "$want" ]; then
      printf 'handoff: REFUSED (2) — handle control: `%s` read `%s`, wanted `%s`; nothing is said about the host\n' "$record" "$got" "$want" >&2
      exit 2
    fi
  done <<'CONTROLS'
7 wat 1|p7;fcwd;a ;n/home/u;f5;ar;n@R@;f6;ar;n@U@
7 hnd 1|p7;fcwd;a ;n/home/u;f5;ar;n@R@
7 hnd 1|p7;fcwd;a ;n@U@;f5;ar;n@R@
7 hnd 1|p7;fcwd;a ;n/home/u;f4;ar;n/home/u;f5;n@R@;f6;ar;n@U@
7 hnd 2|p7;fcwd;a ;n/home/u;f5;ar;n@R@;f6;ar;n@U@;f7;ar;n@R@/README.md
7 hnd 1|p7;fcwd;a ;n/home/u;f5;ar;n@R@/rust;f6;ar;n@U@
7 cwd 1|p7;fcwd;a ;n@R@/rust;f5;ar;n@R@;f6;ar;n@U@
7 cwd 0|p7;fcwd;a ;n@R@;f6;ar;n@U@
7 hnd 1|p7;fcwd;a ;n/home/u;ftxt;a ;n@R@/rust/target/debug/ast_pipeline
7 wat 1 8 hnd 1|p7;fcwd;a ;n/home/u;f5;ar;n@R@;f6;ar;n@U@;p8;fcwd;a ;n/home/u;f5;ar;n@R@
|p7;fcwd;a ;n/home/u;f6;ar;n@U@;f7;ar;n@R@2/README.md
7 wat 4|p7;fcwd;a ;n/home/u;f8;ar;tDIR;n@R@/rust/target/x;f7;ar;tDIR;n@R@/rust/target;f9;ar;tDIR;n@R@/rust;f5;ar;tDIR;n@R@;f6;ar;tDIR;n@U@
7 hnd 3|p7;fcwd;a ;n/home/u;f8;ar;tDIR;n@R@/rust/target/x;f7;ar;tDIR;n@R@/rust/target;f5;ar;tDIR;n@R@;f6;ar;tDIR;n@U@
7 hnd 3|p7;fcwd;a ;n/home/u;f8;ar;tDIR;n@R@/rust;f7;ar;tDIR;n@R@/docs;f5;ar;tDIR;n@R@;f6;ar;tDIR;n@U@
7 hnd 4|p7;fcwd;a ;n/home/u;f8;ar;tREG;n@R@/rust/target/x;f7;ar;tDIR;n@R@/rust/target;f9;ar;tDIR;n@R@/rust;f5;ar;tDIR;n@R@;f6;ar;tDIR;n@U@
7 hnd 5|p7;fcwd;a ;n/home/u;f8;ar;tDIR;n@R@/rust/target/x;f7;ar;tDIR;n@R@/rust/target;f9;ar;tDIR;n@R@/rust;f5;ar;tDIR;n@R@;f6;ar;tDIR;n@U@;f10;ar;tREG;n@R@/README.md
7 hnd 4|p7;fcwd;a ;n/home/u;f8;au;tDIR;n@R@/rust/target/x;f7;ar;tDIR;n@R@/rust/target;f9;ar;tDIR;n@R@/rust;f5;ar;tDIR;n@R@;f6;ar;tDIR;n@U@
7 hnd 4|p7;fcwd;a ;n/home/u;f8;ar;tDIR;n@R@/rust/target/x;f7;ar;tDIR;n@R@/rust/target;f9;ar;tDIR;n@R@/rust;f5;ar;tDIR;n@R@
7 cwd 4|p7;fcwd;a ;n@R@/docs;f8;ar;tDIR;n@R@/rust/target/x;f7;ar;tDIR;n@R@/rust/target;f9;ar;tDIR;n@R@/rust;f5;ar;tDIR;n@R@;f6;ar;tDIR;n@U@
7 wat 7|p7;fcwd;a ;tDIR;n/home/u;f0;ar;tCHR;n/dev/null;f4;au;tKQUEUE;ncount=0, state=0x8;f5;ar;tDIR;n@R@/rust/target/routed_in_5/g24/j8/copy;f6;ar;tDIR;n@R@/rust/target/routed_in_5/g24/j8;f7;ar;tDIR;n@R@/rust/target/routed_in_5/g24;f8;ar;tDIR;n@R@/rust/target/routed_in_5;f9;ar;tDIR;n@R@/rust/target;f10;ar;tDIR;n@R@/rust;f11;ar;tDIR;n@R@;f12;ar;tDIR;n@U@;f13;ar;tDIR;n/Volumes/SSD/Documents;f14;ar;tDIR;n/Volumes/SSD;f15;ar;tDIR;n/Volumes
7 wat 4 8 hnd 3|p7;fcwd;a ;n/home/u;f8;ar;tDIR;n@R@/rust/target/x;f7;ar;tDIR;n@R@/rust/target;f9;ar;tDIR;n@R@/rust;f5;ar;tDIR;n@R@;f6;ar;tDIR;n@U@;p8;fcwd;a ;n/home/u;f8;ar;tDIR;n@R@/rust/target/x;f7;ar;tDIR;n@R@/rust/target;f5;ar;tDIR;n@R@;f6;ar;tDIR;n@U@
CONTROLS
}
handle_controls

sample() {
# ONE lsof call, pattern-free: which pids hold a repo FILE, which merely inherited a repo cwd, which only watch its path.
LSOF="$(lsof -u "$(id -u)" -Fpfatn 2>/dev/null | classify_handles)"

cwd_in_repo()  { printf '%s\n' "$LSOF" | grep -q "^$1 cwd "; }
handles_of()   { printf '%s\n' "$LSOF" | awk -v p="$1" '$1==p && $2!="wat" {print $3; exit}'; }
watches_root() { printf '%s\n' "$LSOF" | grep -q "^$1 wat "; }

SNAP="$(ps -Ao pid=,etime=,command= 2>/dev/null)"
BLOCKING=""; ADVISORY=""; WATCHING=""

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
  elif watches_root "$pid"; then
    WATCHING="${WATCHING}${line}"$'\n'
  fi
done < <(printf '%s\n' "$SNAP")

BLOCKING="$(printf '%s' "$BLOCKING" | sed '/^$/d')"
ADVISORY="$(printf '%s' "$ADVISORY" | sed '/^$/d')"
WATCHING="$(printf '%s' "$WATCHING" | sed '/^$/d')"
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
if [ -n "$WATCHING" ]; then
  # always listed, never behind --all: this class is new (OPS-MEMSAFE.15) and a person reads what is in it
  printf '  (path watch: %s process(es) hold read-only directory handles on the repository root and on its parent (and, for a watch on a repository nested in it, on the directories between), from outside the repository, and no file in it — a subscriber to the system'"'"'s file events, such as a harness'"'"'s `git fsmonitor--daemon`; not a job. pid, elapsed, the command by its first 70 and last 45 characters:)\n' "$(printf '%s\n' "$WATCHING" | wc -l | tr -d ' ')"
  printf '%s\n' "$WATCHING" | awk '{ pid = $1; et = $2; $1 = ""; $2 = ""; sub(/^[ \t]+/, ""); c = $0; if (length(c) > 120) c = substr(c, 1, 70) " … " substr(c, length(c) - 44); printf "    %s %s %s\n", pid, et, c }'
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
