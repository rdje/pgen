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
# Deterministic: each self-test works on a throwaway tree under rust/target and removes it. About 30 s (29 s measured with twenty-four, 2026-11-19: the keyword-enumeration census's self-test is 8 s of it and the Knowledge Map's 1 s; 17 s with twenty-two, 13 s with nineteen, 7 s with fifteen).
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

built() { [ -x "$1" ]; }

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
  # built: what an instrument that needs a binary asks before it runs (CI-PARITY-GATE-ROT.129)
  if built /bin/sh; then good=$((good + 1)); echo "  PASS  a binary that is there reads as built"; else bad=$((bad + 1)); echo "  FAIL  a binary that is there reads as built"; fi
  if built rust/target/no_such_binary_for_this_arm; then bad=$((bad + 1)); echo "  FAIL  an absent binary reads as not built"; else good=$((good + 1)); echo "  PASS  an absent binary reads as not built"; fi
  echo "SV-CEREMONY-INSTRUMENTS-SELF-TEST: pass=$good fail=$bad"
  [ "$bad" = 0 ]
  exit $?
fi

breach=0
run() { # name tag floor command…
  local name=$1 tag=$2 floor=$3 out rc reason; shift 3
  # A self-test is no part of the commit that runs it. Git exports GIT_INDEX_FILE (and, from a linked worktree, GIT_DIR)
  # to a hook; two of these self-tests build scratch repositories and `git add` into them, and with the index exported as
  # an ABSOLUTE path those writes land in the caller's index. Measured 2026-11-19 on a copy of the index exported that
  # way: 6,319 entries became 1 (emission_delta.py) and 4 (sv_rekey_movers.py). A plain commit from the main worktree
  # exports `.git/index`, relative, which a scratch repository resolves inside itself: that is why no commit was hurt.
  # Each self-test therefore runs without the caller's Git variables (REPO-HYGIENE.3, PGEN-REPO-HYGIENE-0040).
  out=$(env -u GIT_INDEX_FILE -u GIT_DIR -u GIT_WORK_TREE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES -u GIT_PREFIX "$@" 2>&1); rc=$?
  if ! reason=$(judge "$name" "$tag" "$floor" "$rc" "$out"); then
    printf '%s\n' "$out" | tail -12 >&2
    echo "sv-ceremony-instruments: BREACH — $reason" >&2
    breach=1
  fi
}
# An instrument whose self-test needs a binary this checkout has not built is not run and is not a breach: the gate
# says which one it left out, here and in its last line. A check that cannot run says so (CI-PARITY-GATE-ROT.129).
unevaluated=""
run_if_built() { # binary name tag floor command…
  local need=$1; shift
  if ! built "$need"; then
    echo "sv-ceremony-instruments: NOT EVALUATED — $1: its self-test needs $need, which is not built in this checkout" >&2
    unevaluated="$unevaluated${unevaluated:+, }$1"
    return 0
  fi
  run "$@"
}
run sv_rekey_movers SV-REKEY-MOVERS-SELF-TEST 51 python3 scripts/sv_rekey_movers.py --self-test
run svpp_release_ceremony SVPP-RELEASE-CEREMONY-SELF-TEST 29 bash scripts/svpp_release_ceremony.sh --self-test
run svpp_ceremony_durations SVPP-CEREMONY-DURATIONS-SELF-TEST 14 python3 scripts/svpp_ceremony_durations.py --self-test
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
run svpp_malformed_directive_census SVPP-MALFORMED-DIRECTIVE-CENSUS-SELF-TEST 12 python3 docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/malformed_directive_census.py --self-test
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
run emission_chain EMISSION-CHAIN-SELF-TEST 61 bash scripts/emission_chain.sh --self-test
# Since REPO-HYGIENE.3 (2026-11-19): the parse-cost baseline's files are local, and Git holds one line per adoption. The
# emission chain asks that record whether the binding table moved, and the ratchet holds the tree and the local files
# to its last line. Its reader refuses a malformed line and never rewrites an earlier one; both are tested here.
run parse_cost_baseline_record PARSE-COST-BASELINE-RECORD-SELF-TEST 27 python3 scripts/parse_cost_baseline_record.py --self-test
# Since REPO-HYGIENE.3 item 6 (PGEN-REPO-HYGIENE-0040): a push is the last act of a release, and what it would publish is read
# at every push by scripts/inspect_unpublished_history.py (.githooks/pre-push). That tool decides whether a push goes out;
# the commit hook whose classifier it uses decides what a commit may add. Neither self-test had a gate: the hook's 85
# cases had been run by hand since 2026-11-18.
run generated_artifacts GENERATED-ARTIFACTS-SELF-TEST 135 python3 -B scripts/check_generated_artifacts.py --self-test
# Since PGEN-REPO-HYGIENE-0041: what a person keeps among the evidence bundles' data files is declared in one file
# (docs/tasks/artifacts/HAND_KEPT.tsv), which the commit hook above and the inventory of tracked files both read. The
# inventory's self-test had no gate either: nothing ran it between the day it was written (2026-11-19) and this line.
run tracked_inventory TRACKED-INVENTORY-SELF-TEST 99 python3 -B scripts/tracked_inventory.py --self-test
# Since PGEN-REPO-HYGIENE-0045: the ceremony's last step appends one line to the record of re-derivations of the
# certification table (check_grammar_certification.sh --restamp), and GRAMMAR-CERT-CURRENCY holds every commit to that
# record's last line. Its self-test had no gate, and one of its thirteen arms had gone red unseen: it asserted a
# breach that depends on the tree's history.
# Since CI-PARITY-GATE-ROT.129 its population arms bring their own stubs, and all twenty-three arms run in every checkout:
# the floor is their count.
run grammar_cert_currency GRAMMAR-CERT-CURRENCY-SELF-TEST 23 bash scripts/check_grammar_certification.sh --self-test
# Since PGEN-REPO-HYGIENE-0047: the ceremony's census of the preprocessor parser over the corpus writes its tables as local
# outputs, and its dispositions check must say NOT EVALUATED when one is not there. It did for one of the two and
# claimed the other half adjudicated; the self-test that would hold that had no gate.
run svpp_corpus_census SVPP-CORPUS-CENSUS-SELF-TEST 20 python3 -B docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/census.py --self-test
# Since PGEN-REPO-HYGIENE-0054 (slice (j) of REPO-HYGIENE.3): the SystemVerilog external-corpus conformance gate, which the
# family-status stage runs inside the push mirror (a ceremony step) and in the hosted CI. The last release chain's
# answer key is a local output: neither checkout has it, and the gate exited 2 there before it measured anything. Its
# self-test holds the three states of the key, the memo, the lanes' binding parameters, the verilog_2005 lane's file
# list (derived by the gate and handed to the runner), the seventeen paths it gives the adjudicator and the declared
# reading's counts, on stubs: no corpus is read. Each arm runs the gate's own body as a child. Two arms call the real
# runner for a refusal, built so that a broken refusal cannot write a canonical file (one did, 2026-11-19).
run sv_external_corpus_conformance_gate SV-EXTERNAL-CORPUS-CONFORMANCE-GATE-SELF-TEST 23 bash rust/scripts/sv_external_corpus_conformance_gate.sh --self-test
run inspect_unpublished_history INSPECT-UNPUBLISHED-HISTORY-SELF-TEST 29 python3 scripts/inspect_unpublished_history.py --self-test
# Since DOCTRINE-GAP-OWNERSHIP.26 (PGEN-DOCTRINE-GAP-OWNERSHIP-0303): the census of the keyword enumerations, a step of the
# ceremony's re-key (`kw_enum`, run with --write). Its self-test had no gate, and one of its seventeen arms read RED from
# 2026-09-07 to 2026-11-19: it removed two grammar branches by a pattern written when one rule held them, a second
# rule gained the same two, and twelve rows moved where the arm allowed six. The floor is 16: the seventeenth arm
# compares the canonical census with a fresh derivation, and a checkout without that local output does not run it.
# Since CI-PARITY-GATE-ROT.129: every arm of this self-test derives the grammar's raw AST with the frontend binary, and a
# checkout that has built nothing has none (the hosted runner; a fresh clone). There the instrument refused, and this
# gate read a breach: the hosted doctrine run of 2026-12-08 was red on it. It is NOT EVALUATED there, and said so.
run_if_built rust/target/debug/ast_pipeline lrm_keyword_enumeration LRM-KEYWORD-ENUMERATION-SELF-TEST 16 python3 stimuli/sv/lrm_keyword_enumeration_census.py --self-test
# Since REPO-HYGIENE.3 item 7 (PGEN-REPO-HYGIENE-0068): the Knowledge Map's check holds the core's provenance (the
# canonical file plus one recorded patch), the local views and the closed register of topics. Its arms are driven on a
# scratch repository: a view written where there is none, a stale view, an unregistered topic, a card with no topic,
# an unused register row, a core with an unrecorded change (two ways), a card over its line bound.
run knowledge_map KNOWLEDGE-MAP-SELF-TEST 11 bash knowledge-map/scripts/check_knowledge_map.sh --self-test
# Since CI-PARITY-GATE-ROT.129: the replay of the doctrines in a fresh clone, which the push hook runs on the commit it would
# publish. Nine arms on a scratch repository whose stand-in driver passes only where an untracked marker is absent.
run fresh_clone_doctrines FRESH-CLONE-DOCTRINES-SELF-TEST 9 bash scripts/replay_doctrines_fresh_clone.sh --self-test
# ...and the hook that runs the inspection is there, executable, and still calls it. A hook that is gone refuses nothing.
if [ ! -x .githooks/pre-push ] || ! grep -q 'python3 scripts/inspect_unpublished_history.py --base' .githooks/pre-push; then
  echo "sv-ceremony-instruments: BREACH — .githooks/pre-push is missing, not executable, or no longer runs scripts/inspect_unpublished_history.py" >&2
  breach=1
fi
# The same hook replays the doctrines in a fresh clone of the commit it would publish (CI-PARITY-GATE-ROT.129).
if ! grep -q 'bash scripts/replay_doctrines_fresh_clone.sh "$local_sha"' .githooks/pre-push 2>/dev/null; then
  echo "sv-ceremony-instruments: BREACH — .githooks/pre-push no longer runs scripts/replay_doctrines_fresh_clone.sh on the commit it would publish" >&2
  breach=1
fi
if ! out=$(python3 scripts/svpp_ceremony_durations.py --check-book 2>&1); then
  printf '%s\n' "$out" >&2
  breach=1
fi
[ "$breach" = 0 ] || exit 1
if [ -n "$unevaluated" ]; then
  echo "sv-ceremony-instruments: OK for what ran (the self-tests that ran are at or over their floors; NOT EVALUATED here, a binary not being built: $unevaluated; the pre-push inspection and the fresh-clone replay are wired; the book's durations block is empty in its page and renders)"
else
  echo "sv-ceremony-instruments: OK (twenty-five self-tests at or over their floors; the pre-push inspection and the fresh-clone replay are wired; the book's durations block is empty in its page and renders)"
fi
