#!/usr/bin/env bash
# scripts/check_sv_ceremony_instruments.sh
#
# SV-CEREMONY-INSTRUMENTS — the instruments a release ceremony trusts are run, by a gate, on every commit.
#
# THE FINDING (SV-CORPUS-GRAD.13c.2v.28, 2026-11-07): `sv_ceremony_binaries.sh --self-test` had no invoker in the 29 days since it landed (a check
# nothing invokes is indistinguishable from no check, the GATE-REACHABILITY argument), and the comparator that decides whether a
# re-key moved anything was a scratch clone with no test at all: 1.0.12's compared against the wrong release, and with no
# file named it printed `REKEY-MOVERS: IDENTICAL` and exited 0. A ceremony takes nine hours; an instrument that broke at the
# last commit is found at hour six.
#
# THE RULE: each instrument's self-test exits 0 AND prints its own `pass=N fail=0` with N at least its floor. Two conditions,
# because a test that crashed before its summary and a test whose arms were deleted are different failures. And the book's
# derived durations block equals the tracked table.
#
# CONTRACT (DOCTRINE_ENFORCEMENT.md §4): exit 0 = the doctrine holds; 1 = a breach (the instrument's own output on stderr).
# Deterministic: each self-test works on a throwaway tree under rust/target and removes it. About 7 s (measured with fifteen, 2026-11-17).
#
# USAGE:
#   bash scripts/check_sv_ceremony_instruments.sh              # the doctrine
#   bash scripts/check_sv_ceremony_instruments.sh --self-test  # prove the judge refuses each failure shape
set -u
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 2

# judge NAME TAG FLOOR RC OUTPUT → 0 when the instrument passed; prints the reason otherwise.
judge() {
  local name=$1 tag=$2 floor=$3 rc=$4 out=$5 line pass fail
  if [ "$rc" != 0 ]; then echo "$name: exit $rc"; return 1; fi
  line=$(printf '%s\n' "$out" | grep -E "^$tag: pass=[0-9]+ fail=[0-9]+\$" | tail -1)
  if [ -z "$line" ]; then echo "$name: no summary line \`$tag: pass=N fail=N\`"; return 1; fi
  pass=$(printf '%s' "$line" | sed -E 's/.*pass=([0-9]+).*/\1/'); fail=$(printf '%s' "$line" | sed -E 's/.*fail=([0-9]+).*/\1/')
  if [ "$fail" != 0 ]; then echo "$name: fail=$fail"; return 1; fi
  if [ "$pass" -lt "$floor" ]; then echo "$name: pass=$pass under its floor $floor, so arms were deleted"; return 1; fi
  return 0
}

if [ "${1:-}" = "--self-test" ]; then
  good=0 bad=0
  expect() { # title want(0|1) name tag floor rc out
    local title=$1 want=$2; shift 2
    judge "$@" >/dev/null; local got=$?
    if [ "$got" = "$want" ]; then good=$((good + 1)); echo "  PASS  $title"; else bad=$((bad + 1)); echo "  FAIL  $title: judged $got, wanted $want"; fi
  }
  expect "a clean summary holds" 0 x TAG 5 0 "TAG: pass=5 fail=0"
  expect "a non-zero exit is a breach, whatever it printed" 1 x TAG 5 1 "TAG: pass=5 fail=0"
  expect "exit 0 with no summary is a breach (a crash before it)" 1 x TAG 5 0 "something else"
  expect "a failed arm is a breach" 1 x TAG 5 0 "TAG: pass=4 fail=1"
  expect "fewer arms than the floor is a breach" 1 x TAG 5 0 "TAG: pass=4 fail=0"
  echo "SV-CEREMONY-INSTRUMENTS-SELF-TEST: pass=$good fail=$bad"
  [ "$bad" = 0 ]
  exit $?
fi

breach=0
run() { # name tag floor command…
  local name=$1 tag=$2 floor=$3 out rc reason; shift 3
  out=$("$@" 2>&1); rc=$?
  if ! reason=$(judge "$name" "$tag" "$floor" "$rc" "$out"); then
    printf '%s\n' "$out" | tail -12 >&2
    echo "sv-ceremony-instruments: BREACH — $reason" >&2
    breach=1
  fi
}
run sv_rekey_movers SV-REKEY-MOVERS-SELF-TEST 51 python3 scripts/sv_rekey_movers.py --self-test
run svpp_release_ceremony SVPP-RELEASE-CEREMONY-SELF-TEST 29 bash scripts/svpp_release_ceremony.sh --self-test
run svpp_ceremony_durations SVPP-CEREMONY-DURATIONS-SELF-TEST 12 python3 scripts/svpp_ceremony_durations.py --self-test
run sv_ceremony_binaries SV-CEREMONY-BINARIES-SELF-TEST 9 bash scripts/sv_ceremony_binaries.sh --self-test
run svpp_tree_switch_movers TREE-SWITCH-MOVERS-SELF-TEST 15 python3 scripts/svpp_tree_switch_movers.py --self-test
# Since SV-CORPUS-GRAD.13c.2v.40: the round trip decides, at every release since 1.0.17, whether the tree holds its file. It ran
# in that release's ceremony with a self-test no gate ran.
run svpp_round_trip SVPP-ROUND-TRIP-SELF-TEST 27 python3 docs/tasks/artifacts/sv_corpus_grad/svpp_round_trip/roundtrip.py --self-test
# Since SV-CORPUS-GRAD.13c.2v.43: the generation stress stops a release on a refused sample or a dead branch, and what it
# calls dead is a definition (an ordered rule's fallback is not). It had no test: its first definition stopped on one pick
# in 48,000 samples, and a second, on counts alone, spared four branches picked up to 2,480 times.
run closed_loop_stress CLOSED-LOOP-STRESS-SELF-TEST 21 python3 docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/closed_loop_stress.py --self-test
# Since SV-CORPUS-GRAD.13c.2v.44: the release run steers generation under each profile, and counts the directive words the bank
# holds in a malformed directive (no generated sample holds one). Both steps are new; their judges are tested here before
# their first release.
run svpp_target_drive SVPP-TARGET-DRIVE-SELF-TEST 11 python3 docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/target_drive.py --self-test
run svpp_malformed_directive_census SVPP-MALFORMED-DIRECTIVE-CENSUS-SELF-TEST 11 python3 docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/malformed_directive_census.py --self-test
# Since SV-CORPUS-GRAD.13c.2v.52 (svpp 1.0.21): the two tools a stopped chain is read with. One finds the generated sample that
# makes a joined file a refused text; the other says whether the text the service writes for a moved lane row moved. A
# diagnosis made with a tool that broke at the last commit costs the hours the chain had run before it stopped.
run joined_sample_refusal JOINED-SAMPLE-REFUSAL-SELF-TEST 5 python3 docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/joined_sample_refusal.py --self-test
run sv_rekey_mover_text REKEY-MOVER-TEXT-SELF-TEST 8 python3 scripts/sv_rekey_mover_text.py --self-test
# Since SV-CORPUS-GRAD.13c.2v.57: the svpp book gate, a step of the ceremony's final phase, fails on a backtick a page prints
# outside code. Its judge reads HTML; a judge that stopped seeing <code> would pass every page.
run book_stray_backticks BOOK-STRAY-BACKTICKS-SELF-TEST 8 python3 scripts/book_stray_backticks.py --self-test
# Since SV-CORPUS-GRAD.13c.2v.54: the comparison of the service's text over the corpus writes the table of declared movers a
# chain is run with. Its classifier and its prediction are tested here; release 1.0.21's third run stopped for want of the second.
run sv_corpus_text_same SV-CORPUS-TEXT-SAME-SELF-TEST 23 python3 scripts/sv_corpus_text_same.py --self-test
# Since ENGINE-UNIVERSAL-SERVICES.127: an engine emission change runs this same ceremony, through a launcher, after an
# instrument has said what the change did to every generated artifact. The first such chain (PGEN-ENGINE-UNIVERSAL-SERVICES-0213)
# ran from scratch scripts whose checks stopped nothing, with an emission check whose control was a separate act by hand.
run emission_delta EMISSION-DELTA-SELF-TEST 34 python3 -I scripts/emission_delta.py --self-test
run emission_chain EMISSION-CHAIN-SELF-TEST 59 bash scripts/emission_chain.sh --self-test
# Since REPO-HYGIENE.3 (2026-11-19): the parse-cost baseline's files are local, and Git holds one line per adoption. The
# emission chain asks that record whether the binding table moved, and the ratchet holds the tree and the local files
# to its last line. Its reader refuses a malformed line and never rewrites an earlier one; both are tested here.
run parse_cost_baseline_record PARSE-COST-BASELINE-RECORD-SELF-TEST 27 python3 scripts/parse_cost_baseline_record.py --self-test
if ! out=$(python3 scripts/svpp_ceremony_durations.py --check-book 2>&1); then
  printf '%s\n' "$out" >&2
  breach=1
fi
[ "$breach" = 0 ] || exit 1
echo "sv-ceremony-instruments: OK (sixteen self-tests at or over their floors; the book's durations block equals the table)"
