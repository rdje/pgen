#!/usr/bin/env bash
# scripts/emission_chain.sh — the re-derivation chain an engine emission change owes, one tracked launcher.
#
# ENGINE-UNIVERSAL-SERVICES.127 (2026-11-12). THE FINDING: a generator change that moves the text of
# generated/systemverilog_parser.rs cannot be committed until the pinned probes are rebuilt and every corpus reading is
# taken again (PARSE-COST-RATCHET and PIPELINE-LANE-CURRENCY name that file's digest). PGEN-ENGINE-UNIVERSAL-SERVICES-0213
# ran that chain from two scratch scripts (rust/target/emission_0213/launch.sh, rebaseline.sh) holding its constants: the
# form scripts/svpp_release_ceremony.sh's own header names as the defect it replaced. None of their own checks stopped
# anything: each printed its verdict and went on (the previous binaries' verify read a breach at prep, on the rebuilt
# ast_pipeline, and the chain ran; "entries.tsv MOVED" would have been one more printed line).
#
# THE RULE: the change is a parameter. The chain is the release ceremony's driver, with the two things that differ from
# a preprocessor release declared by name, and every check here stops the chain on its own printed verdict:
#   - the generated SystemVerilog parser's text moves, so the driver's step `sv_parser_unchanged` is accepted with --reason;
#     the identity it stands for is read by the re-key's three AST sweeps;
#   - the parse-cost baseline names that parser, so the driver stops at `parse_cost`; the baseline is re-derived on the
#     rebuilt release probe and the driver resumed. --entries says whether the binding table may move.
#
# VERBS
#   prep --scratch DIR --previous DIR (--declarations FILE --before-dir DIR | --undeclared-delta REASON) [--doctrine-may-fail ID]…
#       After `make -C rust regenerate_generated_parsers` and the reproducibility gate's --rebaseline, on the change's
#       source. (1) The live probes must be --previous's kept ones: the driver's prep copies them as the BEFORE of every
#       sweep. (2) scripts/emission_delta.py on generated/ against --before-dir (the copy of generated/ taken before the
#       generator change), with both identities and its control; a change no declaration can list (it rewrites rule
#       bodies) says so with --undeclared-delta, and the sweeps are then its only evidence. (3) The driver's prep, with
#       the two doctrines that can only pass after the chain named. A GRAMMAR release that rides the chain (ENGINE-UNIVERSAL-
#       SERVICES.129: the SystemVerilog grammar's raw AST moved with the generator) trips more by design: the corpus censuses,
#       the identity carriers and the status blocks name the grammar's digest, and the chain's re-key is what re-derives
#       them. Each is named with --doctrine-may-fail ID, one at a time, and handed to the driver after the two.
#   run --scratch DIR --previous DIR --reason TEXT --entries identical|may-move [--accept STEP=REASON]… [--declared-movers TABLE]
#       The whole chain: the driver's run; at its stop at `parse_cost`, the rebaseline; the driver's resume. Any other
#       stop ends it with the driver's own line. One is by design: the chain reads the SystemVerilog corpus alone, so a
#       batch that edits another family's grammar (ENGINE-UNIVERSAL-SERVICES.129: VHDL) stops at `identity_carriers` on
#       that family's corpus page, which names the grammar before the edit. There: `scripts/sv_ceremony_binaries.sh
#       restore DIR`, that corpus read again on the chain's release probe (`stimuli/run_external_corpus.sh vhdl` under
#       the memory guard, 66 s), `scripts/check_corpus_census.sh vhdl`, then `resume`.
#   resume --scratch DIR --previous DIR --reason TEXT --entries identical|may-move [--accept STEP=REASON]… [--declared-movers TABLE]
#       After a stop that was fixed: the driver's run --resume, then as `run`.
#   --accept and --declared-movers go to the driver on both legs, after `sv_parser_unchanged` (ENGINE-UNIVERSAL-SERVICES.173):
#       a release whose tree moves on purpose accepts the re-key's sweeps by name (`ast_sweep_sv_2017=…`) and names the
#       verdicts it moves; without them the launcher could only stop there (SystemVerilog 1.0.256, schema 34 -> 35).
#   rebaseline --scratch DIR --entries identical|may-move
#       The middle step alone: the chain's binaries restored, the family share, the rebaseline, the ratchet, and whether
#       entries.tsv moved against the one HEAD's record of adopted baselines names.
#   commands VERB …
#       What VERB would run, one line per command, running nothing.
#   --self-test
#       The refusals, the commands, and the stop / rebaseline / resume behaviour on a stand-in driver.
#
# OUTPUT in --scratch: emission_delta.txt, prep.log, master.log (every leg of the driver, each ending `CEREMONY-RC=`),
# the rebaseline's four logs and emission_rebaseline.ok.
# EXIT 0 done; 1 a step stopped the chain (the last `EMISSION-CHAIN-STOPPED:` line names it); 2 REFUSED, nothing ran.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SELF="$ROOT/scripts/$(basename "${BASH_SOURCE[0]}")"
cd "$ROOT" || exit 2

DRIVER=scripts/svpp_release_ceremony.sh
DELTA=scripts/emission_delta.py
BINARIES=scripts/sv_ceremony_binaries.sh
RATCHET=scripts/check_parse_cost_ratchet.sh
PCR=docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet
RELEASE_PROBE=rust/target/release/parseability_probe
DEBUG_PROBE=rust/target/debug/parseability_probe

S=""; PREVIOUS=""; REASON=""; ENTRIES=""; DECLARATIONS=""; BEFORE_DIR=""; UNDECLARED=""; DRY=0
EXTRA_MAY_FAIL=()
EXTRA_ACCEPT=(); DECLARED_MOVERS=""
# The self-test's stand-in: when set, no command below runs; each reads its exit code and output from this directory.
FAKE="${EMISSION_CHAIN_SELFTEST_DIR:-}"

refuse() { echo "EMISSION-CHAIN-REFUSED: $1" >&2; exit 2; }
stop() { echo "EMISSION-CHAIN-STOPPED: $1"; exit 1; }

parse_args() {
  while [ $# -gt 0 ]; do
    case "$1" in
      --scratch) S="${2:-}"; shift 2 ;;
      --previous) PREVIOUS="${2:-}"; shift 2 ;;
      --reason) REASON="${2:-}"; shift 2 ;;
      --entries) ENTRIES="${2:-}"; shift 2 ;;
      --declarations) DECLARATIONS="${2:-}"; shift 2 ;;
      --before-dir) BEFORE_DIR="${2:-}"; shift 2 ;;
      --undeclared-delta) UNDECLARED="${2:-}"; shift 2 ;;
      --doctrine-may-fail) [ -n "${2:-}" ] || refuse "--doctrine-may-fail names a doctrine"; EXTRA_MAY_FAIL+=("$2"); shift 2 ;;
      --accept) case "${2:-}" in [a-z]*=?*) ;; *) refuse "--accept takes STEP=REASON" ;; esac
                [ "${2%%=*}" != sv_parser_unchanged ] || refuse "--accept sv_parser_unchanged is --reason"; EXTRA_ACCEPT+=(--accept "$2"); shift 2 ;;
      --declared-movers) [ -n "${2:-}" ] || refuse "--declared-movers names a table"; DECLARED_MOVERS="$2"; shift 2 ;;
      *) refuse "unknown argument: $1" ;;
    esac
  done
  [ -n "$S" ] || refuse "--scratch has no default: name this chain's directory"
}

need_previous() {
  [ -n "$PREVIOUS" ] || refuse "--previous has no default: name the last chain's scratch directory"
  [ "$PREVIOUS" != "$S" ] || refuse "--previous and --scratch are the same directory"
  [ "$DRY" = 1 ] && return 0
  [ -f "$PREVIOUS/bin/identity.tsv" ] || refuse "$PREVIOUS/bin/identity.tsv does not exist: --previous is not a chain's scratch directory"
}

need_reason() { [ -n "$REASON" ] || refuse "--reason has no default: why the generated SystemVerilog parser's text moves (steps.tsv keeps it)"; }

need_entries() {
  case "$ENTRIES" in
    identical|may-move) ;;
    *) refuse "--entries identical|may-move has no default: whether this change may move the parse-cost entry counts" ;;
  esac
}

# run_cmd NAME LOG CMD… — CMD's output into LOG; returns CMD's exit code.
run_cmd() {
  local name=$1 log=$2; shift 2
  if [ "$DRY" = 1 ]; then printf '%s:' "$name"; printf ' %q' "$@"; printf '\n'; return 0; fi
  if [ -n "$FAKE" ]; then
    local n=1 out rc
    [ -f "$FAKE/count.$name" ] && n=$(( $(cat "$FAKE/count.$name") + 1 ))
    echo "$n" > "$FAKE/count.$name"; echo "$name" >> "$FAKE/calls"
    out="$FAKE/fake/$name.out"; rc="$FAKE/fake/$name.rc"
    [ -f "$FAKE/fake/$name.$n.out" ] && out="$FAKE/fake/$name.$n.out"
    [ -f "$FAKE/fake/$name.$n.rc" ] && rc="$FAKE/fake/$name.$n.rc"
    if [ -f "$out" ]; then cat "$out" > "$log"; else : > "$log"; fi
    if [ -f "$rc" ]; then return "$(cat "$rc")"; fi
    return 0
  fi
  "$@" > "$log" 2>&1
}

probes_are_previous() {
  if [ "$DRY" = 1 ]; then
    echo "probes: cmp -s $RELEASE_PROBE $PREVIOUS/bin/release/parseability_probe && cmp -s $DEBUG_PROBE $PREVIOUS/bin/debug/parseability_probe"
    return 0
  fi
  if [ -n "$FAKE" ]; then [ "$(cat "$FAKE/fake/probes_equal" 2>/dev/null || echo 1)" = 1 ]; return $?; fi
  cmp -s "$RELEASE_PROBE" "$PREVIOUS/bin/release/parseability_probe" && cmp -s "$DEBUG_PROBE" "$PREVIOUS/bin/debug/parseability_probe"
}

# FILE and the sha256 a record names for it -> 0: the same bytes; 1: it moved; 2: no answer (no file, or no digest).
entries_against() {
  local file=$1 want=$2 have
  [ -f "$file" ] || return 2
  [[ "$want" =~ ^[0-9a-f]{64}$ ]] || return 2
  have="$(shasum -a 256 "$file" | cut -d' ' -f1)"
  [ "$have" = "$want" ]
}

# 0: the local entries.tsv is the one HEAD's record of adopted baselines names; 1: it moved; 2: no answer.
# Until REPO-HYGIENE.3 (2026-11-19) this was `git diff --quiet` on the table. The table is a local output now, and git
# reports no difference for a path it does not hold: every table would have read identical, in silence. The record
# (adopted_baselines.tsv) is what Git holds of a baseline; HEAD's last line is the baseline before this change.
entries_moved() {
  if [ -n "$FAKE" ]; then return "$(cat "$FAKE/fake/entries_moved" 2>/dev/null || echo 0)"; fi
  entries_against "$PCR/entries.tsv" "$(python3 scripts/parse_cost_baseline_record.py field entries_tsv --rev HEAD 2>/dev/null)"
}

cmd_prep() {
  parse_args "$@"; need_previous
  [ -n "$DECLARATIONS$UNDECLARED" ] || refuse "say what the change did to the emitted text: --declarations FILE --before-dir DIR, or --undeclared-delta REASON when it rewrites rule bodies"
  [ -z "$DECLARATIONS" ] || [ -z "$UNDECLARED" ] || refuse "--declarations and --undeclared-delta are two answers to one question"
  [ -z "$DECLARATIONS" ] || [ -n "$BEFORE_DIR" ] || refuse "--declarations goes with --before-dir: the copy of generated/ taken before the generator change"
  [ "$DRY" = 1 ] || mkdir -p "$S"
  probes_are_previous || refuse "the live probes are not $PREVIOUS's kept ones, and prep copies them as the BEFORE of every sweep. First: bash $BINARIES restore $PREVIOUS"
  local rc
  if [ -n "$DECLARATIONS" ]; then
    run_cmd emission_delta "$S/emission_delta.txt" python3 -I "$DELTA" --declarations "$DECLARATIONS" --before-dir "$BEFORE_DIR" --before-baseline-rev HEAD --after-baseline --red-control
    rc=$?
    if [ "$DRY" = 0 ]; then
      { [ "$rc" = 0 ] && grep -q '^EMISSION-DELTA: OK' "$S/emission_delta.txt" && grep -q '^EMISSION-DELTA-CONTROL: RED on every changed copy' "$S/emission_delta.txt"; } \
        || stop "emission_delta: rc=$rc, wanted \`EMISSION-DELTA: OK\` and its control's line (log: $S/emission_delta.txt)"
      echo "   $(grep '^EMISSION-DELTA-CONTROL:' "$S/emission_delta.txt" | tail -1)"
    fi
  elif [ "$DRY" = 1 ]; then
    echo "emission_delta: not declared ($UNDECLARED)"
  else
    printf 'EMISSION-DELTA: NOT DECLARED, the change rewrites emitted text no declaration lists: %s\n' "$UNDECLARED" > "$S/emission_delta.txt"
    echo "   the emission delta is not declared: $UNDECLARED"
  fi
  local may_fail=(--doctrine-may-fail PARSE-COST-RATCHET --doctrine-may-fail PIPELINE-LANE-CURRENCY) id
  for id in ${EXTRA_MAY_FAIL[@]+"${EXTRA_MAY_FAIL[@]}"}; do may_fail+=(--doctrine-may-fail "$id"); done
  run_cmd driver_prep "$S/prep.log" bash "$DRIVER" prep --scratch "$S" --previous "$PREVIOUS" "${may_fail[@]}"
  rc=$?
  [ "$DRY" = 1 ] && return 0
  { [ "$rc" = 0 ] && grep -q '^CEREMONY-PREP-DONE' "$S/prep.log"; } || stop "the driver's prep: rc=$rc, wanted \`CEREMONY-PREP-DONE\` (log: $S/prep.log)"
  echo "EMISSION-CHAIN-PREP-DONE: $S"
}

# step NAME LOG VERDICT CMD… — one rebaseline step: exit 0 AND its verdict line, or the chain stops.
step() {
  local name=$1 log=$2 verdict=$3 rc; shift 3
  run_cmd "$name" "$log" "$@"; rc=$?
  [ "$DRY" = 1 ] && return 0
  { [ "$rc" = 0 ] && grep -Eq "$verdict" "$log"; } || stop "rebaseline: $name: rc=$rc, wanted /$verdict/ (log: $log)"
  echo "   ok $name: $(grep -E "$verdict" "$log" | tail -1 | cut -c1-200)"
}

rebaseline() {
  [ "$DRY" = 1 ] || echo "== $(date '+%F %T') rebaseline: the parse-cost baseline re-derived on the rebuilt release probe"
  step restore "$S/rebaseline_restore.log" '^SV-CEREMONY-BINARIES: OK restore' bash "$BINARIES" restore "$S"
  step family_share "$S/family_share.log" 'parse-cost: derived family share' make -C rust SHELL=/bin/bash sv_parse_cost_family_share
  step parse_cost_rebaseline "$S/parse_cost_rebaseline.log" 'parse-cost-ratchet: REBASELINED' make -C rust SHELL=/bin/bash sv_parse_cost_rebaseline
  step parse_cost_check "$S/parse_cost_check.log" '^parse-cost-ratchet: OK' bash "$RATCHET"
  if [ "$DRY" = 1 ]; then echo "entries: sha256 of $PCR/entries.tsv against the one HEAD's record names (declared: $ENTRIES)"; return 0; fi
  local moved verdict
  entries_moved
  moved=$?
  case "$ENTRIES:$moved" in
    *:2) stop "rebaseline: whether entries.tsv moved has no answer: $PCR/entries.tsv is absent, or HEAD's $PCR/adopted_baselines.tsv names no table" ;;
    identical:0) verdict="entries.tsv is the one HEAD's record names, as declared" ;;
    identical:1) stop "rebaseline: entries.tsv moved and the change declared it identical, so the change is on the parse path: compare rust/target/parse_cost_ratchet/previous_baseline/entries.tsv with $PCR/entries.tsv" ;;
    may-move:0) verdict="entries.tsv is the one HEAD's record names (declared: may move)" ;;
    may-move:1) verdict="entries.tsv moved (declared: may move); the ratchet holds on the new counts" ;;
    *) stop "rebaseline: entries_moved answered $moved under --entries $ENTRIES" ;;
  esac
  echo "EMISSION-CHAIN-REBASELINE: OK $verdict" | tee "$S/emission_rebaseline.ok"
}

cmd_rebaseline() {
  parse_args "$@"; need_entries
  [ "$DRY" = 1 ] || [ -d "$S" ] || refuse "$S does not exist: run prep first"
  rebaseline
}

# chain run|resume — the driver's legs, with the rebaseline at the planned stop.
chain() {
  local leg=$1 rc stopped; shift
  parse_args "$@"; need_previous; need_reason; need_entries
  [ "$DRY" = 1 ] || [ -d "$S" ] || refuse "$S does not exist: run prep first"
  [ "$DRY" = 1 ] || [ "$leg" = resume ] || : > "$S/master.log"
  local passed=(${EXTRA_ACCEPT[@]+"${EXTRA_ACCEPT[@]}"})
  [ -z "$DECLARED_MOVERS" ] || passed+=(--declared-movers "$DECLARED_MOVERS")
  while :; do
    if [ "$leg" = run ]; then
      run_cmd driver_run "$S/leg.log" bash "$DRIVER" run --scratch "$S" --previous "$PREVIOUS" --accept "sv_parser_unchanged=$REASON" ${passed[@]+"${passed[@]}"}
    else
      run_cmd driver_resume "$S/leg.log" bash "$DRIVER" run --scratch "$S" --previous "$PREVIOUS" --accept "sv_parser_unchanged=$REASON" ${passed[@]+"${passed[@]}"} --resume
    fi
    rc=$?
    if [ "$DRY" = 1 ]; then
      [ "$leg" = run ] || return 0
      rebaseline; leg=resume; continue
    fi
    { cat "$S/leg.log"; echo "CEREMONY-RC=$rc"; } >> "$S/master.log"
    if [ "$rc" = 0 ]; then
      grep -q '^CEREMONY-DURATION:' "$S/leg.log" || stop "the driver exited 0 without its \`CEREMONY-DURATION:\` line (log: $S/master.log)"
      echo "EMISSION-CHAIN: DONE $(grep '^CEREMONY-DURATION:' "$S/leg.log" | tail -1)"
      echo "   next: python3 scripts/svpp_ceremony_durations.py record $S --release <last release>-engine-NNNN --note … (the book renders the durations block from the table when it is built)"
      return 0
    fi
    stopped=$(grep '^CEREMONY-STOPPED:' "$S/leg.log" | tail -1)
    case "$stopped" in
      "CEREMONY-STOPPED: parse_cost:"*)
        [ ! -f "$S/emission_rebaseline.ok" ] || stop "parse_cost stopped the chain again, after the baseline was re-derived (log: $S/step_parse_cost.log)"
        echo "   the planned stop: $(printf '%s' "$stopped" | cut -c1-160)"
        rebaseline
        leg=resume ;;
      *) stop "the driver stopped (rc=$rc): ${stopped:-no \`CEREMONY-STOPPED:\` line in $S/leg.log}. Fix it, then: resume" ;;
    esac
  done
}

self_test() {
  local base="$ROOT/rust/target/emission_chain_selftest.$$" good=0 bad=0 out rc
  rm -rf "$base"; mkdir -p "$base/fake" "$base/s" "$base/p/bin"
  : > "$base/p/bin/identity.tsv"
  check() { # title want_rc needle
    if [ "$rc" = "$2" ] && printf '%s' "$out" | grep -qF -- "$3"; then good=$((good + 1)); echo "  PASS  $1"
    else bad=$((bad + 1)); echo "  FAIL  $1: rc=$rc, wanted $2 and \`$3\` in: $(printf '%s' "$out" | tail -3 | tr '\n' '|')"; fi
  }
  calls() { tr '\n' ' ' < "$base/calls" 2>/dev/null; }
  fresh() { rm -rf "$base/fake" "$base/calls" "$base"/count.* "$base/s"; mkdir -p "$base/fake" "$base/s"; }
  me() { out=$(EMISSION_CHAIN_SELFTEST_DIR="$base" bash "$SELF" "$@" 2>&1); rc=$?; }
  local A="--scratch $base/s --previous $base/p"

  me prep --previous "$base/p";                       check "prep without --scratch is refused" 2 "--scratch has no default"
  me prep --scratch "$base/s";                        check "prep without --previous is refused" 2 "--previous has no default"
  me prep --scratch "$base/s" --previous "$base/s";   check "one directory for both is refused" 2 "the same directory"
  me prep --scratch "$base/s" --previous "$base/none" --undeclared-delta x; check "a --previous that is no chain's directory is refused" 2 "is not a chain's scratch directory"
  me prep $A;                                         check "prep that does not say what the emission did is refused" 2 "say what the change did"
  me prep $A --declarations d.json;                   check "--declarations without --before-dir is refused" 2 "goes with --before-dir"
  me prep $A --declarations d.json --before-dir b --undeclared-delta x; check "two answers to one question are refused" 2 "two answers"
  me run $A --entries identical;                      check "run without --reason is refused" 2 "--reason has no default"
  me run $A --reason r;                               check "run without --entries is refused" 2 "--entries identical|may-move"
  me run $A --reason r --entries perhaps;             check "an --entries that is neither word is refused" 2 "--entries identical|may-move"
  me run $A --reason r --entries identical --fast;    check "an unknown argument is refused" 2 "unknown argument: --fast"
  me run --scratch "$base/none" --previous "$base/p" --reason r --entries identical; check "run on a scratch prep never made is refused" 2 "run prep first"

  me commands prep $A --declarations d.json --before-dir b
  check "commands prep: the delta with both identities and its control" 0 "--before-baseline-rev HEAD --after-baseline --red-control"
  check "commands prep: the driver's prep names the two doctrines" 0 "--doctrine-may-fail PARSE-COST-RATCHET --doctrine-may-fail PIPELINE-LANE-CURRENCY"
  check "commands prep: the probes are compared with the previous chain's" 0 "probes: cmp -s $RELEASE_PROBE $base/p/bin/release/parseability_probe"
  me commands prep $A --undeclared-delta "a grammar release" --doctrine-may-fail CORPUS-CENSUS-CURRENCY --doctrine-may-fail FAMILY-STATUS-CURRENCY
  check "commands prep: a doctrine a grammar release names follows the two" 0 "--doctrine-may-fail PIPELINE-LANE-CURRENCY --doctrine-may-fail CORPUS-CENSUS-CURRENCY --doctrine-may-fail FAMILY-STATUS-CURRENCY"
  me commands prep $A --undeclared-delta x --doctrine-may-fail; check "--doctrine-may-fail with no name is refused" 2 "--doctrine-may-fail names a doctrine"
  me commands run $A --reason "two words" --entries identical
  check "commands run: the first leg accepts sv_parser_unchanged with the reason" 0 "driver_run: bash $DRIVER run --scratch $base/s --previous $base/p --accept sv_parser_unchanged=two\\ words"
  check "commands run: the rebaseline's four steps and the binding question" 0 "entries: sha256 of $PCR/entries.tsv against the one HEAD's record names (declared: identical)"
  check "commands run: the last leg resumes" 0 "--accept sv_parser_unchanged=two\\ words --resume"
  [ "$(printf '%s\n' "$out" | grep -c '^[a-z_]*: ')" = 7 ] && { good=$((good + 1)); echo "  PASS  commands run: seven lines, in the chain's order"; } || { bad=$((bad + 1)); echo "  FAIL  commands run: $(printf '%s\n' "$out" | grep -c '^[a-z_]*: ') lines"; }
  [ ! -e "$base/calls" ] && [ ! -e "$base/s/master.log" ] && { good=$((good + 1)); echo "  PASS  commands ran nothing"; } || { bad=$((bad + 1)); echo "  FAIL  commands ran something: $(calls)"; }
  me commands run $A --reason "two words" --entries identical --accept "ast_sweep_sv_2017=the tree moves" --accept "ast_sweep_sv_2023=too" --declared-movers "$base/movers.tsv"
  check "commands run: the accepts and the movers follow sv_parser_unchanged, in order" 0 "--accept sv_parser_unchanged=two\\ words --accept ast_sweep_sv_2017=the\\ tree\\ moves --accept ast_sweep_sv_2023=too --declared-movers $base/movers.tsv"
  check "commands run: the resume carries them too" 0 "--accept ast_sweep_sv_2023=too --declared-movers $base/movers.tsv --resume"
  me commands run $A --reason x --entries identical --accept ast_sweep_sv_2017; check "--accept without a reason is refused" 2 "--accept takes STEP=REASON"
  me commands run $A --reason x --entries identical --accept sv_parser_unchanged=y; check "--accept of the step --reason names is refused" 2 "--accept sv_parser_unchanged is --reason"

  local delta_ok="EMISSION-DELTA: OK, every artifact …"$'\n'"EMISSION-DELTA-CONTROL: RED on every changed copy (changes=33 artifacts=11)"
  good_fakes() {
    fresh
    printf '%s\n' "$delta_ok" > "$base/fake/emission_delta.out"
    echo "CEREMONY-PREP-DONE: x" > "$base/fake/driver_prep.out"
    echo "CEREMONY-STOPPED: parse_cost: rc=2, wanted /parse-cost ratchet holds/" > "$base/fake/driver_run.out"; echo 1 > "$base/fake/driver_run.rc"
    echo "CEREMONY-DURATION: whole=1 h whole_s=3600 steps=3" > "$base/fake/driver_resume.out"
    echo "SV-CEREMONY-BINARIES: OK restore restored=1 unchanged=2" > "$base/fake/restore.out"
    echo "parse-cost: derived family share 2.633 %" > "$base/fake/family_share.out"
    echo "parse-cost-ratchet: REBASELINED — now records this measurement." > "$base/fake/parse_cost_rebaseline.out"
    echo "parse-cost-ratchet: OK (identity fresh)" > "$base/fake/parse_cost_check.out"
  }

  good_fakes; me prep $A --declarations d.json --before-dir b
  check "prep: the delta holds, then the driver's prep" 0 "EMISSION-CHAIN-PREP-DONE"
  [ "$(calls)" = "emission_delta driver_prep " ] && { good=$((good + 1)); echo "  PASS  prep ran the delta before the driver's prep"; } || { bad=$((bad + 1)); echo "  FAIL  prep ran: $(calls)"; }
  good_fakes; echo 0 > "$base/fake/probes_equal"; me prep $A --declarations d.json --before-dir b
  check "prep: live probes that are not the previous chain's are refused, before anything runs" 2 "restore $base/p"
  [ ! -e "$base/calls" ] && { good=$((good + 1)); echo "  PASS  and nothing ran"; } || { bad=$((bad + 1)); echo "  FAIL  it ran: $(calls)"; }
  good_fakes; echo "EMISSION-DELTA: RED" > "$base/fake/emission_delta.out"; echo 1 > "$base/fake/emission_delta.rc"; me prep $A --declarations d.json --before-dir b
  check "prep: a RED delta stops before the driver's prep" 1 "EMISSION-CHAIN-STOPPED: emission_delta: rc=1"
  good_fakes; echo "EMISSION-DELTA: OK, every artifact …" > "$base/fake/emission_delta.out"; me prep $A --declarations d.json --before-dir b
  check "prep: a delta whose control was not read stops" 1 "its control's line"
  [ "$(calls)" = "emission_delta " ] && { good=$((good + 1)); echo "  PASS  and the driver's prep did not run"; } || { bad=$((bad + 1)); echo "  FAIL  it ran: $(calls)"; }
  good_fakes; me prep $A --undeclared-delta "the change rewrites every rule body"
  check "prep: an undeclared delta is said, and recorded" 0 "the emission delta is not declared: the change rewrites every rule body"
  grep -q 'NOT DECLARED.*rewrites every rule body' "$base/s/emission_delta.txt" 2>/dev/null && [ "$(calls)" = "driver_prep " ] && { good=$((good + 1)); echo "  PASS  the scratch keeps the reason, and no delta ran"; } || { bad=$((bad + 1)); echo "  FAIL  undeclared: $(calls)"; }
  good_fakes; : > "$base/fake/driver_prep.out"; me prep $A --undeclared-delta x
  check "prep: the driver's prep exiting 0 without its line stops" 1 "wanted \`CEREMONY-PREP-DONE\`"

  good_fakes; me run $A --reason r --entries identical
  check "run: the planned stop, the rebaseline, the resume" 0 "EMISSION-CHAIN: DONE CEREMONY-DURATION: whole=1 h"
  check "run: the binding table's verdict is printed" 0 "EMISSION-CHAIN-REBASELINE: OK entries.tsv is the one HEAD's record names, as declared"
  [ "$(calls)" = "driver_run restore family_share parse_cost_rebaseline parse_cost_check driver_resume " ] && { good=$((good + 1)); echo "  PASS  run: six commands, in order"; } || { bad=$((bad + 1)); echo "  FAIL  run ran: $(calls)"; }
  [ "$(grep -c '^CEREMONY-RC=' "$base/s/master.log")" = 2 ] && grep -q '^CEREMONY-RC=1$' "$base/s/master.log" && grep -q '^CEREMONY-RC=0$' "$base/s/master.log" && { good=$((good + 1)); echo "  PASS  master.log holds both legs, each with its exit code"; } || { bad=$((bad + 1)); echo "  FAIL  master.log: $(grep -c '^CEREMONY-RC=' "$base/s/master.log")"; }
  good_fakes; echo 1 > "$base/fake/entries_moved"; me run $A --reason r --entries identical
  check "run: entries.tsv moved under a change declared identical stops" 1 "EMISSION-CHAIN-STOPPED: rebaseline: entries.tsv moved and the change declared it identical"
  [ "$(calls)" = "driver_run restore family_share parse_cost_rebaseline parse_cost_check " ] && [ ! -e "$base/s/emission_rebaseline.ok" ] && { good=$((good + 1)); echo "  PASS  and the driver was not resumed"; } || { bad=$((bad + 1)); echo "  FAIL  it ran: $(calls)"; }
  good_fakes; echo 1 > "$base/fake/entries_moved"; me run $A --reason r --entries may-move
  check "run: entries.tsv moved under a change that declared it goes on, and says so" 0 "entries.tsv moved (declared: may move)"
  good_fakes; me run $A --reason r --entries may-move
  check "run: a table that did not move under may-move is said" 0 "is the one HEAD's record names (declared: may move)"
  good_fakes; echo 2 > "$base/fake/entries_moved"; me run $A --reason r --entries identical
  check "run: a question with no answer stops, under identical" 1 "EMISSION-CHAIN-STOPPED: rebaseline: whether entries.tsv moved has no answer"
  [ ! -e "$base/s/emission_rebaseline.ok" ] && { good=$((good + 1)); echo "  PASS  and no verdict was written"; } || { bad=$((bad + 1)); echo "  FAIL  a verdict was written"; }
  good_fakes; echo 2 > "$base/fake/entries_moved"; me run $A --reason r --entries may-move
  check "run: and under may-move" 1 "whether entries.tsv moved has no answer"
  # the comparison itself, on files of its own (the fake above stands in for it everywhere else)
  printf 'path\tentries\nA\t1\n' > "$base/t.tsv"; local d; d="$(shasum -a 256 "$base/t.tsv" | cut -d' ' -f1)"
  entries_against "$base/t.tsv" "$d"; rc=$?; out="rc=$rc"; check "entries_against: the same bytes" 0 "rc=0"
  printf 'B\t2\n' >> "$base/t.tsv"; entries_against "$base/t.tsv" "$d"; rc=$?; out="moved rc=$rc"; rc=0; check "entries_against: one more row is a move" 0 "moved rc=1"
  entries_against "$base/absent.tsv" "$d"; rc=$?; out="absent rc=$rc"; rc=0; check "entries_against: no file is no answer" 0 "absent rc=2"
  entries_against "$base/t.tsv" ""; rc=$?; out="nodigest rc=$rc"; rc=0; check "entries_against: no digest is no answer, never 'the same'" 0 "nodigest rc=2"
  entries_against "$base/t.tsv" "REFUSED"; rc=$?; out="word rc=$rc"; rc=0; check "entries_against: a word in place of a digest is no answer" 0 "word rc=2"
  good_fakes; echo "CEREMONY-STOPPED: lib_suite: rc=101, wanted /test result: ok/" > "$base/fake/driver_run.out"; me run $A --reason r --entries identical
  check "run: another stop ends the chain with the driver's line" 1 "the driver stopped (rc=1): CEREMONY-STOPPED: lib_suite"
  [ "$(calls)" = "driver_run " ] && { good=$((good + 1)); echo "  PASS  and no rebaseline ran"; } || { bad=$((bad + 1)); echo "  FAIL  it ran: $(calls)"; }
  good_fakes; : > "$base/fake/driver_run.out"; me run $A --reason r --entries identical
  check "run: a red leg with no stop line is said" 1 "no \`CEREMONY-STOPPED:\` line"
  good_fakes; cp "$base/fake/driver_run.out" "$base/fake/driver_resume.out"; echo 1 > "$base/fake/driver_resume.rc"; me run $A --reason r --entries identical
  check "run: a second stop at parse_cost is not rebaselined again" 1 "parse_cost stopped the chain again"
  [ "$(calls)" = "driver_run restore family_share parse_cost_rebaseline parse_cost_check driver_resume " ] && { good=$((good + 1)); echo "  PASS  and the chain ended there"; } || { bad=$((bad + 1)); echo "  FAIL  it ran: $(calls)"; }
  good_fakes; echo 2 > "$base/fake/family_share.rc"; me run $A --reason r --entries identical
  check "run: a rebaseline step that exits non-zero stops" 1 "rebaseline: family_share: rc=2"
  good_fakes; echo "make: nothing to be done" > "$base/fake/parse_cost_rebaseline.out"; me run $A --reason r --entries identical
  check "run: a rebaseline step exiting 0 without its verdict stops" 1 "rebaseline: parse_cost_rebaseline: rc=0, wanted /parse-cost-ratchet: REBASELINED/"
  good_fakes; : > "$base/fake/driver_run.rc"; echo 0 > "$base/fake/driver_run.rc"; echo "nothing" > "$base/fake/driver_run.out"; me run $A --reason r --entries identical
  check "run: a leg exiting 0 without its duration line stops" 1 "without its \`CEREMONY-DURATION:\` line"
  good_fakes; echo "CEREMONY-STOPPED: lib_suite: rc=101" > "$base/fake/driver_resume.1.out"; echo 1 > "$base/fake/driver_resume.1.rc"; me resume $A --reason r --entries identical
  check "resume: a stop is reported" 1 "CEREMONY-STOPPED: lib_suite"
  me resume $A --reason r --entries identical
  check "resume: the next resume ends the chain" 0 "EMISSION-CHAIN: DONE"
  [ "$(grep -c '^CEREMONY-RC=' "$base/s/master.log")" = 2 ] && { good=$((good + 1)); echo "  PASS  resume appends to master.log"; } || { bad=$((bad + 1)); echo "  FAIL  master.log legs: $(grep -c '^CEREMONY-RC=' "$base/s/master.log")"; }
  good_fakes; me rebaseline --scratch "$base/s" --entries identical
  check "rebaseline alone: four steps and the verdict" 0 "EMISSION-CHAIN-REBASELINE: OK"
  me rebaseline --scratch "$base/s"
  check "rebaseline without --entries is refused" 2 "--entries identical|may-move"

  rm -rf "$base"
  echo "EMISSION-CHAIN-SELF-TEST: pass=$good fail=$bad"
  [ "$bad" = 0 ]
}

case "${1:-}" in
  prep) shift; cmd_prep "$@" ;;
  run) shift; chain run "$@" ;;
  resume) shift; chain resume "$@" ;;
  rebaseline) shift; cmd_rebaseline "$@" ;;
  commands)
    DRY=1; verb="${2:-}"; shift 2 2>/dev/null || true
    case "$verb" in
      prep) cmd_prep "$@" ;;
      run) chain run "$@" ;;
      resume) chain resume "$@" ;;
      rebaseline) cmd_rebaseline "$@" ;;
      *) refuse "commands prep|run|resume|rebaseline …" ;;
    esac ;;
  --self-test) self_test ;;
  *) echo "usage: emission_chain.sh prep|run|resume|rebaseline|commands|--self-test (see the header)" >&2; exit 2 ;;
esac
