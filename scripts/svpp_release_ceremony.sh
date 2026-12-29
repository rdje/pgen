#!/usr/bin/env bash
# scripts/svpp_release_ceremony.sh — the systemverilog_preprocessor release ceremony, one tracked driver.
#
# SV-CORPUS-GRAD.13c.2v.28 (2026-11-07). THE FINDING: this ceremony existed only as scratch scripts cloned from the previous
# release (rust/target/svppNN/: prep, build, phase S, the mirror-only gates, the re-key, final), and each clone carried release
# constants. Measured: 1.0.12's re-key compared against the copy from before 1.0.11's build, a default nobody re-read. The same
# chains kept going past a RED (`run name …; echo "name rc=$?"`) and read the verdict lines by eye hours later, and kept no
# record of how long they took, so the duration quoted to the director before 1.0.13 was one phase of the last run.
#
# THE RULE: the release is a parameter. Every step below stops the chain on its own printed verdict (not only its exit code:
# a closure gate exits 0 with its surface false), records its seconds in <scratch>/steps.tsv, and can be resumed.
#
# VERBS
#   prep --scratch DIR [--doctrine-may-fail ID]…
#       Before any release byte moves, on a tree holding the release's source. The doctrines (a source breach found at the commit
#       throws away the re-key), the before-copies of the readings (scripts/sv_rekey_movers.py snapshot) and of the two probes,
#       the sweep lists. A doctrine that can only pass after the chain is named with --doctrine-may-fail, one at a time.
#   run --scratch DIR --previous DIR [--lane-jobs N] [--messages-may-move] [--declared-movers TABLE] [--resume [--rerun-from STEP]] [--accept STEP=REASON]…
#       The whole chain, strictly sequential. --previous is the last release's scratch directory (its bin/identity.tsv and release
#       probe are the svpp census's BEFORE). --messages-may-move declares that this release rewords preprocessor messages; the
#       re-key then counts a message-only row and still refuses a moved verdict. --declared-movers names the table of the
#       verdicts this release moves on purpose (the reader switch, SVPP-EXPANSION.9.3(d) part 3): the re-key accepts those
#       rows, with the statuses the table gives, and refuses any other mover and any named row that did not move.
#       --resume skips the steps already recorded ok
#       and refuses if the source moved since; with --rerun-from it runs STEP and every step after it again, recorded or not
#       (a tool fixed after its step ran). --accept lets one named step pass RED, and steps.tsv keeps the reason.
#   steps --scratch DIR --previous DIR [--lane-jobs N]
#       Lists every step and resolves each script and make target it names, running nothing.
#   durations DIR
#       The per-phase and whole wall clock of a recorded run.
#   --self-test
#       The refusals, the step list, and the stop / resume / accept behaviour on throwaway steps.
#
# EXIT 0 done; 1 a step stopped the chain (the last `CEREMONY-STOPPED:` line names it); 2 REFUSED, nothing ran.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SELF="$ROOT/scripts/$(basename "${BASH_SOURCE[0]}")"
cd "$ROOT" || exit 2

CENSUS=docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/census.py
# SV-CORPUS-GRAD.13c.2v.35 (svpp 1.0.17): the tree holds every byte. The comment census, and the round trip that rebuilds a file's
# text from its tree in the order the grammar's annotations declare.
DROPPED=docs/tasks/artifacts/sv_corpus_grad/svpp_dropped_text_census/census.py
ROUNDTRIP=docs/tasks/artifacts/sv_corpus_grad/svpp_round_trip/roundtrip.py
SVPP_GRAMMAR=grammars/systemverilog_preprocessor.ebnf
STRESS=docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/closed_loop_stress.py
TARGET_DRIVE=docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/target_drive.py
MALFORMED_CENSUS=docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/malformed_directive_census.py
SWEEP=docs/tasks/artifacts/sv_corpus_grad/inline_alt_lift/ast_identity_sweep.py
CHAR=stimuli/sv/characterization
RELEASE_PROBE=rust/target/release/parseability_probe
DEBUG_PROBE=rust/target/debug/parseability_probe
DEBUG_PIPELINE=rust/target/debug/ast_pipeline
ROOM_GUARD=scripts/run_with_room_guard.sh
FEATURES="generated_parsers ebnf_dual_run"
# The probe the three pipeline readings measure with. A tracked report names these bytes, and sv_ceremony_binaries.sh holds them.
# Release since 1.0.14 (SV-CORPUS-GRAD.13c.2v.29): the re-key holds the verdicts to the debug probe's, and a debug rebuild no longer moves a reading.
LANE_PROBE=$RELEASE_PROBE
# The last two since SystemVerilog 1.0.256 (ENGINE-UNIVERSAL-SERVICES.173, 2026-12-18): no mirror job replays them
# (CI-PARITY-GATE-ROT.4(c)), and three grammar releases passed without their contracts being read; the first build of
# 1.0.256 read 12 rules UNKNOWN in the certificate union, where the contract says 0. About 30 and 20 minutes.
FAMILY_GATES="sv_preprocessor_quality_gate sv_preprocessor_aggregate_contract_gate sv_preprocessor_reachability_closure_gate sv_preprocessor_zero_plausible_gap_proof_gate sv_preprocessor_curated_differential_gate sv_preprocessor_template_differential_gate sv_preprocessor_syntax_closure_gate sv_syntax_closure_gate sv_preprocessor_formal_exhaustive_closure_gate systemverilog_preprocessor_parser_book_gate ast_shape_contract_gate annotation_differential_parity_gate return_parity_gate stimuli_module_parity_gate annotation_stimuli_quality_gate ebnf_stimuli_quality_gate sv_cert_recognized_union_gate verilog_2005_conformance_gate"
# sv_stimuli_quality_gate since ENGINE-UNIVERSAL-SERVICES.184 (2026-12-21): the family status gate runs it inside the aggregate
# gate with one sample and one profile, off the pinned configuration, so its closed-loop residual ratchet reads `skip` there
# (four of four reports on 1.0.256). SystemVerilog 1.0.256 raised the residual to 9 and 8 against pins of 0, and only the
# mirror's sota-exit-gate read it, after the release was committed.
MIRROR_GATES="ebnf_frontend_dual_run_diff stimuli_cross_family_platform_gate silent_success_sentinel_gate sv_parser_family_status_gate sv_stimuli_quality_gate"

S=""; PREVIOUS=""; LANE_JOBS=3; MESSAGES_FLAG=""; DECLARED_FLAG=""; MOVERS_VERDICT='REKEY-MOVERS: (IDENTICAL|VERDICTS-IDENTICAL)'; RESUME=0; DRY=0; RERUN_FROM=""; RERUN_REACHED=0
declare -a ACCEPT=() DOCTRINE_MAY_FAIL=()
STEP_COUNT=0; PHASE_NAMES=""; UNRESOLVED=0

refuse() { echo "CEREMONY-REFUSED: $1" >&2; exit 2; }
stop() { echo "CEREMONY-STOPPED: $1"; [ -n "$S" ] && touch "$S/ceremony.stopped"; exit 1; }

parse_args() {
  while [ $# -gt 0 ]; do
    case "$1" in
      --scratch) S="${2:-}"; shift 2 ;;
      --previous) PREVIOUS="${2:-}"; shift 2 ;;
      --lane-jobs) LANE_JOBS="${2:-}"; shift 2 ;;
      --messages-may-move) MESSAGES_FLAG="--messages-may-move"; shift ;;
      --declared-movers)
        [ -f "${2:-}" ] || refuse "--declared-movers names no file: ${2:-}"
        DECLARED_FLAG="--declared-movers $2"; MOVERS_VERDICT='REKEY-MOVERS: (IDENTICAL|VERDICTS-IDENTICAL|DECLARED-ONLY)'; shift 2 ;;
      --resume) RESUME=1; shift ;;
      --rerun-from) RERUN_FROM="${2:-}"; shift 2 ;;
      --accept) ACCEPT+=("${2:-}"); shift 2 ;;
      --doctrine-may-fail) DOCTRINE_MAY_FAIL+=("${2:-}"); shift 2 ;;
      *) refuse "unknown argument: $1" ;;
    esac
  done
  [ -n "$S" ] || refuse "--scratch has no default: name this release's directory"
  [ -z "$RERUN_FROM" ] || [ "$RESUME" = 1 ] || refuse "--rerun-from goes with --resume: a fresh run runs every step"
  case "$LANE_JOBS" in ''|*[!0-9]*) refuse "--lane-jobs takes a number" ;; esac
}

need_previous() {
  [ -n "$PREVIOUS" ] || refuse "--previous has no default: name the last release's scratch directory"
  [ -f "$PREVIOUS/bin/identity.tsv" ] || refuse "$PREVIOUS/bin/identity.tsv does not exist: --previous is not a release's scratch directory"
  [ -x "$PREVIOUS/bin/release/parseability_probe" ] || refuse "$PREVIOUS has no release probe under bin/"
  [ "$PREVIOUS" != "$S" ] || refuse "--previous and --scratch are the same directory"
}

# What the parsers are built from. A resume on other source would carry readings of other bytes.
source_stamp() {
  { git rev-parse HEAD
    git diff HEAD -- grammars rust/src rust/Cargo.toml rust/Cargo.lock
    git ls-files --others --exclude-standard -- grammars rust/src
  } | shasum -a 256 | cut -c1-64
}

already_ok() { [ -f "$S/steps.tsv" ] && awk -F'\t' -v p="$1" -v n="$2" '$1==p && $2==n && ($6=="ok" || $6 ~ /^accepted/) {found=1} END {exit !found}' "$S/steps.tsv"; }
accepted_reason() { local entry; for entry in ${ACCEPT[@]+"${ACCEPT[@]}"}; do [ "${entry%%=*}" = "$1" ] && { printf '%s' "${entry#*=}"; return 0; }; done; return 1; }

resolve() {
  local word="$1"; shift
  case "$word" in
    python3|bash)
      local arg
      for arg in "$@"; do
        case "$arg" in -c) return 0 ;; -*) continue ;; *) [ -e "$arg" ] || { echo "   UNRESOLVED: no such file $arg"; UNRESOLVED=$((UNRESOLVED + 1)); }; return 0 ;; esac
      done ;;
    make)
      local target; for target in "$@"; do :; done
      grep -qE "^${target}:" rust/Makefile || { echo "   UNRESOLVED: no make target $target"; UNRESOLVED=$((UNRESOLVED + 1)); } ;;
    env)
      while [ $# -gt 0 ] && [[ "$1" == *=* ]]; do shift; done
      [ $# -gt 0 ] && resolve "$@" ;;
    */*) [ -e "$word" ] || { echo "   UNRESOLVED: no such file $word"; UNRESOLVED=$((UNRESOLVED + 1)); } ;;
  esac
}

# A verdict that says a check READ NOTHING, or WROTE what it was to compare (REPO-HYGIENE.3, 2026-11-19). Since the
# reports and tables a release re-derives are local outputs, a gate that finds one absent says NOT EVALUATED, or writes
# it, and exits 0: right on a fresh checkout, where there is nothing to hold. In a release every arm must have read
# its subject, and three gates print their OK line all the same (`corpus-key-integrity: OK for what was evaluated`,
# `IDENTITY-CARRIERS: OK (… not_evaluated=2)`, `PIPELINE-LANE-CURRENCY: OK`), which is the line their step waits for. A
# step whose log holds one of these is NOT ok. Measured before it was added: 0 of the 411 step logs of the three
# stored chains (svpp_1023r, svpp_1024r, svpp_1025r) hold one.
UNREAD_VERDICT='NOT EVALUATED( —| \(|:)|not_evaluated=[1-9]|WRITTEN, were absent|WRITTEN \(absent|WRITTEN (—|-) |was absent \(a local output'

# step PHASE NAME VERDICT BUDGET_MB TIMEOUT_S -- command…   (BUDGET_MB 0: light, no guard)
step() {
  local phase=$1 name=$2 verdict=$3 budget=$4 timeout=$5; shift 5; [ "${1:-}" = "--" ] && shift
  STEP_COUNT=$((STEP_COUNT + 1))
  case " $PHASE_NAMES " in *" $phase "*) ;; *) PHASE_NAMES="${PHASE_NAMES:+$PHASE_NAMES }$phase" ;; esac
  if [ "$DRY" = 1 ]; then
    printf '%-8s %-44s %s\n' "$phase" "$name" "${verdict:-<exit code>}"
    resolve "$@"
    return 0
  fi
  [ -n "$RERUN_FROM" ] && [ "$name" = "$RERUN_FROM" ] && RERUN_REACHED=1
  if [ "$RESUME" = 1 ] && [ "$RERUN_REACHED" = 0 ] && already_ok "$phase" "$name"; then echo "== skip [$phase] $name (recorded ok)"; return 0; fi
  [ -f "$S/guard.halt" ] && stop "the guard halted the chain before $name ($S/guard.halt)"
  local log="$S/step_$name.log" start end rc status line reason
  start=$(date +%s)
  echo "== $(date '+%F %T') [$phase] $name"
  if [ "$budget" = 0 ]; then
    "$@" > "$log" 2>&1; rc=$?
  else
    ROOM_HALT_MARKER="$S/guard.halt" bash "$ROOM_GUARD" --budget-mb "$budget" --timeout-s "$timeout" -- "$@" > "$log" 2>&1; rc=$?
  fi
  end=$(date +%s)
  line=""; [ -n "$verdict" ] && line=$(grep -E -- "$verdict" "$log" | tail -1)
  local unread=""
  unread=$(grep -E -m1 -- "$UNREAD_VERDICT" "$log")
  if [ "$rc" -eq 0 ] && { [ -z "$verdict" ] || [ -n "$line" ]; } && [ -z "$unread" ]; then
    status=ok
  elif reason=$(accepted_reason "$name"); then
    status="accepted: $reason"
  else
    status=stopped
  fi
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$phase" "$name" "$start" "$end" "$rc" "$status" >> "$S/steps.tsv"
  echo "   rc=$rc $((end - start))s ${status} ${line:0:230}"
  if [ "$status" = stopped ]; then
    tail -4 "$log" | cut -c1-220 | sed 's/^/   | /'
    [ -z "$unread" ] || [ "$rc" -ne 0 ] || stop "$name: a check in this step read nothing, or wrote what it was to compare: ${unread:0:200} (log: $log). A release does not go on over a check that did not run: put the file back or run its writer, then --resume"
    stop "$name: rc=$rc, wanted /${verdict:-exit 0}/ (log: $log)"
  fi
}

restore() { step "$1" "$2" 'SV-CEREMONY-BINARIES: OK restore' 0 0 -- bash scripts/sv_ceremony_binaries.sh restore "$S"; }
verify() { step "$1" "$2" 'SV-CEREMONY-BINARIES: OK verify' 0 0 -- bash scripts/sv_ceremony_binaries.sh verify "$S"; }
gate() { step "$1" "$2" "${4:-✅}" "${5:-12288}" "${6:-7200}" -- make -C rust SHELL=/bin/bash "$3"; }

# The fingerprint a probe answers for one parser.
fingerprint() { "$1" --parser-fingerprint 2>/dev/null | python3 -c "import json,sys; print(json.load(sys.stdin)['parsers'].get('$2','?'))"; }

# A svpp release does not move the SystemVerilog parser; that is what lets the re-key expect identity.
sv_parser_unchanged() {
  local before now
  before=$(fingerprint "$S/before_release_probe" systemverilog); now=$(fingerprint "$RELEASE_PROBE" systemverilog)
  echo "systemverilog before=$before now=$now"
  echo "systemverilog_preprocessor before=$(fingerprint "$S/before_release_probe" systemverilog_preprocessor) now=$(fingerprint "$RELEASE_PROBE" systemverilog_preprocessor)"
  [ -n "$now" ] && [ "$now" != "?" ] && [ "$before" = "$now" ] && echo "SV-PARSER-UNCHANGED"
}

round_trip_coverage() {
  # Each population's file is named, never globbed: a population that wrote none is a refusal, not a smaller sum.
  local prof label files=()
  for prof in sv_2017 sv_2023 sv_2023_tolerant verilog_2005; do
    for label in bank generated corpus; do files+=("$S/coverage_${label}_$prof.json"); done
  done
  python3 "$ROUNDTRIP" coverage --grammar "$SVPP_GRAMMAR" "${files[@]}"
}

cert_sweep() {
  local seed certified=0
  for seed in $(seq 0 31); do
    ROOM_HALT_MARKER="$S/guard.halt" bash "$ROOM_GUARD" --budget-mb 6000 --timeout-s 3600 -- "$DEBUG_PIPELINE" grammars/systemverilog_preprocessor.ebnf \
      --report-certificate-coverage --entry-rule systemverilog_preprocessor_file --count 40 --seed "$seed" \
      --cert-union-config systemverilog_preprocessor_file:sv_2023 --cert-union-config systemverilog_preprocessor_file:verilog_2005 > "$S/cert_seed$seed.log" 2>&1
    local line; line=$(grep -m1 'CERTIFICATE-COVERAGE:' "$S/cert_seed$seed.log" | cut -c1-260)
    echo "seed $seed $line"
    case "$line" in *fully_certified=true*) certified=$((certified + 1)) ;; esac
  done
  echo "CERT-SWEEP: certified=$certified of 32"
}

# Is each seed's file of generated samples ONE text the parser reads? The generator writes a seed's 4,000 samples into one file,
# a line end after each, and the family phase's round trip reads that file as one input. Each sample was parsed alone when it
# was written; the file is a text nothing had parsed. Release 1.0.21's second run stopped at that round trip, on one file of
# twelve under sv_2023: a `define of one sample read on into the samples after it, through a macro string that the grammar
# let cross lines (SV-CORPUS-GRAD.13c.2v.52). The debug probe parses each file here, before the release build. A refused
# file is named with the position: `joined_sample_refusal.py` beside the stress tool finds the sample.
joined_samples() {
  local prof=$1 file log files=0 refused=0
  for file in "$S/stress_final_$prof"/seed*.json.txt; do
    [ -f "$file" ] || continue
    files=$((files + 1)); log="$S/joined_${prof}_$(basename "$file" .json.txt).log"
    if ! "$DEBUG_PROBE" --parse systemverilog_preprocessor "$file" --profile "$prof" > "$log" 2>&1; then
      refused=$((refused + 1))
      echo "JOINED-SAMPLES-REFUSED: profile=$prof file=$file $(grep -m1 -o 'did not consume full input at position [0-9]*' "$log")"
    fi
  done
  echo "JOINED-SAMPLES: profile=$prof files=$files refused=$refused"
}

manifest_stable_on_second_pass() {
  cmp -s "$CHAR/adjudication_manifest_sv2023.tsv" "$S/manifest_sv2023.pass1" && echo "PASS2: unchanged" || echo "PASS2: the sv_2023 manifest MOVED on the second pass"
}

# Publish a report's derived block from its producer.
splice() {
  python3 - "$1" "$2" <<'PY'
import re, subprocess, sys, pathlib
page, cmd = sys.argv[1], sys.argv[2]
fresh = subprocess.run(cmd, shell=True, capture_output=True, text=True).stdout
m = re.search(r"<!-- BEGIN DERIVED.*?<!-- END DERIVED -->", fresh, re.S)
assert m, f"producer printed no derived block: {cmd}"
p = pathlib.Path(page); s = p.read_text()
new = re.sub(r"<!-- BEGIN DERIVED.*?<!-- END DERIVED -->", lambda _: m.group(0), s, count=1, flags=re.S)
p.write_text(new); print("spliced", page, "changed" if new != s else "unchanged")
PY
}

pipeline_lane() {
  # $1 phase, $2 step, $3 profile. The lane is the ceremony's long step: its own cap, and the policy's start level (1.0.14's
  # first run started lanes at 60 % and the sv_2023 lane waited 9 h 43 min at 62-89 % Memory Used, then ran in 767 s).
  # The library's expansion tool is the debug one this ceremony builds: the one beside the release probe is not rebuilt.
  step "$1" "$2" 'PIPELINE-LANE: files=[0-9]+ .*timeout=0 crash=0' 16384 14400 -- \
    env PGEN_PIPELINE_PROFILE="$3" PGEN_PARSE_PROBE_BIN="$LANE_PROBE" PGEN_PIPELINE_AST_PIPELINE="$DEBUG_PIPELINE" PGEN_PIPELINE_TIMEOUT_S=600 PGEN_PIPELINE_JOBS="$LANE_JOBS" bash stimuli/run_pipeline_lane.sh all
}

phase_build() {
  local prof
  step build focus 'memory-guard: completed exit=0' 12288 3600 -- make -C rust SHELL=/bin/bash focus_systemverilog_preprocessor
  step build debug_pair 'memory-guard: completed exit=0' 12288 3600 -- bash -c "cd rust && exec cargo build --offline --features '$FEATURES' --bin ast_pipeline --bin parseability_probe"
  # The certificate over its 32 seeds, read on the debug pipeline as soon as it is built (since 1.0.21). It takes about four
  # minutes and reads the grammar and that binary, nothing else. Through 1.0.20 it was the family phase's step after the round
  # trips: the first 1.0.21 build stopped there 1 h 09 min in, on a rule ten probes had missed at one seed.
  step build cert_sweep 'CERT-SWEEP: certified=32 of 32' 0 0 -- cert_sweep
  # The generation steps read the debug pair alone, so they stand here, before the release build, since 1.0.21: about half an
  # hour of the chain's five. Through 1.0.20 they were steps of the family phase, after a build of two hours. That release's
  # second run stopped 2 h 36 min in on a text the stress had written and nothing had parsed whole (see `joined_samples`).
  # Twelve seeds since 1.0.15 (SV-CORPUS-GRAD.13c.2v.30 finding 3): the shipped 1.0.14 grammar read 0 refused at seeds 1-4, which
  # this step ran, and 1 refused of 32,001 at seeds 5-12, which nothing ran. A sample, not a proof: 48,000 samples per profile.
  # At 1.0.15 itself the twelve seeds read 3 refused of 48,003 under verilog_2005 (SV-CORPUS-GRAD.13c.2v.32, closed by 1.0.16).
  # sv_2023_tolerant since 1.0.16 (SV-CORPUS-GRAD.13c.2v.33): no step had ever run that profile, and it refused 41 of 8,041 samples
  # at 1.0.15. The census loop above keeps its three profiles; this loop has its own list.
  # Depth 48 since 1.0.18 (SV-CORPUS-GRAD.13c.2v.40 and .41). At the generator's default budget (24) a seed under sv_2023 completed
  # 143 of 220 branches, and 25 were picked and never completed: the 1800-2023 condition's rules, a default value's leaves and
  # groups. The generator writes a sibling and says nothing, so `refused=0` was a statement about text that held none of them; run
  # at 40 on 1.0.17 it read 82 refused of 144,082 (ledger SVPP-0033). Scanned on one seed: 16 dead at 28, 4 at 32, 0 at 40 and at
  # 48. `--require-no-dead-branch` stops the step when a grammar edit makes 48 too shallow.
  # What "dead" is, since SV-CORPUS-GRAD.13c.2v.43: picked and never completed, EXCEPT a later alternative of a rule the grammar
  # declares `@branch_policy: ordered` that was picked only where an earlier one had failed. That one is an untested fallback
  # (`untested_fallbacks=N` on the line, printed, no stop): by the first definition twelve seeds at 40 stopped under two profiles
  # on ONE pick of `p_macro_usage_arguments::root#1`, at the one place where the rule's first alternative had run out of depth.
  for prof in sv_2017 sv_2023 verilog_2005 sv_2023_tolerant; do
    step build "stress_$prof" 'CLOSED-LOOP-STRESS: .* refused=0 .* dead_branches=0 ' 12288 7200 -- python3 "$STRESS" --bin "$DEBUG_PIPELINE" --probe "$DEBUG_PROBE" --count 4000 --seeds 1,2,3,4,5,6,7,8,9,10,11,12 --profile "$prof" --max-depth 48 --require-no-dead-branch --out "$S/stress_final_$prof"
  done
  # Steered generation under EACH profile, since SV-CORPUS-GRAD.13c.2v.44: the family quality gate steers under the default
  # profile only. This drives every target of the engine's reach report under the profile and stops when the generator cannot
  # complete a branch the report calls reachable, when it completes one the report calls unreachable, or when the parser refuses
  # a steered sample (572 to 775 of them a profile). About 5 s a profile.
  # WHAT IT DOES NOT SHOW: that the parser read each construct. The generator completes some branches only in helper probes, and
  # the parser reads text written from an ordered rule's later alternative through the earlier one. The steered samples hold NO
  # malformed-directive item under any profile; the bank pins those, and the census below counts it.
  for prof in sv_2017 sv_2023 verilog_2005 sv_2023_tolerant; do
    step build "target_drive_$prof" 'SVPP-TARGET-DRIVE: .* reachable_not_completed=0 unreachable_but_completed=0 .* parser_rejections=0 generation_errors=0 ' 12288 7200 -- python3 "$TARGET_DRIVE" --bin "$DEBUG_PIPELINE" --profile "$prof" --out "$S/target_drive_$prof"
  done
  for prof in sv_2017 sv_2023 verilog_2005 sv_2023_tolerant; do
    step build "joined_samples_$prof" 'JOINED-SAMPLES: profile=[a-z0-9_]+ files=12 refused=0$' 0 0 -- joined_samples "$prof"
  done
  # The pinned release profile (plain --release), never a lowmem override: that binary read 19 % slower on an untouched path.
  ROOM_PCT=50 step build release_probe 'memory-guard: completed exit=0' 16384 5400 -- bash -c "cd rust && exec cargo build --offline --release --features '$FEATURES' --bin parseability_probe"
  step build snapshot_binaries 'SV-CEREMONY-BINARIES: OK snapshot' 0 0 -- bash scripts/sv_ceremony_binaries.sh snapshot "$S"
  step build sv_parser_unchanged 'SV-PARSER-UNCHANGED' 0 0 -- sv_parser_unchanged
}

phase_tests() {
  step tests family_tests '^test result: ok\. [0-9]+ passed; 0 failed' 12288 3600 -- bash -c "cd rust && exec cargo test --offline --features '$FEATURES' --lib -- families::systemverilog"
  restore tests restore_after_tests
  # The pins, read FIRST on the release's own probe (OPS-MEMSAFE.10). They take 30 s, and the re-key reads them again on
  # the final bytes; the reader switch's run met a pin that the release moved 4 h in, after the family and mirror gates.
  step tests pins_first 'ADJUDICATION-REPROS: checked=.*failures=0' 16384 7200 -- python3 stimuli/sv/run_adjudication_repros.py
}

phase_family() {
  local prof pa
  # Before the gates: the book's grammar reference renders from the release's grammar (1.0.14's first run stopped here).
  # Since REPO-HYGIENE.3 item 9 the book renders it at build time and the page keeps the empty block: nothing to write.
  step family grammar_reference 'grammar-reference: OK' 0 0 -- bash scripts/report_grammar_reference.sh systemverilog_preprocessor --check
  step family bank 'SVPP-CORPUS-CENSUS-BANK: .*failures=0' 12288 7200 -- python3 "$CENSUS" --bank --probe "$RELEASE_PROBE"
  for prof in default sv_2023 verilog_2005; do
    pa=(); [ "$prof" != default ] && pa=(--profile "$prof")
    step family "census_$prof" 'SVPP-CORPUS-CENSUS: profile=.*unadjudicated=0 stale_dispositions=0' 12288 7200 -- \
      python3 "$CENSUS" --probe "$RELEASE_PROBE" --before "$PREVIOUS/bin/release/parseability_probe" ${pa[@]+"${pa[@]}"} --jobs 6
    step family "disp_$prof" 'SVPP-CORPUS-CENSUS: OK' 12288 7200 -- python3 "$CENSUS" --check-dispositions ${pa[@]+"${pa[@]}"}
  done
  # What no generated sample holds, the bank holds, counted: a malformed directive inside a conditional group, under each of the
  # directive words the profile has (fifteen; fourteen under verilog_2005, where `undefineall is no keyword). The bank held 3 of
  # 15 before SV-CORPUS-GRAD.13c.2v.44. A case removed, or a word added to `group_directive_word`, stops the release here.
  # Since svpp 1.0.26 `define is the word `group_define_line` opens with, counted beside the rule's fourteen.
  [ "$DRY" = 1 ] || ls docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/bank/*.sv > "$S/list_bank_malformed.txt"
  for prof in sv_2017 sv_2023 verilog_2005 sv_2023_tolerant; do
    words=15; [ "$prof" = verilog_2005 ] && words=14
    step family "malformed_census_$prof" "SVPP-MALFORMED-DIRECTIVE-CENSUS: .* directive_words_held=$words of 15 " 0 0 -- python3 "$MALFORMED_CENSUS" --probe "$RELEASE_PROBE" --profile "$prof" --list "$S/list_bank_malformed.txt" --require-words "$words"
  done
  # The tree holds every byte (1.0.17, schema 9). Four instruments, all on the release probe:
  #   the comment census under each profile, `--check` (no dropped marker, every case parsed);
  #   the round trip over the bank, the corpus and the generated samples the stress steps just wrote (a seed's file is one input);
  #   and each tree against the PREVIOUS release's: the old tree plus added fields, the same verdict. A release that means to
  #   change an existing field passes `--accept tree_compat_<profile>=REASON`.
  step family round_trip_table 'SVPP-ROUND-TRIP-TABLE: key_sets=[0-9]+ conflicts=0' 0 0 -- python3 "$ROUNDTRIP" table --grammar "$SVPP_GRAMMAR"
  [ "$DRY" = 1 ] || ls docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/bank/*.sv > "$S/list_bank.txt"
  for prof in sv_2017 sv_2023 sv_2023_tolerant verilog_2005; do
    step family "dropped_text_$prof" 'SVPP-DROPPED-TEXT-CENSUS-TOTAL: .* refused=0 .* missing=0 ' 0 0 -- python3 "$DROPPED" --probe "$PWD/$RELEASE_PROBE" --profile "$prof" --work "$PWD/$S/dropped_text_$prof" --check
    step family "round_trip_bank_$prof" 'SVPP-ROUND-TRIP-POPULATION: .* differs=0 .* timeout=0' 0 0 -- python3 "$ROUNDTRIP" population --grammar "$SVPP_GRAMMAR" --profile "$prof" --list "$S/list_bank.txt" --probe "$RELEASE_PROBE" --label bank --coverage-out "$S/coverage_bank_$prof.json"
    [ "$DRY" = 1 ] || ls "$S/stress_final_$prof"/seed*.json.txt > "$S/list_generated_$prof.txt"
    step family "round_trip_generated_$prof" 'SVPP-ROUND-TRIP-POPULATION: .* differs=0 refused=0 timeout=0' 12288 7200 -- python3 "$ROUNDTRIP" population --grammar "$SVPP_GRAMMAR" --profile "$prof" --list "$S/list_generated_$prof.txt" --probe "$RELEASE_PROBE" --label generated --coverage-out "$S/coverage_generated_$prof.json"
    files="$S/corpus_files.txt"; [ "$prof" = verilog_2005 ] && files="$S/lane_v2005.txt"
    step family "round_trip_corpus_$prof" 'SVPP-ROUND-TRIP-POPULATION: .* differs=0 .* timeout=0' 12288 7200 -- python3 "$ROUNDTRIP" population --grammar "$SVPP_GRAMMAR" --profile "$prof" --list "$files" --probe "$RELEASE_PROBE" --label corpus --coverage-out "$S/coverage_corpus_$prof.json"
    step family "tree_compat_$prof" 'SVPP-ADDED-FIELDS-ONLY: .* shape_changed=0 verdict_moved=0' 12288 7200 -- python3 "$ROUNDTRIP" added --old-probe "$S/before_release_probe" --new-probe "$RELEASE_PROBE" --profile "$prof" --list "$files"
  done
  # What the rebuilt trees HELD, per annotation shape, over the twelve populations above (SV-CORPUS-GRAD.13c.2v.40). At 1.0.17 the
  # round trip read differs=0 on 52,079 trees, and three shapes of a 1800-2023 condition (`->`, `<->`, a nested parenthesis) were
  # in none of them: no generated sample, no corpus file and no bank case held one. A shape nothing held stops the release.
  step family round_trip_coverage 'SVPP-ROUND-TRIP-COVERAGE: .* never=0 ' 0 0 -- round_trip_coverage
  local g verdict
  for g in $FAMILY_GATES; do
    verdict='✅'
    [ "$g" = sv_preprocessor_formal_exhaustive_closure_gate ] && verdict='zero_plausible_grammar_level_gap_proof_surface=true'
    gate family "fam_$g" "$g" "$verdict"
  done
  restore family restore_after_gates
  step family reproducibility 'generated-reproducibility:' 12288 7200 -- bash scripts/check_generated_reproducibility.sh --rebaseline
  step family lib_suite '^test result: ok\. [0-9]+ passed; 0 failed' 12288 7200 -- bash -c "cd rust && exec cargo test --offline --features '$FEATURES' --lib"
  step family clippy '✅ clippy_on_rust_change completed' 12288 7200 -- make -C rust SHELL=/opt/homebrew/bin/bash clippy_on_rust_change
  gate family parse_cost sv_parse_cost_ratchet 'parse-cost ratchet holds'
  restore family restore_after_lib_suite
}

phase_mirror() {
  # GRAMMAR-WELLFORMED.H.20.4 (svpp 1.0.19): `ebnf_frontend_dual_run_diff` is the REPORT form of the envelope ratchet. It
  # prints `fail` on a grammar's row and exits 0 with a ✅ line of its own. From release 1.0.10 to 1.0.18 this grammar's row
  # read fail (81 to 142 against a ceiling of 80) and nine runs of this step passed on that ✅. The line below is printed
  # only when every row passes.
  local g verdict limit
  for g in $MIRROR_GATES; do
    verdict='✅'
    [ "$g" = ebnf_frontend_dual_run_diff ] && verdict='EBNF dual-run differential passed for all tracked grammars'
    # SV-CORPUS-GRAD.13c.2v.75 (2026-12-29): the family status gate ran 6,733 s on 2026-12-24, 94 % of the 7,200 s every
    # gate gets. On a busy host its guard killed it at the limit in its third of eleven sub-gates, still progressing. Much
    # of its time is the library compiled again at each sub-gate (ENGINE-UNIVERSAL-SERVICES.214). It gets three times its
    # measured run, 21,600 s, which still stops a hang, until that repair brings it back under the default.
    limit=7200
    [ "$g" = sv_parser_family_status_gate ] && limit=21600
    gate mirror "mirror_$g" "$g" "$verdict" 12288 "$limit"
  done
  restore mirror restore_after_mirror
}

movers() { step rekey "movers_$1" "$MOVERS_VERDICT" 0 0 -- python3 scripts/sv_rekey_movers.py compare "$S" "$1" $MESSAGES_FLAG $DECLARED_FLAG; }

phase_rekey() {
  local p lane files
  gate rekey fam_zero_gap_rerun sv_preprocessor_zero_plausible_gap_proof_gate '✅' 16384
  restore rekey restore_after_zero_gap
  step rekey pins 'ADJUDICATION-REPROS: checked=.*failures=0' 16384 7200 -- python3 stimuli/sv/run_adjudication_repros.py
  for lane in sv sv2023 sv2005; do step rekey "lane_$lane" '' 16384 7200 -- stimuli/run_external_corpus.sh "$lane" 60 8 0; done
  movers raw
  for p in sv_2017 sv_2023 verilog_2005; do
    files="$S/corpus_files.txt"; [ "$p" = verilog_2005 ] && files="$S/lane_v2005.txt"
    step rekey "ast_sweep_$p" 'AST-IDENTITY-SWEEP: .*ast_moved=0 verdict_moved=0' 0 0 -- python3 "$SWEEP" --a "$S/before_release_probe" --b "$RELEASE_PROBE" --profile "$p" --files "$files" --out "$S/ast_sweep_$p.tsv" --jobs 8
  done
  step rekey adjudicate '^match=[0-9]+ unexplained=0' 16384 7200 -- python3 stimuli/sv/adjudicate_external_corpus.py
  step rekey sv2023_census 'SV2023-LANE-CENSUS: .*2017_only_pass=0 population_breaches=0' 16384 7200 -- python3 docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/census.py
  step rekey parity '' 16384 7200 -- python3 docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/production_parity.py --write
  step rekey keep_pass1 '' 0 0 -- cp "$CHAR/adjudication_manifest_sv2023.tsv" "$S/manifest_sv2023.pass1"
  step rekey adjudicate2 '^match=[0-9]+ unexplained=0' 16384 7200 -- python3 stimuli/sv/adjudicate_external_corpus.py
  step rekey second_pass 'PASS2: unchanged' 0 0 -- manifest_stable_on_second_pass
  pipeline_lane rekey pipeline_lane_sv_2017 sv_2017
  step rekey pipeline_report '' 16384 7200 -- python3 stimuli/sv/pipeline_vs_raw.py --probe "$LANE_PROBE"
  step rekey dark_chained '' 16384 7200 -- python3 stimuli/sv/audit_dark_chained_only.py
  step rekey dark_worklist '' 16384 7200 -- python3 stimuli/sv/adjudicate_dark_worklist.py
  # The re-adjudication reads the two tables the dark steps write (dark_chained_only/audit.tsv, adjudication.tsv), and
  # neither dark step reads it: it runs after them, and before every step that reads it (verdict_coverage, the two
  # pipeline censuses). Run before them through 1.0.256, it rendered on the last release's tables (SV-CORPUS-GRAD.13c.2v.74).
  step rekey pipeline_readj 'PIPELINE-READJUDICATION:' 16384 7200 -- python3 stimuli/sv/pipeline_readjudication.py --probe "$LANE_PROBE"
  step rekey verdict_coverage 'PIPELINE: ' 16384 7200 -- python3 stimuli/sv/corpus_verdict_coverage.py
  step rekey provenance '' 16384 7200 -- python3 docs/tasks/artifacts/corpus_key_audit/key_provenance_census.py
  pipeline_lane rekey pipeline_lane_sv_2023 sv_2023
  step rekey census2023 'PIPELINE-SV2023-CENSUS: .*2017_only_pass=0 population_breaches=0' 16384 7200 -- python3 docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_lane/census.py
  pipeline_lane rekey pipeline_lane_sv_2023_tolerant sv_2023_tolerant
  step rekey census_tolerant 'PIPELINE-TOLERANT-CENSUS: .*2023_only_pass=0 population_breaches=0' 16384 7200 -- python3 docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_lane/census.py --other sv_2023_tolerant
  movers pipeline
  movers tables
  step rekey kw_enum '' 16384 7200 -- python3 stimuli/sv/lrm_keyword_enumeration_census.py --write
  step rekey kw_v2005 '' 16384 7200 -- python3 stimuli/sv/v2005_keyword_faithfulness_census.py --write
  restore rekey restore_before_censuses
  step rekey rejects_census 'REJECTS-OWN-FILE-CENSUS:' 16384 7200 -- python3 docs/tasks/artifacts/sv_corpus_grad/rejects_own_file_census/census.py
  step rekey rejects_check 'REJECTS-OWN-FILE-CENSUS: OK' 16384 7200 -- python3 docs/tasks/artifacts/sv_corpus_grad/rejects_own_file_census/census.py --check
  step rekey x13a_census 'ANSWER-KEY-INTENDED-INVALID-CENSUS: .*disagree=0' 16384 7200 -- python3 docs/tasks/artifacts/sv_corpus_grad/answer_key_intended_invalid/census.py
  step rekey key_integrity 'corpus-key-integrity: OK' 16384 7200 -- bash scripts/check_corpus_key_integrity.sh
  step rekey identity_carriers 'IDENTITY-CARRIERS: OK' 16384 7200 -- bash scripts/check_identity_carriers.sh
  step rekey pipeline_currency 'PIPELINE-LANE-CURRENCY: OK' 16384 7200 -- bash scripts/check_pipeline_lane_currency.sh
  step rekey denominator 'sv-corpus-denominator: OK' 16384 7200 -- bash scripts/check_sv_corpus_denominator.sh
  restore rekey restore_after_rekey
  verify rekey verify_after_rekey
}

phase_final() {
  # The family status blocks are rendered when the books are built (REPO-HYGIENE.3 item 9, PGEN-REPO-HYGIENE-0073): the
  # three splices that wrote them into the tracked pages are gone; status_check_all below holds each block empty in its
  # page and renders it from this release's outputs.
  step final splice_cert 'spliced ' 0 0 -- splice docs/book/src/grammar-certification-status.md "bash scripts/report_grammar_certification.sh --markdown"
  step final cert_restamp 'restamped' 0 0 -- bash scripts/check_grammar_certification.sh --restamp
  step final status_check_all 'report_family_status: OK' 0 0 -- bash scripts/report_family_status.sh --check-all
  step final cert_check 'grammar-certification: OK' 0 0 -- bash scripts/report_grammar_certification.sh --check docs/book/src/grammar-certification-status.md
  step final svpp_book_html '' 0 0 -- mdbook build docs/systemverilog_preprocessor_parser_book
  step final svpp_book_gate '✅' 0 0 -- make -C rust SHELL=/bin/bash systemverilog_preprocessor_parser_book_gate
  step final sv_book_html '' 0 0 -- mdbook build docs/systemverilog_parser_book
  step final sv_book_gate '✅' 0 0 -- make -C rust SHELL=/bin/bash systemverilog_parser_book_gate
  step final mdbook_docs_gate '✅' 0 0 -- make -C rust SHELL=/bin/bash mdbook_docs_gate
  restore final restore_last
  verify final verify_last
}

all_phases() { phase_build; phase_tests; phase_family; phase_mirror; phase_rekey; phase_final; }

cmd_prep() {
  parse_args "$@"
  mkdir -p "$S"
  echo "== $(date '+%F %T') prep: the doctrines on the release's source"
  local report; report="$S/prep_doctrines.log"
  bash scripts/check_doctrines.sh > "$report" 2>&1
  local failing id breach=0
  failing=$(grep -E '^ *✗ FAIL ' "$report" | sed -E 's/^ *✗ FAIL +([^ ]+).*/\1/')
  for id in $failing; do
    case " ${DOCTRINE_MAY_FAIL[*]-} " in
      *" $id "*) echo "   ✗ $id (named: can only pass after the chain)" ;;
      *) echo "   ✗ $id"; breach=1 ;;
    esac
  done
  [ "$breach" = 0 ] || stop "a doctrine is RED before the chain: read $report. Name one that can only pass after the chain with --doctrine-may-fail ID; a source doctrine is fixed now, not after the re-key"
  # Every page's derived blocks, as the chain's last step (mdbook_docs_gate) reads them (REPO-HYGIENE.6): in svpp 1.0.26 a
  # contract line read as a fence hid seven blocks, every doctrine passed, and the chain stopped at its end after 5 h 50 min.
  echo "== $(date '+%F %T') prep: every page's derived blocks, as the chain's last step reads them"
  python3 -I scripts/mdbook_derived_blocks.py check --render > "$S/prep_derived_blocks.log" 2>&1 \
    || stop "a page's derived blocks are not as the books build them: read $S/prep_derived_blocks.log (mdbook_docs_gate, the chain's last step, stops on it)"
  tail -n 1 "$S/prep_derived_blocks.log"
  git diff --quiet -- "$CHAR" || stop "a tracked file under $CHAR moved: take the before-copies from a committed tree"
  python3 scripts/sv_rekey_movers.py snapshot "$S" || exit $?
  cp "$RELEASE_PROBE" "$S/before_release_probe" && cp "$DEBUG_PROBE" "$S/before_debug_probe" || stop "the before-probes could not be copied"
  awk -F'\t' '{print $3}' "$CHAR/results.tsv" > "$S/corpus_files.txt"
  awk -F'\t' '{print $3}' "$CHAR/results_v2005.tsv" > "$S/lane_v2005.txt"
  source_stamp > "$S/source_stamp"
  python3 scripts/svpp_ceremony_durations.py estimate
  echo "CEREMONY-PREP-DONE: $S; foreign heavy jobs: $(pgrep -lx cargo | wc -l | tr -d ' ') cargo, $(pgrep -lx rustc | wc -l | tr -d ' ') rustc"
}

cmd_run() {
  parse_args "$@"
  need_previous
  [ -f "$S/before_dumps/MANIFEST.tsv" ] && [ -x "$S/before_release_probe" ] || refuse "$S has no before-copies: run prep first, on the release's source, before a byte is generated"
  local stamp; stamp=$(source_stamp)
  if [ "$RESUME" = 1 ]; then
    [ -f "$S/steps.tsv" ] || refuse "--resume: $S has no recorded run"
    [ "$(cat "$S/steps.source_stamp" 2>/dev/null)" = "$stamp" ] || refuse "--resume: the source moved since this run started, so its readings are of other bytes"
  else
    [ ! -f "$S/steps.tsv" ] || refuse "$S/steps.tsv exists: --resume, or use a fresh directory (a scratch directory name is not a fresh directory)"
    [ "$(cat "$S/source_stamp" 2>/dev/null)" = "$stamp" ] || refuse "the source moved since prep: run prep again, the doctrines read the source"
    printf '%s\n' "$stamp" > "$S/steps.source_stamp"
    printf 'lane_jobs\t%s\nlane_probe\t%s\n' "$LANE_JOBS" "$LANE_PROBE" > "$S/steps.parameters"
  fi
  if [ -n "$RERUN_FROM" ]; then
    ( DRY=1; all_phases ) | awk '{print $2}' | grep -qx -- "$RERUN_FROM" || refuse "--rerun-from $RERUN_FROM: no step has that name (\`steps\` lists them)"
  fi
  rm -f "$S/ceremony.stopped" "$S/guard.halt"
  export CARGO_BUILD_JOBS=2
  all_phases
  python3 scripts/svpp_ceremony_durations.py read "$S"
  echo "CEREMONY-DONE: $S"; touch "$S/ceremony.done"
}

cmd_steps() {
  parse_args "$@"
  need_previous
  DRY=1
  all_phases
  echo "CEREMONY-STEPS: phases=$(echo "$PHASE_NAMES" | wc -w | tr -d ' ') steps=$STEP_COUNT unresolved=$UNRESOLVED"
  [ "$UNRESOLVED" = 0 ]
}

# Only for --self-test: stop / resume / accept on throwaway steps. A step that succeeds, one whose verdict line is absent, a resume.
selftest_steps() {
  parse_args "$@"
  step demo first 'yes' 0 0 -- echo yes
  step demo second 'wanted' 0 0 -- echo other
  step demo third '' 0 0 -- true
}
# Only for --self-test: a gate that exits 0 and prints its OK line beside the line in CEREMONY_SELFTEST_LINE.
selftest_unread_steps() {
  parse_args "$@"
  step demo evaluated 'gate: OK' 0 0 -- printf '%s\n' 'gate: (1) held' 'gate: OK'
  step demo unread 'gate: OK' 0 0 -- printf '%s\n' "${CEREMONY_SELFTEST_LINE:-gate: (2) held}" 'gate: OK'
  step demo after '' 0 0 -- true
}

self_test() {
  local base="rust/target/svpp_ceremony_selftest.$$" pass=0 fail=0 out rc
  rm -rf "$base"; mkdir -p "$base/release/bin/release" "$base/empty"
  : > "$base/release/bin/identity.tsv"; : > "$base/release/bin/release/parseability_probe"; chmod +x "$base/release/bin/release/parseability_probe"
  check() { # title want_rc want_text; reads out, rc
    case "$out" in
      *"$3"*) if [ "$rc" = "$2" ]; then pass=$((pass + 1)); echo "  PASS  $1"; return; fi ;;
    esac
    fail=$((fail + 1)); echo "  FAIL  $1: rc=$rc (wanted $2), '$3' not in: ${out:0:260}"
  }
  out=$(bash -n "$SELF" 2>&1); rc=$?; check "the script parses" 0 ""
  out=$(bash "$SELF" run --previous "$base/release" 2>&1); rc=$?; check "run with no --scratch REFUSES" 2 "--scratch has no default"
  out=$(bash "$SELF" run --scratch "$base/s" 2>&1); rc=$?; check "run with no --previous REFUSES" 2 "--previous has no default"
  out=$(bash "$SELF" run --scratch "$base/s" --previous "$base/empty" 2>&1); rc=$?; check "a --previous that is no release's directory REFUSES" 2 "is not a release's scratch directory"
  out=$(bash "$SELF" run --scratch "$base/release" --previous "$base/release" 2>&1); rc=$?; check "--previous equal to --scratch REFUSES" 2 "same directory"
  out=$(bash "$SELF" run --scratch "$base/s" --previous "$base/release" 2>&1); rc=$?; check "run with no prep REFUSES" 2 "run prep first"
  out=$(bash "$SELF" steps --scratch "$base/s" --previous "$base/release" 2>&1); rc=$?; check "every step's script and make target resolves" 0 "unresolved=0"
  case "$(printf '%s\n' "$out" | grep -nE ' (grammar_reference|fam_systemverilog_preprocessor_parser_book_gate) ' | sed -E 's/^[0-9]+: *[a-z]+ +([a-z_]+).*/\1/' | tr '\n' ';')" in
    'grammar_reference;fam_systemverilog_preprocessor_parser_book_gate;') pass=$((pass + 1)); echo "  PASS  the grammar reference is derived before the gate that reads it" ;;
    *) fail=$((fail + 1)); echo "  FAIL  the book gate does not follow the grammar reference" ;;
  esac
  mkdir -p "$base/s"
  out=$(bash "$SELF" _selftest_steps --scratch "$base/s" 2>&1); rc=$?; check "a verdict line that is absent stops the chain" 1 "CEREMONY-STOPPED: second"
  case "$(cut -f2,6 "$base/s/steps.tsv" | tr '\t\n' '=;')" in
    'first=ok;second=stopped;') pass=$((pass + 1)); echo "  PASS  the seconds and the status of each step are recorded" ;;
    *) fail=$((fail + 1)); echo "  FAIL  steps.tsv: $(cat "$base/s/steps.tsv")" ;;
  esac
  out=$(bash "$SELF" _selftest_steps --scratch "$base/s" --resume 2>&1); rc=$?; check "a resume skips a recorded step and stops at the RED one again" 1 "skip [demo] first"
  out=$(bash "$SELF" _selftest_steps --scratch "$base/s" --resume --accept "second=the reason" 2>&1); rc=$?; check "--accept passes the named step" 0 "accepted: the reason"
  grep -q 'accepted: the reason' "$base/s/steps.tsv" && { pass=$((pass + 1)); echo "  PASS  the reason is kept in steps.tsv"; } || { fail=$((fail + 1)); echo "  FAIL  no accepted row"; }
  out=$(bash "$SELF" _selftest_steps --scratch "$base/s" --resume --rerun-from first --accept "second=the reason" 2>&1); rc=$?
  case "$out" in *"skip [demo] first"*) rc=9 ;; esac; check "--rerun-from runs a recorded step again" 0 "[demo] first"
  out=$(bash "$SELF" _selftest_steps --scratch "$base/s" --rerun-from first 2>&1); rc=$?; check "--rerun-from without --resume REFUSES" 2 "goes with --resume"
  # a gate that exits 0 with its OK line while one of its arms read nothing: the step is not ok (REPO-HYGIENE.3)
  local n=0 unread_line
  while IFS= read -r unread_line; do
    n=$((n + 1)); mkdir -p "$base/u$n"
    out=$(CEREMONY_SELFTEST_LINE="$unread_line" bash "$SELF" _selftest_unread_steps --scratch "$base/u$n" 2>&1); rc=$?
    check "an OK line beside an unread verdict stops the chain ($n: ${unread_line:0:44})" 1 "CEREMONY-STOPPED: unread: a check in this step read nothing"
  done <<'UNREAD'
gate: NOT EVALUATED — the table is a local output this checkout does not have
gate: ⚠️ NOT EVALUATED (A6) — the raw lane dumps are local outputs, absent here
GATE: OK (live=17 frozen=7 rows_equal=91 notes=3 not_evaluated=2)
gate: OK for what was evaluated — held: A1; WRITTEN, were absent and are not compared: A5; NOT EVALUATED: none
gate: (5) CENSUS — census.tsv WRITTEN (absent, a local output; not compared); rows=16336
tool: WRITTEN — census.tsv was absent (a local output): written from this derivation, not compared
gate: (2) REPORT — TOOL: OK — report.md was absent (a local output since a commit): written from the dumps
gate: OK (tuple 1/2/3/4/5; artifacts fresh: none compared; WRITTEN, were absent local outputs and are not compared: a.tsv)
gate: note — WRITTEN — entries.tsv under a/b: absent local baseline file(s), written from this re-measure
UNREAD
  case "$(cut -f2,6 "$base/u1/steps.tsv" | tr '\t\n' '=;')" in
    'evaluated=ok;unread=stopped;') pass=$((pass + 1)); echo "  PASS  the step before it is ok, the step is stopped, the step after it did not run" ;;
    *) fail=$((fail + 1)); echo "  FAIL  steps.tsv: $(cat "$base/u1/steps.tsv")" ;;
  esac
  mkdir -p "$base/u0"
  out=$(CEREMONY_SELFTEST_LINE='GATE: OK (live=19 frozen=7 rows_equal=99 notes=3 not_evaluated=0); the arm is NOT EVALUATED on a fresh checkout, said in prose' bash "$SELF" _selftest_unread_steps --scratch "$base/u0" 2>&1); rc=$?
  check "a count of zero and the words in a sentence do not stop it" 0 "[demo] after"
  out=$(CEREMONY_SELFTEST_LINE='gate: NOT EVALUATED — x' bash "$SELF" _selftest_unread_steps --scratch "$base/u1" --resume --accept "unread=the reason" 2>&1); rc=$?
  check "--accept passes an unread step with its reason" 0 "accepted: the reason"
  printf 'x' > "$base/s/steps.source_stamp"; : > "$base/s/before_release_probe"; chmod +x "$base/s/before_release_probe"; mkdir -p "$base/s/before_dumps"; : > "$base/s/before_dumps/MANIFEST.tsv"
  out=$(bash "$SELF" run --scratch "$base/s" --previous "$base/release" --resume 2>&1); rc=$?; check "a resume on moved source REFUSES" 2 "the source moved"
  out=$(bash "$SELF" run --scratch "$base/s" --previous "$base/release" 2>&1); rc=$?; check "a run into a used directory REFUSES" 2 "not a fresh directory"
  rm -rf "$base"
  echo "SVPP-RELEASE-CEREMONY-SELF-TEST: pass=$pass fail=$fail"
  [ "$fail" = 0 ]
}

verb="${1:-}"; [ $# -gt 0 ] && shift
case "$verb" in
  prep) cmd_prep "$@" ;;
  run) cmd_run "$@" ;;
  steps) cmd_steps "$@" ;;
  durations) python3 scripts/svpp_ceremony_durations.py read "${1:-}" ;;
  --self-test) self_test ;;
  _selftest_steps) selftest_steps "$@" ;;
  _selftest_unread_steps) selftest_unread_steps "$@" ;;
  *) sed -n '2,/^set -uo/p' "$SELF" | sed '$d' >&2; exit 2 ;;
esac
