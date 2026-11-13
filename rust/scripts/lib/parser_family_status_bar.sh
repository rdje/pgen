# parser_family_status_bar.sh — the ONE shared home of the family-status DONE-BAR logic
# (task-tree leaf `DONE-BAR.2a`; sourced by the three *_parser_family_status_gate.sh scripts).
#
# WHY THIS FILE EXISTS. The `Done` bar is three legs (docs/tasks/DONE-BAR.md):
#   leg 1  stimuli-generator proof, zero residual actionable-target debt;
#   leg 2  every covering gate green NOW and actually invoked;
#   leg 3  an officially-recognized external corpus, PASSING — a TRIAGE gate is not a conformance
#          gate, a characterization is not a pass, and the ABSENCE of a corpus is an UNMET leg.
# Until `DONE-BAR.2a`, the family-status gates implemented the OLD bar: their computable vocabulary
# was Done / Mostly Done / In Progress / Not Started, they carried no leg-3 criterion at all, and an
# honest demotion to `Provisional` therefore turned them RED (measured:
# docs/tasks/artifacts/done_bar/run_demotion_impact_probe.sh). This library adds what they lacked:
#   - `family_done_bar_leg3`         — evaluate leg 3 for a family from the DONE-BAR register;
#   - `family_apply_done_bar_status` — cap the legacy ladder: `Done` is unreachable while leg 3 is
#                                      unmet; the computed answer is then the QUALIFIED Provisional
#                                      tier (`Provisional (ceiling)` / `Provisional (corpus pending)`);
#   - `markdown_table_status_for_row` — the live-tracker row reader, previously copy-pasted
#                                      byte-identically into all three gates (the `.10` duplication
#                                      lesson): this file is now its single home.
# Later leaves added two more consumer-facing leg-2 criteria through the same single home:
#   - `family_open_ledger_entries`      — `.5b`: zero OPEN released-parser bug-ledger entries;
#   - `family_reachable_silent_success` — `.5e`: no REACHABLE silent-success path (the binding half
#                                        of `.5c`'s gate, which until then bound no tier at all).
#
# QUALIFIER RULE (never defaulted — DONE-BAR: "the comfortable label is the one that closes the
# row"): derived from the register's `language_owner`, exactly as `DONE-BAR.1`'s audit derives it:
#   pgen              => `(ceiling)`        — leg 3 unreachable BY CONSTRUCTION; a FINISHED row;
#   external-standard => `(corpus pending)` — a recognized corpus exists; wiring it is outstanding;
#   unadjudicated     => REFUSE (exit 2)    — a status gate may not guess; DONE-BAR.3 owes the ruling.
#
# REFUSAL POLARITY (exit 2, matching scripts/audit_done_bar.sh): an input this library cannot judge
# honestly — a missing register, an unregistered family, an unadjudicated owner, or a declared
# leg3_surface that contradicts the register (a triage gate, a script reading no declared corpus
# root) — REFUSES rather than scoring the comfortable answer. A skip is never a pass.
#
# TESTABILITY SEAMS (probe driver: docs/tasks/artifacts/done_bar/run_family_status_bar_probes.sh):
#   PGEN_FAMILY_STATUS_DONE_BAR_REGISTER  — override the register path (default: the tracked one);
#   PGEN_FAMILY_STATUS_SCRIPTS_DIR        — override the gate-scripts dir for the external-backed test;
#   PGEN_FAMILY_STATUS_REACHABILITY_JSON  — supply a reachability JSON instead of running the
#                                           instrument (scripts/check_gate_reachability.sh --json).

PGEN_FAMILY_STATUS_BAR_LIB_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"

# claimed_status_for_family FAMILY
#
# LIVE-MEANS-LIVE.1a — the hand-authored family-status CLAIM, read from the DONE-BAR register.
#
# ⭐ THIS IS ONE ARM OF A TWO-ARM CHECK. The calling gate COMPUTES the family's true status from
# proof surfaces; this returns what PGEN CLAIMS; the gate fails when they differ. That check is
# only meaningful while the two arms are INDEPENDENTLY PRODUCED — so `claimed_status` is
# hand-authored and must never be generated from a gate. Generating it would make the comparison
# pass by construction and it could never fail again: the vacuous-floor failure
# LANG-CAPABILITY-AUDIT.10.9 had to repair, and the shape .10.6 part 2 refused to ship.
#
# It replaces `markdown_table_status_for_row`, which scraped the third pipe-cell of a Markdown
# row out of LIVE_ACHIEVEMENT_STATUS.md. That file had grown to 1 547 057 B of which 94.7 % was a
# dated changelog (LIVE-MEANS-LIVE), and a free-form prose surface with no schema is what let that
# happen. A registered field cannot accumulate 856 tracker notes.
#
# REFUSAL POLARITY, unchanged from the reader it replaces: an absent register, an absent family,
# or an absent/empty `claimed_status` EXITS rather than returning a comfortable empty string — an
# unreadable claim must block the gate, never silently compare equal to nothing.
claimed_status_for_family() {
    local family="$1"
    local register
    register="$(done_bar_register_path)"
    if [[ ! -f "$register" ]]; then
        echo "error: DONE-BAR register '$register' is missing; the family-status claim cannot be read" >&2
        exit 1
    fi

    local status
    status="$(
        python3 - "$register" "$family" <<'PY'
import json, sys

register_path, family = sys.argv[1], sys.argv[2]
try:
    families = json.load(open(register_path))["families"]
except Exception as exc:                       # malformed register => refuse, never default
    sys.exit("error: DONE-BAR register '%s' is unreadable: %s" % (register_path, exc))

entry = families.get(family)
if entry is None:
    sys.exit(
        "error: family '%s' has no entry in '%s'. A family whose status nothing claims must "
        "BLOCK the gate, not score well by absence." % (family, register_path))

claimed = entry.get("claimed_status")
if not isinstance(claimed, str) or not claimed.strip():
    sys.exit(
        "error: family '%s' has no 'claimed_status' in '%s'. This field is the hand-authored arm "
        "of the status check and is never defaulted." % (family, register_path))
print(claimed.strip())
PY
    )" || exit 1

    printf '%s\n' "$status"
}

done_bar_register_path() {
    printf '%s\n' "${PGEN_FAMILY_STATUS_DONE_BAR_REGISTER:-$PGEN_FAMILY_STATUS_BAR_LIB_ROOT/rust/test_data/grammar_quality/done_bar_family_register_v0.json}"
}

# family_done_bar_leg3 FAMILY STATE_DIR
#
# Evaluates leg 3 of the DONE-BAR bar for FAMILY. STATE_DIR is the calling gate's state dir, used
# only to hold a fresh reachability derivation when a leg3_surface is declared and no seam supplies
# one. Sets four globals (a bash function cannot return a struct; callers snapshot them immediately,
# before any second family is evaluated):
#   DONE_BAR_LEG3_MET                 true|false — leg 3 asserted as a pass by a valid surface;
#   DONE_BAR_PROVISIONAL_QUALIFIER    "(ceiling)" | "(corpus pending)";
#   DONE_BAR_LEG3_SURFACE_GATE        the declared conformance gate, or "<none>";
#   DONE_BAR_LEG3_DETAIL              one human-readable line naming what is (un)met and why.
#
# A DECLARED surface (`leg3_surface: {gate, summary_json, pass_query}` in the register) must satisfy
# all three of leg 3's tests — the ones DONE-BAR.1 measured every current corpus-named gate failing:
#   (a) CONFORMANCE, not triage — a `*triage*` gate name REFUSES (register error, not an unmet leg);
#   (b) EXTERNAL-BACKED — the gate's script must reference one of the family's declared
#       corpus_roots, else the register contradicts itself and the call REFUSES;
#   (c) ACTUALLY INVOKED — the gate must be `reachable` per scripts/check_gate_reachability.sh;
#       an orphan surface leaves leg 3 UNMET (a gate nothing invokes is indistinguishable from a
#       gate that does not exist);
# and its artifact must satisfy the declared `pass_query` — only then is DONE_BAR_LEG3_MET=true.
family_done_bar_leg3() {
    local family="$1"
    local state_dir="$2"
    local register scripts_dir
    register="$(done_bar_register_path)"
    scripts_dir="${PGEN_FAMILY_STATUS_SCRIPTS_DIR:-$PGEN_FAMILY_STATUS_BAR_LIB_ROOT/rust/scripts}"

    DONE_BAR_LEG3_MET=false
    DONE_BAR_PROVISIONAL_QUALIFIER=""
    DONE_BAR_LEG3_SURFACE_GATE="<none>"
    DONE_BAR_LEG3_DETAIL=""

    if [[ ! -s "$register" ]]; then
        echo "error: done-bar register '$register' is missing or empty; leg 3 cannot be judged (DONE-BAR.2a)" >&2
        exit 2
    fi
    if [[ "$(jq -r --arg f "$family" '.families | has($f)' "$register")" != "true" ]]; then
        echo "error: family '$family' is absent from the done-bar register '$register'." >&2
        echo "       An unregistered family REFUSES rather than being scored (DONE-BAR.1's polarity: a" >&2
        echo "       skip would let a new row score well by being invisible)." >&2
        exit 2
    fi

    local owner standard
    owner="$(jq -r --arg f "$family" '.families[$f].language_owner // ""' "$register")"
    standard="$(jq -r --arg f "$family" '.families[$f].standard // ""' "$register")"
    case "$owner" in
        pgen)
            DONE_BAR_PROVISIONAL_QUALIFIER="(ceiling)"
            ;;
        external-standard)
            DONE_BAR_PROVISIONAL_QUALIFIER="(corpus pending)"
            ;;
        unadjudicated)
            echo "error: family '$family' language ownership is UNADJUDICATED in the done-bar register;" >&2
            echo "       a status gate may not guess the Provisional qualifier ('the comfortable label is" >&2
            echo "       the one that closes the row'). DONE-BAR.3 owes the ruling." >&2
            exit 2
            ;;
        *)
            echo "error: family '$family' has unknown language_owner '$owner' in the done-bar register '$register'" >&2
            exit 2
            ;;
    esac

    local surface
    surface="$(jq -c --arg f "$family" '.families[$f].leg3_surface // null' "$register")"
    if [[ "$surface" == "null" ]]; then
        if [[ "$owner" == "pgen" ]]; then
            DONE_BAR_LEG3_DETAIL="leg 3 is unreachable BY CONSTRUCTION: the language is PGEN's own, so no third-party corpus exists or ever will; Provisional (ceiling) is this family's FINISHED ceiling"
        else
            DONE_BAR_LEG3_DETAIL="no external-corpus conformance surface is declared (register leg3_surface=null) although the language is externally standardized (${standard}); wiring one is DONE-BAR.3's work, and absence is an UNMET leg, never an inapplicable one"
        fi
        return 0
    fi

    local gate summary_json pass_query
    gate="$(jq -r '.gate // ""' <<<"$surface")"
    summary_json="$(jq -r '.summary_json // ""' <<<"$surface")"
    pass_query="$(jq -r '.pass_query // ""' <<<"$surface")"
    if [[ -z "$gate" || -z "$summary_json" || -z "$pass_query" ]]; then
        echo "error: family '$family' leg3_surface is malformed — it must declare gate + summary_json + pass_query (see the register's policy.leg3_surface)" >&2
        exit 2
    fi
    if [[ "$gate" == *triage* ]]; then
        echo "error: family '$family' leg3_surface names '$gate' — a TRIAGE gate is not a conformance" >&2
        echo "       gate (DONE-BAR leg 3; the vhdl 0.058% lesson). Refusing the register entry." >&2
        exit 2
    fi
    DONE_BAR_LEG3_SURFACE_GATE="$gate"

    local gate_script="$scripts_dir/${gate}.sh"
    if [[ ! -f "$gate_script" ]]; then
        echo "error: family '$family' leg3_surface gate script '$gate_script' does not exist; the register names a surface the repository does not ship" >&2
        exit 2
    fi
    local root external_backed=false
    while IFS= read -r root; do
        [[ -n "$root" ]] || continue
        if grep -q -- "$root" "$gate_script"; then
            external_backed=true
            break
        fi
    done < <(jq -r --arg f "$family" '.families[$f].corpus_roots[]?' "$register")
    if [[ "$external_backed" != true ]]; then
        echo "error: family '$family' leg3_surface gate '$gate' references NONE of the family's declared" >&2
        echo "       corpus_roots — not external-backed. A gate that merely has 'corpus' in its name" >&2
        echo "       while reading a repo-authored fixture is the exact DONE-BAR.1-measured trap." >&2
        echo "       Refusing the register entry." >&2
        exit 2
    fi

    local reach_json="${PGEN_FAMILY_STATUS_REACHABILITY_JSON:-}"
    if [[ -z "$reach_json" ]]; then
        reach_json="$state_dir/gate_reachability.json"
        if ! bash "$PGEN_FAMILY_STATUS_BAR_LIB_ROOT/scripts/check_gate_reachability.sh" --json "$reach_json" >"$state_dir/gate_reachability.log" 2>&1; then
            echo "error: scripts/check_gate_reachability.sh failed, so the leg-3 'actually invoked' test" >&2
            echo "       cannot be judged (log: $state_dir/gate_reachability.log). A test that cannot run" >&2
            echo "       must say so, not return green." >&2
            exit 2
        fi
    fi
    local reach_status
    reach_status="$(jq -r --arg g "$gate" '[.rows[] | select(.target == $g)][0].status // "absent-from-universe"' "$reach_json")"
    if [[ "$reach_status" != "reachable" ]]; then
        DONE_BAR_LEG3_DETAIL="declared conformance surface '$gate' is not invoked by anything that runs (reachability: ${reach_status}); a gate nothing invokes is indistinguishable from a gate that does not exist"
        return 0
    fi

    local summary_path="$PGEN_FAMILY_STATUS_BAR_LIB_ROOT/$summary_json"
    if [[ ! -s "$summary_path" ]]; then
        DONE_BAR_LEG3_DETAIL="declared conformance surface '$gate' has no artifact at ${summary_json}; leg 3 is UNPROVEN here, and unproven does not satisfy the bar"
        return 0
    fi
    if jq -e "$pass_query" "$summary_path" >/dev/null 2>&1; then
        DONE_BAR_LEG3_MET=true
        DONE_BAR_LEG3_DETAIL="external-corpus conformance surface '$gate' asserts a pass (${summary_json}), is external-backed, and is actually invoked"
    else
        DONE_BAR_LEG3_DETAIL="declared conformance surface '$gate' has an artifact at ${summary_json} that does NOT satisfy its declared pass assertion; leg 3 is UNMET"
    fi
    return 0
}

# family_open_ledger_entries FAMILY
#
# The `.5b` consumer-facing criterion: how many OPEN released-parser bug-ledger entries name
# FAMILY? A known defect a downstream reported, still open, means the family's proof surface
# missed something a consumer hit — leg 2 of the DONE-BAR bar cannot read green over it. Sets:
#   DONE_BAR_LEDGER_OPEN_COUNT   integer;
#   DONE_BAR_LEDGER_OPEN_IDS     comma-separated ledger ids, or "-" when none;
#   DONE_BAR_LEDGER_ROWS         total ledger rows attributed to FAMILY (context).
#
# The state vocabulary is DERIVED from the ledger's own "State Meanings" section (a state added
# there tomorrow is picked up rather than silently falling through); `Released` / `Rejected` are
# the closed states, exactly as the DONE-BAR.1 census (run_ledger_open_census.sh) established.
# REFUSES (exit 2) when the ledger or its State Meanings section cannot be read — a classification
# against a guessed vocabulary would be this script's opinion, not the ledger's.
#
# Seam: PGEN_FAMILY_STATUS_LEDGER overrides the ledger path (probe driver).
family_open_ledger_entries() {
    local family="$1"
    local ledger="${PGEN_FAMILY_STATUS_LEDGER:-$PGEN_FAMILY_STATUS_BAR_LIB_ROOT/docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md}"

    DONE_BAR_LEDGER_OPEN_COUNT=""
    DONE_BAR_LEDGER_OPEN_IDS=""
    DONE_BAR_LEDGER_ROWS=""

    if [[ ! -s "$ledger" ]]; then
        echo "error: released-parser bug ledger '$ledger' is missing or empty; the open-entries criterion cannot be judged (DONE-BAR.5b)" >&2
        exit 2
    fi
    local derived
    if ! derived="$(python3 - "$ledger" "$family" <<'PY'
import re, sys

path, family = sys.argv[1], sys.argv[2]
text = open(path, encoding="utf-8").read()

if "## State Meanings" not in text:
    print("REFUSE|the ledger has no '## State Meanings' section, so the state vocabulary cannot be derived")
    raise SystemExit(0)
sec = text.split("## State Meanings", 1)[1].split("## ", 1)[0]
states = re.findall(r"^- `([^`]+)`", sec, re.MULTILINE)
if not states:
    print("REFUSE|the ledger's State Meanings section yielded ZERO states — an empty vocabulary classifies nothing")
    raise SystemExit(0)
CLOSED = {"Released", "Rejected"}

rows = 0
open_ids = []
for line in text.splitlines():
    if not line.startswith("| `"):
        continue
    cells = [c.strip().strip("`") for c in line.split("|")]
    if len(cells) < 9:
        continue
    state = next((c for c in cells if c in states), None)
    if state is None:
        continue
    # DONE-BAR.5j (svpp 1.0.19, 2026-11-13): the row's family is the FIRST CODE SPAN of its family cell. Through that
    # release this read the text before the first `/`, so a cell that names a component of the family between the
    # name and the slash (`fam` expansion stage / every profile) belonged to no family: of 300 rows two read that way,
    # and one of them, SVPP-0038, was OPEN while this criterion counted zero for its family. A cell that opens with
    # no code span keeps the old reading.
    raw_family = line.split("|")[2].strip()
    span = re.match(r"`([^`]+)`", raw_family)
    row_family = span.group(1) if span else cells[2].split("/")[0].strip().strip("`")
    if row_family != family:
        continue
    rows += 1
    if state not in CLOSED:
        open_ids.append(cells[1])

print(f"OK|{rows}|{len(open_ids)}|{','.join(open_ids) or '-'}")
PY
    )"; then
        echo "error: the ledger open-entries derivation failed for family '$family' (DONE-BAR.5b)" >&2
        exit 2
    fi
    if [[ "$derived" == REFUSE\|* ]]; then
        echo "error: ${derived#REFUSE|} ('$ledger', DONE-BAR.5b). A criterion that cannot see must refuse, not return green." >&2
        exit 2
    fi
    DONE_BAR_LEDGER_ROWS="$(cut -d'|' -f2 <<<"$derived")"
    DONE_BAR_LEDGER_OPEN_COUNT="$(cut -d'|' -f3 <<<"$derived")"
    DONE_BAR_LEDGER_OPEN_IDS="$(cut -d'|' -f4 <<<"$derived")"
    if [[ ! "$DONE_BAR_LEDGER_OPEN_COUNT" =~ ^[0-9]+$ ]]; then
        echo "error: ledger open-entries derivation returned a non-numeric count '$DONE_BAR_LEDGER_OPEN_COUNT' (DONE-BAR.5b)" >&2
        exit 2
    fi
    return 0
}

# family_reachable_silent_success FAMILY STATE_DIR
#
# The `.5e` criterion — the BINDING half of `.5c`. A SILENT SUCCESS is a parse that returns Ok with
# ZERO diagnostics while handing the consumer a PLACEHOLDER node, so every "did it parse?" criterion
# in this file is green on it BY CONSTRUCTION. `.5c` shipped the instrument
# (rust/scripts/silent_success_sentinel_gate.sh) and hung it off sota_exit_gate, but MEASURED
# 2026-07-29 nothing read its verdict into a family's tier: all three status gates plus this library
# contained 0 references to it, and its only consumers repo-wide were a make target and one aggregate
# prerequisite edge. A sentinel becoming reachable in vhdl would therefore fail the aggregate while
# leaving the vhdl row's every criterion green. Sets:
#   DONE_BAR_SENTINEL_SAMPLES             samples swept for FAMILY;
#   DONE_BAR_SENTINEL_REACHED_SAMPLES     swept samples that REACHED at least one sentinel;
#   DONE_BAR_SENTINEL_REACHED_TOTAL       sentinels reached across those samples;
#   DONE_BAR_SENTINEL_CODEGEN_VIOLATIONS  codegen placeholders present in generated/<FAMILY>_parser.rs;
#   DONE_BAR_SENTINEL_DETAIL              one human-readable line, carrying the honest bound.
# The caller's criterion is met iff REACHED_SAMPLES == 0 AND CODEGEN_VIOLATIONS == 0.
#
# ⭐ IT PRODUCES ITS OWN EVIDENCE rather than consuming an ambient artifact — the same shape
# family_done_bar_leg3 uses for check_gate_reachability.sh. CI-PARITY-GATE-ROT.7 measured the
# alternative: a consumer pointed at a sub-gate's STANDALONE default state dir consumed a
# three-day-old summary as CURRENT proof. No EXISTING_*_STATE_DIR seam is offered, so that hand-off
# cannot be built by accident (FLOW-INTEGRITY invariant 5).
#
# ⭐ The run is cached PER PROCESS (a shell global), because this gate computes two families and the
# sweep costs ~40 s — but NEVER per directory: a cache keyed on "the artifact is already there" is
# exactly how stale evidence gets reused.
#
# REFUSAL POLARITY (exit 2): the gate REFUSING or MISCALIBRATING, an unreadable artifact, FAMILY
# absent from the swept roster, a family row the sweep could not measure, or a family swept with ZERO
# samples. ⛔ A family silently dropped from the contract roster must NEVER read as "0 sentinels
# reached". The gate's own exit 1 (a sentinel WAS reached somewhere) is NOT a refusal: the artifact is
# valid and its per-family rows are precisely what this criterion needs.
#
# Seam: PGEN_FAMILY_STATUS_SENTINEL_SUMMARY_JSON supplies an artifact instead of running the gate.
DONE_BAR_SENTINEL_CACHED_JSON=""

family_reachable_silent_success() {
    local family="$1"
    local state_dir="$2"
    local summary_json="${PGEN_FAMILY_STATUS_SENTINEL_SUMMARY_JSON:-}"

    DONE_BAR_SENTINEL_SAMPLES=""
    DONE_BAR_SENTINEL_REACHED_SAMPLES=""
    DONE_BAR_SENTINEL_REACHED_TOTAL=""
    DONE_BAR_SENTINEL_CODEGEN_VIOLATIONS=""
    DONE_BAR_SENTINEL_DETAIL=""

    if [[ -z "$summary_json" ]]; then
        if [[ -n "$DONE_BAR_SENTINEL_CACHED_JSON" ]]; then
            summary_json="$DONE_BAR_SENTINEL_CACHED_JSON"
        else
            local gate_state="$state_dir/silent_success_sentinel_gate"
            local gate_log="$state_dir/silent_success_sentinel_gate.log"
            rm -rf "$gate_state"
            mkdir -p "$gate_state"
            local rc=0
            env PGEN_SILENT_SUCCESS_STATE_DIR="$gate_state" \
                bash "$PGEN_FAMILY_STATUS_BAR_LIB_ROOT/rust/scripts/silent_success_sentinel_gate.sh" \
                >"$gate_log" 2>&1 || rc=$?
            # 0 = every arm clean; 1 = a sentinel was REACHED somewhere (a real verdict this
            # criterion reads PER FAMILY). Anything else is REFUSE/MISCALIBRATED — unjudgeable.
            if (( rc != 0 && rc != 1 )); then
                echo "error: silent_success_sentinel_gate exited $rc (REFUSE/MISCALIBRATED), so the" >&2
                echo "       no_reachable_silent_success criterion cannot be judged (log: $gate_log)." >&2
                echo "       A check that cannot run must SAY SO, not return green (DONE-BAR.5e)." >&2
                exit 2
            fi
            summary_json="$gate_state/summary.json"
            DONE_BAR_SENTINEL_CACHED_JSON="$summary_json"
        fi
    fi

    if [[ ! -s "$summary_json" ]]; then
        echo "error: silent-success sentinel artifact '$summary_json' is missing or empty; the" >&2
        echo "       no_reachable_silent_success criterion cannot be judged (DONE-BAR.5e)" >&2
        exit 2
    fi

    local derived
    if ! derived="$(jq -r --arg f "$family" '
        if (.report | type) != "object" then
          "REFUSE|the artifact carries no sweep report (status=\(.status // "<unknown>")) — a refusal or miscalibration summary cannot answer a per-family question"
        else
          [.report.families[]? | select(.grammar == $f)] as $rows
          | if ($rows | length) == 0 then
              "REFUSE|family \($f) is ABSENT from the silent-success contract roster, so no verdict exists for it; a missing family must never read as 0 sentinels reached"
            elif (($rows[0].status // "") != "OK") then
              "REFUSE|the sweep could not measure family \($f) (row status=\($rows[0].status // "<none>"))"
            elif (($rows[0].samples // 0) < 1) then
              "REFUSE|family \($f) was swept with ZERO samples; a green zero over an empty sweep is never a pass"
            else
              ([.report.static.codegen_placeholder_violations // {} | to_entries[] | .value | to_entries[] | select(.key == ($f + "_parser.rs")) | .value] | add // 0) as $cg
              | "OK|\($rows[0].samples)|\($rows[0].sentinel_samples // 0)|\([$rows[0].sentinel_totals // {} | to_entries[] | .value] | add // 0)|\($cg)"
            end
        end' "$summary_json")"; then
        echo "error: could not read the silent-success sentinel artifact '$summary_json' (DONE-BAR.5e)" >&2
        exit 2
    fi
    if [[ -z "$derived" ]]; then
        echo "error: the silent-success derivation yielded nothing for family '$family'" >&2
        echo "       ('$summary_json', DONE-BAR.5e). A criterion that cannot see must refuse." >&2
        exit 2
    fi
    if [[ "$derived" == REFUSE\|* ]]; then
        echo "error: ${derived#REFUSE|} ('$summary_json', DONE-BAR.5e)." >&2
        echo "       A criterion that cannot see must refuse, not return green." >&2
        exit 2
    fi

    DONE_BAR_SENTINEL_SAMPLES="$(cut -d'|' -f2 <<<"$derived")"
    DONE_BAR_SENTINEL_REACHED_SAMPLES="$(cut -d'|' -f3 <<<"$derived")"
    DONE_BAR_SENTINEL_REACHED_TOTAL="$(cut -d'|' -f4 <<<"$derived")"
    DONE_BAR_SENTINEL_CODEGEN_VIOLATIONS="$(cut -d'|' -f5 <<<"$derived")"
    local n
    for n in "$DONE_BAR_SENTINEL_SAMPLES" "$DONE_BAR_SENTINEL_REACHED_SAMPLES" \
             "$DONE_BAR_SENTINEL_REACHED_TOTAL" "$DONE_BAR_SENTINEL_CODEGEN_VIOLATIONS"; do
        if [[ ! "$n" =~ ^[0-9]+$ ]]; then
            echo "error: the silent-success derivation returned a non-numeric field '$n' (DONE-BAR.5e)" >&2
            exit 2
        fi
    done

    if [[ "$DONE_BAR_SENTINEL_REACHED_SAMPLES" == "0" && "$DONE_BAR_SENTINEL_CODEGEN_VIOLATIONS" == "0" ]]; then
        DONE_BAR_SENTINEL_DETAIL="no sentinel was reached by the ${DONE_BAR_SENTINEL_SAMPLES} validated stimuli samples swept for this family, and generated/${family}_parser.rs carries no codegen placeholder — honest bound: this proves NOT REACHED at the contract's pinned seed, NOT unreachability (reachability is entry-relative)"
    else
        DONE_BAR_SENTINEL_DETAIL="a silent-success path is REACHABLE on this family's own proof surface: ${DONE_BAR_SENTINEL_REACHED_SAMPLES} of ${DONE_BAR_SENTINEL_SAMPLES} swept samples were handed ${DONE_BAR_SENTINEL_REACHED_TOTAL} placeholder sentinel(s) INSIDE A SUCCESSFUL PARSE, and generated/${family}_parser.rs carries ${DONE_BAR_SENTINEL_CODEGEN_VIOLATIONS} codegen placeholder(s) — every 'did it parse?' criterion here is green on exactly this defect"
    fi
    return 0
}

# family_apply_done_bar_status LEGACY_STATUS
#
# The DONE-BAR cap over the legacy ladder: echoes the final computed status. `Done` is unreachable
# while leg 3 is unmet — the computed answer is then the QUALIFIED Provisional tier. Statuses below
# `Done` pass through unchanged (`Provisional` asserts legs 1-2 hold, which is exactly what the
# legacy ladder's own criteria establish before it would say `Done`).
#
# Call `family_done_bar_leg3` for the SAME family first — this reads its globals.
family_apply_done_bar_status() {
    local legacy="$1"
    if [[ -z "$DONE_BAR_PROVISIONAL_QUALIFIER" ]]; then
        echo "error: family_apply_done_bar_status called before family_done_bar_leg3 (no qualifier derived)" >&2
        exit 2
    fi
    if [[ "$legacy" == "Done" && "$DONE_BAR_LEG3_MET" != true ]]; then
        printf 'Provisional %s\n' "$DONE_BAR_PROVISIONAL_QUALIFIER"
    else
        printf '%s\n' "$legacy"
    fi
}
