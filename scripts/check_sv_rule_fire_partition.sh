#!/usr/bin/env bash
# SV-RULE-FIRE-PARTITION (SV-CORPUS-GRAD.13c.2u) — the rules that never fired on the SV corpus are
# CLASSIFIED, and the classification is CONSUMED.
#
# ⛔⛔ WHY THIS DOCTRINE EXISTS. `stimuli/sv/characterization/rule_coverage_sv_2017.tsv` has recorded,
# per grammar rule, how many accepted corpus files ever caused it to fire — and NOTHING read it.
# `.13c.2u` opened on its headline, *"104 grammar rules have NEVER fired on 16 336 real files"*, as
# the highest-yield rejects-valid hunt on the board. Measured, that headline was wrong twice over:
# the 104 was stale (137 today — the grammar gained 135 rules), and a large part of the list cannot
# fire for a reason that is not a defect at all, because PGEN's own left-recursion eliminator AUTHORS
# rules (`X_lr_*`) and REPLACES the body of the rule it eliminates. `casting_type` is listed as never
# fired, yet on a file that ACCEPTS through `8'(1)` its nineteen `casting_type_lr_*` replacements
# fire and `casting_type` itself never appears.
# ⇒ **a tracked number nobody consumes is indistinguishable from a number nobody computed**
# (`CI-PARITY-GATE-ROT.2`'s thesis) — and worse here, an unclassified one reads as a defect surface
# and sends a reader hunting phantoms. This gate makes the number classified AND read.
#
# WHAT IT BINDS (tier 1, seconds — it reads tracked artifacts, it does not re-parse the corpus):
#   1. the tracked partition artifact is CONSISTENT with the tracked coverage artifact it derives
#      from — same gap population, same profile. A stale partition is refused, not reported.
#   2. every `unwitnessed` rule carries a hand adjudication with a measured construct behind it.
#   3. the `unadjudicated` count is ZERO and the `unwitnessed`-class ratchet may only go DOWN.
# ⛔ NOT bound here: re-deriving the partition needs a ~5-minute certificate pass and a ~3-minute
# corpus census. That is tier 2 (`make -C rust sv_rule_fire_partition`), and this tier says so
# rather than pretending a cheap check proved an expensive property.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"; cd "$ROOT"

COV="stimuli/sv/characterization/rule_coverage_sv_2017.tsv"
PART_TSV="stimuli/sv/characterization/rule_fire_partition_sv_2017.tsv"
PART_JSON="stimuli/sv/characterization/rule_fire_partition_sv_2017.json"
INSTRUMENT="stimuli/sv/rule_fire_partition.py"

fail=0
note() { printf 'sv-rule-fire-partition: %s\n' "$1" >&2; }
breach() { note "✗ $1"; fail=1; }

# REPO-HYGIENE.3 (2026-11-19): the census table and the partition's two files are written whole by
# corpus_rule_coverage.py and rule_fire_partition.py (tier 2), LOCAL OUTPUTS once their tracking is removed. One that
# is absent and not in the index makes this tier NOT EVALUATED by name: no OK line, nothing blocked. One absent while
# the index still TRACKS it, or the instrument itself missing, is a breach as before. PGEN_SV_RULE_FIRE_SELFTEST_FILES
# (under the self-test pair only) points the three at other paths, so both readings are driven without moving a file.
if [ "${PGEN_SV_RULE_FIRE_SELFTEST:-}" = 1 ] && [ -n "${PGEN_SV_RULE_FIRE_SELFTEST_FILES:-}" ]; then
  IFS=: read -r COV PART_TSV PART_JSON <<< "$PGEN_SV_RULE_FIRE_SELFTEST_FILES"
fi
# The two readings of an absent file, driven on EVERY run as children of this gate under the pair (a child skips them):
# a branch nothing runs rots. Absent and not in the index -> exit 0, NOT EVALUATED by name, no OK line. Absent and in
# the index -> exit 1; that index is an ALTERNATE one holding a path the tree lacks, scoped to the one child (the real
# index is never written). Both controls name paths of their own, so the state of the real three files cannot colour
# them. A control that does not behave REFUSES (2).
if [ "${PGEN_SV_RULE_FIRE_SELFTEST:-}" != 1 ]; then
  cdir="rust/target/sv_rule_fire_partition/controls"; mkdir -p "$cdir" || exit 2
  ghost="$cdir/ghost_census.tsv"; rm -f "$ghost"
  c_out="$(PGEN_SV_RULE_FIRE_SELFTEST=1 PGEN_SV_RULE_FIRE_SELFTEST_FILES="$cdir/no_census.tsv:$cdir/no_partition.tsv:$cdir/no_partition.json" bash "$ROOT/scripts/check_sv_rule_fire_partition.sh" 2>&1)"; c_rc=$?
  if [ "$c_rc" -ne 0 ] || [[ "$c_out" != *"NOT EVALUATED"*"no_census.tsv"*"is a local output"* ]] || [[ "$c_out" == *"sv-rule-fire-partition: OK"* ]]; then
    note "REFUSED (2) — control: an absent, untracked census read rc $c_rc; wanted exit 0, NOT EVALUATED by name and no OK line"; exit 2
  fi
  alt="$ROOT/$cdir/alt.index"
  if ! { GIT_INDEX_FILE="$alt" git read-tree HEAD && GIT_INDEX_FILE="$alt" git update-index --add --cacheinfo "100644,$(git hash-object "$INSTRUMENT"),$ghost"; } >/dev/null 2>&1; then
    note "REFUSED (2) — control: the alternate index could not be built"; exit 2
  fi
  c_out="$(GIT_INDEX_FILE="$alt" PGEN_SV_RULE_FIRE_SELFTEST=1 PGEN_SV_RULE_FIRE_SELFTEST_FILES="$ghost:$cdir/no_partition.tsv:$cdir/no_partition.json" bash "$ROOT/scripts/check_sv_rule_fire_partition.sh" 2>&1)"; c_rc=$?
  if [ "$c_rc" -ne 1 ] || [[ "$c_out" != *"$ghost is TRACKED and absent"* ]]; then
    note "REFUSED (2) — control: an absent census the index tracks read rc $c_rc; wanted exit 1, TRACKED and absent"; exit 2
  fi
fi
[ -f "$INSTRUMENT" ] || breach "$INSTRUMENT is MISSING — the partition cannot be checked"
local_absent=""
for f in "$COV" "$PART_TSV" "$PART_JSON"; do
  [ -f "$f" ] && continue
  if python3 scripts/local_output.py is-tracked "$f"; then
    breach "$f is TRACKED and absent from the tree — the partition cannot be checked. Re-derive: make -C rust SHELL=/bin/bash sv_rule_fire_partition"
  else local_absent="$local_absent $f"; fi
done
[ "$fail" = 0 ] || { note "1 breach(es)"; exit 1; }
if [ -n "$local_absent" ]; then
  note "NOT EVALUATED —$local_absent is a local output this checkout does not have, so the partition is not checked; it is written by: make -C rust SHELL=/bin/bash sv_rule_fire_partition. NOT a pass."
  exit 0
fi

# ── tier 1b (SV-CORPUS-GRAD.22, 2026-09-24): the census's RULE SET is the grammar's rule INVENTORY ──
# The census (`corpus_rule_coverage.py`) writes one row per rule of `ast_pipeline --dump-rule-profiles`,
# its own denominator. Nothing compared that set with the grammar's since the census was taken, and the
# grammar gained and lost rules through 23 releases while the doctrine stayed green: at 1.0.245 the
# tracked census named 27 rules the inventory no longer defined (kw_B_ae4f281d, deleted by .3.33 at
# 1.0.209, among them; kw_x_11f6ad8e with `covered 19`) and lacked 218 the inventory did. The inventory is re-derived
# here from the SAME producer (2 s); when the binary is not built this tier says NOT EVALUATED rather
# than pass, and the breach names the tier-2 recipe that re-derives the census.
INVENTORY=""
if [ -x rust/target/debug/ast_pipeline ]; then
  inv_root="$ROOT/rust/target/sv_rule_fire_partition"; mkdir -p "$inv_root" 2>/dev/null
  INVENTORY="$(mktemp "$inv_root/inventory.XXXXXX.json")"
  rust/target/debug/ast_pipeline grammars/systemverilog.ebnf --dump-rule-profiles "$INVENTORY" >/dev/null 2>&1 \
    || { breach "tier 1b could not derive the rule inventory (ast_pipeline --dump-rule-profiles failed) — a tier that cannot inspect its subject must say so, not pass"; rm -f "$INVENTORY"; INVENTORY=""; }
else
  note "tier 1b NOT EVALUATED — rust/target/debug/ast_pipeline is not built, so the census's rule set was not compared with the grammar's inventory (build it: make -C rust build_ast_pipeline)"
fi
[ "$fail" = 0 ] || { note "1 breach(es)"; exit 1; }

python3 - "$COV" "$PART_TSV" "$PART_JSON" "$INVENTORY" <<'PY'
import json, sys, pathlib
cov, part_tsv, part_json = (pathlib.Path(p) for p in sys.argv[1:4])
inventory_path = sys.argv[4] if len(sys.argv) > 4 and sys.argv[4] else None
fail = []

status = {}
for line in cov.read_text(encoding="utf-8").splitlines()[1:]:
    f = line.split("\t")
    if len(f) >= 2:
        status[f[0]] = f[1]
gaps = {r for r, s in status.items() if s == "GAP"}

# 1b — the census's rule set IS the grammar's inventory, both directions (SV-CORPUS-GRAD.22).
if inventory_path:
    inventory = set(json.loads(pathlib.Path(inventory_path).read_text(encoding="utf-8"))["rules"])
    census = set(status)
    stale, missing = sorted(census - inventory), sorted(inventory - census)
    if stale or missing:
        fail.append(f"the census's rule set is NOT the grammar's inventory: {len(stale)} census rule(s) the "
                    f"grammar no longer defines {stale[:8]}{' …' if len(stale) > 8 else ''}; {len(missing)} "
                    f"grammar rule(s) the census never measured {missing[:8]}{' …' if len(missing) > 8 else ''} "
                    f"(census {len(census)} rules, inventory {len(inventory)}). The census is a reading of an "
                    f"older grammar; re-derive it: make -C rust SHELL=/bin/bash sv_rule_fire_partition (~8 min)")

rows = {}
for line in part_tsv.read_text(encoding="utf-8").splitlines()[1:]:
    f = line.split("\t")
    if len(f) >= 2:
        rows[f[0]] = f[1]
summary = json.loads(part_json.read_text(encoding="utf-8"))

# 1 — the partition describes the coverage artifact it claims to derive from.
if set(rows) != gaps:
    only_p, only_c = sorted(set(rows) - gaps)[:6], sorted(gaps - set(rows))[:6]
    fail.append(f"the partition covers {len(rows)} rules but the coverage artifact reports "
                f"{len(gaps)} GAP rules — it is STALE relative to the artifact it derives from. "
                f"Only-in-partition {only_p}; only-in-coverage {only_c}. "
                f"Re-derive: make -C rust SHELL=/bin/bash sv_rule_fire_partition")
if summary.get("gap_rules") != len(gaps):
    fail.append(f"the partition summary records gap_rules={summary.get('gap_rules')} but the "
                f"coverage artifact holds {len(gaps)}")

# 2/3 — every unwitnessed rule adjudicated, and the class ratchet may only fall.
unadj = summary.get("unadjudicated_unwitnessed", [])
if unadj:
    fail.append(f"{len(unadj)} rule(s) the certificate pass could not witness carry NO "
                f"adjudication: {unadj[:8]}. Each needs a minimal construct from the TRACKED LRM "
                f"and a check that its own ARM fires — a verdict alone is not enough "
                f"(SV-CORPUS-GRAD.13c.2q). Record it in ADJUDICATED_UNWITNESSED.")
live = sum(1 for c in rows.values() if c == "unwitnessed")
if live:
    fail.append(f"{live} rule(s) are still classified `unwitnessed` in the tracked partition")

# The REAL contradiction (available since `.13c.2u.2` published the certificate proof NAMES): a
# verified proof of unreachability refuted by a rule that COMMITS in an accepted corpus file.
contra = summary.get("proof_refuted_by_corpus")
if contra is None:
    fail.append("the partition summary carries no `proof_refuted_by_corpus` field — it was produced "
                "before `.13c.2u.2` and cannot have checked the contradiction. Re-derive: "
                "make -C rust SHELL=/bin/bash sv_rule_fire_partition")
elif contra:
    fail.append(f"{len(contra)} rule(s) carry a certificate PROOF of unreachability AND commit in an "
                f"accepted corpus file — a proof refuted by real text: {contra[:8]}")

classes = summary.get("classes", {})
if not classes:
    fail.append("the partition summary carries no class histogram — it is malformed")

for m in fail:
    print(f"sv-rule-fire-partition: ✗ {m}", file=sys.stderr)
if fail:
    print(f"sv-rule-fire-partition: {len(fail)} breach(es)", file=sys.stderr)
    sys.exit(1)
print("sv-rule-fire-partition: OK (" + ", ".join(f"{k}={v}" for k, v in sorted(classes.items()))
      + f"; {len(gaps)} never-fired rules, 0 unadjudicated"
      + (f"; census rule set = grammar inventory, {len(status)} rules" if inventory_path else "; inventory NOT EVALUATED") + ")")
PY
rc=$?; [ -n "$INVENTORY" ] && rm -f "$INVENTORY"; exit $rc
