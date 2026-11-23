#!/usr/bin/env python3
"""check_regex_oracle_divergences.py — the regex parser's divergences from the PCRE2 compile oracle, held CASE BY CASE.

REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 2 (2026-11-22). The oracle gate held four counts (matches, mismatches, false
accepts, false rejects). A count cannot see one case fixed and another broken in the same change, and it says nothing of
what each divergence is. The tracked table

    rust/test_data/grammar_quality/regex_pcre2_compile_oracle_divergences_v0.tsv

lists every cell of the oracle where the parser's verdict is not PCRE2's (the pattern's first line in `testinput2`, the
kind, PCRE2's error code, a class, a disposition), and this check holds the gate's observed mismatches equal to it:

  - a mismatch the table does not list stops the gate (a new divergence);
  - a row the run no longer observes stops the gate (a divergence closed: its row leaves in the same commit);
  - a false accept's `pcre2_code` is the oracle's error code for that cell, and its class is the one this file gives
    that code;
  - a disposition is `defect` (the parser will read the pattern as PCRE2 does; owned by the leaf) or
    `decided_divergence` (PGEN's own limit or policy), and the second needs its reason in the `note` column.

THE RELAXED PROFILE IS THE CONSUMERS' OPT-OUT, AND IT IS HELD TOO (part 3, 2026-11-23). When the default profile is
narrowed to PCRE2's verdict, a consumer whose pattern was accepted keeps the old reading by asking for `relaxed`. Until
part 3 no gate ran the grammar under that profile. Two things are held, on the oracle's cells:
  - `relaxed` refuses nothing the default profile accepts (it is a superset);
  - every row of rust/test_data/grammar_quality/regex_pcre2_relaxed_optouts_v0.tsv (a pattern's line, PCRE2's error code,
    the release that narrowed it, a note) is a pattern PCRE2 refuses, the default profile refuses, and `relaxed` accepts.

Verbs:
  check --cases JSONL --observations JSONL [--table TSV]   the comparison; prints REGEX-ORACLE-DIVERGENCES: OK|FAIL …
  relaxed --cases JSONL --observations JSONL --relaxed-observations JSONL [--optouts TSV]
                                                           the two holds above; prints REGEX-ORACLE-RELAXED: OK|FAIL …
  counts [--table TSV]                                     the table's own counts, one line (no run needed)
  self-test                                                each refusal on files written under rust/target
EXIT 0 ok; 1 a refusal; 2 a file that cannot be read.
"""
import argparse
import collections
import json
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TABLE = ROOT / "rust/test_data/grammar_quality/regex_pcre2_compile_oracle_divergences_v0.tsv"
OPTOUTS = ROOT / "rust/test_data/grammar_quality/regex_pcre2_relaxed_optouts_v0.tsv"
OPTOUT_COLUMNS = ["line", "pcre2_code", "since_release", "note"]
COLUMNS = ["line", "kind", "pcre2_code", "class", "disposition", "note"]
KINDS = ("false_accept", "false_reject")
DISPOSITIONS = ("defect", "decided_divergence")
# The class of a false accept is decided by the error PCRE2 gives (the leaf's rule (c) is written per class).
CLASS_OF_CODE = {
    115: "references_and_names", 126: "references_and_names", 143: "references_and_names", 154: "references_and_names",
    161: "references_and_names", 165: "references_and_names",
    125: "lookbehind_length", 135: "lookbehind_length", 187: "lookbehind_length", 200: "lookbehind_length",
    102: "escapes", 103: "escapes", 137: "escapes", 155: "escapes", 168: "escapes", 178: "escapes",
    142: "g_and_name_syntax", 157: "g_and_name_syntax", 219: "g_and_name_syntax",
    114: "extended_class", 122: "extended_class", 207: "extended_class", 209: "extended_class", 213: "extended_class",
    214: "extended_class", 216: "extended_class",
    111: "other_syntax", 112: "other_syntax", 194: "other_syntax",
}
FALSE_REJECT_CLASS = "refused_valid"


def read_table(path):
    rows, problems = {}, []
    columns = None
    for number, line in enumerate(Path(path).read_text(encoding="utf-8").split("\n"), start=1):
        if not line or line.startswith("#"):
            continue
        if columns is None:
            columns = line.split("\t")
            if columns != COLUMNS:
                problems.append(f"the column line is {columns}, expected {COLUMNS}")
                return rows, problems
            continue
        cells = line.split("\t")
        if len(cells) != len(COLUMNS):
            problems.append(f"line {number}: {len(cells)} cells")
            continue
        row = dict(zip(COLUMNS, cells))
        try:
            row["line"] = int(row["line"])
            row["pcre2_code"] = None if row["pcre2_code"] == "-" else int(row["pcre2_code"])
        except ValueError:
            problems.append(f"line {number}: a number is expected in `line` and `pcre2_code`")
            continue
        if row["line"] in rows:
            problems.append(f"two rows for the pattern at line {row['line']}")
        if row["kind"] not in KINDS:
            problems.append(f"pattern at line {row['line']}: kind {row['kind']!r}")
        if row["disposition"] not in DISPOSITIONS:
            problems.append(f"pattern at line {row['line']}: disposition {row['disposition']!r}")
        if row["disposition"] == "decided_divergence" and not row["note"].strip():
            problems.append(f"pattern at line {row['line']}: a decided divergence with no reason in `note`")
        if row["kind"] == "false_reject" and (row["pcre2_code"] is not None or row["class"] != FALSE_REJECT_CLASS):
            problems.append(f"pattern at line {row['line']}: a false reject has no PCRE2 code and the class {FALSE_REJECT_CLASS}")
        if row["kind"] == "false_accept" and CLASS_OF_CODE.get(row["pcre2_code"]) != row["class"]:
            problems.append(f"pattern at line {row['line']}: code {row['pcre2_code']} is of the class "
                            f"{CLASS_OF_CODE.get(row['pcre2_code'], '(a code this check gives no class: add it to CLASS_OF_CODE)')}, "
                            f"the row says {row['class']}")
        rows[row["line"]] = row
    if columns is None:
        problems.append("no column line")
    return rows, problems


def tally(rows):
    kinds = collections.Counter(row["kind"] for row in rows.values())
    dispositions = collections.Counter(row["disposition"] for row in rows.values())
    return (f"rows={len(rows)} false_accept={kinds['false_accept']} false_reject={kinds['false_reject']} "
            f"defect={dispositions['defect']} decided_divergence={dispositions['decided_divergence']}")


def compare(table_path, cases_path, observations_path):
    rows, problems = read_table(table_path)
    cases = {}
    for line in Path(cases_path).read_text(encoding="utf-8").split("\n"):
        if line:
            case = json.loads(line)
            cases[case["id"]] = case
    observed = {}
    for line in Path(observations_path).read_text(encoding="utf-8").split("\n"):
        if not line:
            continue
        row = json.loads(line)
        if not row.get("expectation_mismatch"):
            continue
        case = cases.get(row["id"])
        if case is None:
            problems.append(f"the run observed {row['id']}, which the oracle does not hold")
            continue
        kind = "false_accept" if row["actual_parse"] == "ok" else "false_reject"
        observed[case["source"]["line_start"]] = (kind, case["expected"].get("error_code"))
    for line_number in sorted(set(observed) - set(rows)):
        kind, code = observed[line_number]
        problems.append(f"NEW DIVERGENCE, not in the table: the pattern at line {line_number} ({kind}"
                        + (f", PCRE2 error {code}" if kind == "false_accept" else "") + ")")
    for line_number in sorted(set(rows) - set(observed)):
        problems.append(f"CLOSED, still in the table: the pattern at line {line_number} ({rows[line_number]['kind']}) is no "
                        "longer a mismatch; its row leaves in the commit that closed it")
    for line_number in sorted(set(rows) & set(observed)):
        kind, code = observed[line_number]
        row = rows[line_number]
        if row["kind"] != kind:
            problems.append(f"the pattern at line {line_number} is a {kind}, the table says {row['kind']}")
        elif kind == "false_accept" and row["pcre2_code"] != code:
            problems.append(f"the pattern at line {line_number}: PCRE2's error is {code}, the table says {row['pcre2_code']}")
    return rows, problems


def refused_lines(cases, observations_path):
    """The first lines of the patterns a probe run refused (its observations hold every parser failure)."""
    refused = set()
    for line in Path(observations_path).read_text(encoding="utf-8").split("\n"):
        if line:
            row = json.loads(line)
            if row["actual_parse"] != "ok" and row["id"] in cases:
                refused.add(cases[row["id"]]["source"]["line_start"])
    return refused


def read_optouts(path):
    rows, problems = {}, []
    columns = None
    for number, line in enumerate(Path(path).read_text(encoding="utf-8").split("\n"), start=1):
        if not line or line.startswith("#"):
            continue
        if columns is None:
            columns = line.split("\t")
            if columns != OPTOUT_COLUMNS:
                problems.append(f"the column line is {columns}, expected {OPTOUT_COLUMNS}")
                return rows, problems
            continue
        cells = line.split("\t")
        if len(cells) != len(OPTOUT_COLUMNS) or not cells[0].isdigit() or not cells[1].isdigit():
            problems.append(f"line {number}: {len(cells)} cells, or `line` / `pcre2_code` not a number")
            continue
        if int(cells[0]) in rows:
            problems.append(f"two rows for the pattern at line {cells[0]}")
        if not cells[2].strip():
            problems.append(f"pattern at line {cells[0]}: no release in `since_release`")
        rows[int(cells[0])] = {"pcre2_code": int(cells[1]), "since_release": cells[2], "note": cells[3]}
    if columns is None:
        problems.append("no column line")
    return rows, problems


def compare_relaxed(cases_path, default_observations, relaxed_observations, optouts_path):
    cases = {}
    for line in Path(cases_path).read_text(encoding="utf-8").split("\n"):
        if line:
            case = json.loads(line)
            cases[case["id"]] = case
    by_line = {case["source"]["line_start"]: case for case in cases.values()}
    default_refused = refused_lines(cases, default_observations)
    relaxed_refused = refused_lines(cases, relaxed_observations)
    optouts, problems = read_optouts(optouts_path)
    for line_number in sorted(relaxed_refused - default_refused):
        problems.append(f"RELAXED REFUSES WHAT THE DEFAULT PROFILE ACCEPTS: the pattern at line {line_number}")
    for line_number, row in sorted(optouts.items()):
        case = by_line.get(line_number)
        if case is None:
            problems.append(f"opt-out row for line {line_number}: no cell of the oracle begins there")
            continue
        expected = case["expected"]
        if expected["parse"] != "fail" or expected.get("error_code") != row["pcre2_code"]:
            problems.append(f"opt-out row for line {line_number}: PCRE2's verdict is {expected['parse']} "
                            f"{expected.get('error_code')}, the row says error {row['pcre2_code']}")
        if line_number not in default_refused:
            problems.append(f"opt-out row for line {line_number}: the default profile accepts the pattern (the row belongs "
                            "to the divergence table, or the narrowing was lost)")
        if line_number in relaxed_refused:
            problems.append(f"OPT-OUT LOST: `relaxed` refuses the pattern at line {line_number}, which release "
                            f"{row['since_release']} promised it keeps")
    summary = (f"cells={len(cases)} default_refused={len(default_refused)} relaxed_refused={len(relaxed_refused)} "
               f"refused_by_relaxed_alone={len(relaxed_refused - default_refused)} optouts={len(optouts)}")
    return summary, problems


def cmd_relaxed(args):
    try:
        summary, problems = compare_relaxed(args.cases, args.observations, args.relaxed_observations, args.optouts)
    except OSError as error:
        print(f"REGEX-ORACLE-RELAXED: cannot read {error.filename}", file=sys.stderr)
        return 2
    for problem in problems:
        print(f"  ✗ {problem}")
    print(f"REGEX-ORACLE-RELAXED: {'FAIL' if problems else 'OK'} {summary}" + (f" problems={len(problems)}" if problems else ""))
    return 1 if problems else 0


def cmd_check(args):
    try:
        rows, problems = compare(args.table, args.cases, args.observations)
    except OSError as error:
        print(f"REGEX-ORACLE-DIVERGENCES: cannot read {error.filename}", file=sys.stderr)
        return 2
    for problem in problems:
        print(f"  ✗ {problem}")
    print(f"REGEX-ORACLE-DIVERGENCES: {'FAIL' if problems else 'OK'} {tally(rows)}"
          + (f" problems={len(problems)}" if problems else ""))
    return 1 if problems else 0


def cmd_counts(args):
    try:
        rows, problems = read_table(args.table)
    except OSError as error:
        print(f"REGEX-ORACLE-DIVERGENCES: cannot read {error.filename}", file=sys.stderr)
        return 2
    for problem in problems:
        print(f"  ✗ {problem}")
    print(f"REGEX-ORACLE-DIVERGENCES-TABLE: {'FAIL' if problems else 'OK'} {tally(rows)}")
    return 1 if problems else 0


def cmd_self_test(_args):
    scratch = ROOT / "rust/target/regex_oracle_divergences_selftest"
    shutil.rmtree(scratch, ignore_errors=True)
    scratch.mkdir(parents=True)
    passed = failed = 0

    def case(line, parse, code=None):
        return {"id": f"t:line_{line}", "source": {"line_start": line}, "expected": {"parse": parse, "error_code": code}}

    def seen(line, actual, mismatch=True):
        return {"id": f"t:line_{line}", "actual_parse": actual, "expectation_mismatch": mismatch}

    cases = [case(10, "fail", 143), case(20, "ok"), case(30, "fail", 125), case(40, "ok"), case(50, "fail", 115)]
    good_table = ["# a comment", "\t".join(COLUMNS), "10\tfalse_accept\t143\treferences_and_names\tdefect\t",
                  "20\tfalse_reject\t-\trefused_valid\tdefect\t",
                  "30\tfalse_accept\t125\tlookbehind_length\tdecided_divergence\tthe engine bounds a lookbehind at 255"]
    good_seen = [seen(10, "ok"), seen(20, "fail"), seen(30, "ok"), seen(40, "ok", mismatch=False), seen(50, "fail", mismatch=False)]

    def run(label, want_ok, table_lines, observations, words=""):
        nonlocal passed, failed
        (scratch / "cases.jsonl").write_text("".join(json.dumps(c) + "\n" for c in cases), encoding="utf-8")
        (scratch / "observations.jsonl").write_text("".join(json.dumps(o) + "\n" for o in observations), encoding="utf-8")
        (scratch / "table.tsv").write_text("\n".join(table_lines) + "\n", encoding="utf-8")
        _, problems = compare(scratch / "table.tsv", scratch / "cases.jsonl", scratch / "observations.jsonl")
        ok = (not problems) if want_ok else (bool(problems) and any(words in problem for problem in problems))
        passed, failed = passed + (1 if ok else 0), failed + (0 if ok else 1)
        print(f"  {'PASS' if ok else 'FAIL'}  {label}" + ("" if ok else f"  (problems: {problems})"))

    run("the table and the run agree", True, good_table, good_seen)
    run("a mismatch the table does not list is a new divergence", False, good_table, good_seen + [seen(50, "ok")], "NEW DIVERGENCE")
    run("a row the run no longer observes is a closed divergence", False, good_table, good_seen[1:], "CLOSED")
    run("a false accept recorded as a false reject", False, good_table[:2] + ["10\tfalse_reject\t-\trefused_valid\tdefect\t"] + good_table[3:], good_seen, "is a false_accept")
    run("a wrong PCRE2 code", False, good_table[:2] + ["10\tfalse_accept\t165\treferences_and_names\tdefect\t"] + good_table[3:], good_seen, "PCRE2's error is 143")
    run("a class that is not the code's", False, good_table[:2] + ["10\tfalse_accept\t143\tescapes\tdefect\t"] + good_table[3:], good_seen, "is of the class")
    run("a decided divergence without its reason", False, good_table[:4] + ["30\tfalse_accept\t125\tlookbehind_length\tdecided_divergence\t"], good_seen, "no reason")
    run("an unknown disposition", False, good_table[:2] + ["10\tfalse_accept\t143\treferences_and_names\twaived\t"] + good_table[3:], good_seen, "disposition")
    run("two rows for one pattern", False, good_table + [good_table[2]], good_seen, "two rows")
    run("a row of the wrong width", False, good_table + ["60\tfalse_accept\t143"], good_seen, "cells")

    # ---- the relaxed profile: a superset of the default one, and every opt-out kept
    good_optouts = ["# a comment", "\t".join(OPTOUT_COLUMNS), "50\t115\t9.9.9\ta reference to a group that does not exist"]
    default_seen = [seen(20, "fail"), seen(50, "fail", mismatch=False)]
    relaxed_seen = [seen(20, "fail")]

    def run_relaxed(label, want_ok, optout_lines, default_rows, relaxed_rows, words=""):
        nonlocal passed, failed
        (scratch / "cases.jsonl").write_text("".join(json.dumps(c) + "\n" for c in cases), encoding="utf-8")
        (scratch / "default.jsonl").write_text("".join(json.dumps(o) + "\n" for o in default_rows), encoding="utf-8")
        (scratch / "relaxed.jsonl").write_text("".join(json.dumps(o) + "\n" for o in relaxed_rows), encoding="utf-8")
        (scratch / "optouts.tsv").write_text("\n".join(optout_lines) + "\n", encoding="utf-8")
        _, problems = compare_relaxed(scratch / "cases.jsonl", scratch / "default.jsonl", scratch / "relaxed.jsonl",
                                      scratch / "optouts.tsv")
        ok = (not problems) if want_ok else (bool(problems) and any(words in problem for problem in problems))
        passed, failed = passed + (1 if ok else 0), failed + (0 if ok else 1)
        print(f"  {'PASS' if ok else 'FAIL'}  {label}" + ("" if ok else f"  (problems: {problems})"))

    run_relaxed("relaxed is a superset and keeps its opt-out", True, good_optouts, default_seen, relaxed_seen)
    run_relaxed("relaxed refusing what the default accepts", False, good_optouts, default_seen, relaxed_seen + [seen(40, "fail")],
                "RELAXED REFUSES")
    run_relaxed("an opt-out that relaxed lost", False, good_optouts, default_seen, relaxed_seen + [seen(50, "fail", mismatch=False)],
                "OPT-OUT LOST")
    run_relaxed("an opt-out row whose pattern the default profile accepts", False, good_optouts, default_seen[:1], relaxed_seen,
                "the default profile accepts")
    run_relaxed("an opt-out row with another PCRE2 code", False, good_optouts[:2] + ["50\t143\t9.9.9\t"], default_seen, relaxed_seen,
                "PCRE2's verdict is fail 115")
    run_relaxed("an opt-out row for a line that begins no cell", False, good_optouts + ["77\t115\t9.9.9\t"], default_seen, relaxed_seen,
                "no cell of the oracle")
    run_relaxed("an opt-out row with no release", False, good_optouts[:2] + ["50\t115\t\t"], default_seen, relaxed_seen,
                "no release")
    shutil.rmtree(scratch, ignore_errors=True)
    print(f"REGEX-ORACLE-DIVERGENCES-SELF-TEST: checks={passed + failed} passed={passed} failed={failed}")
    return 0 if failed == 0 else 1


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="verb", required=True)
    check = sub.add_parser("check")
    check.add_argument("--cases", required=True)
    check.add_argument("--observations", required=True)
    check.add_argument("--table", default=str(TABLE))
    relaxed = sub.add_parser("relaxed")
    relaxed.add_argument("--cases", required=True)
    relaxed.add_argument("--observations", required=True)
    relaxed.add_argument("--relaxed-observations", required=True)
    relaxed.add_argument("--optouts", default=str(OPTOUTS))
    counts = sub.add_parser("counts")
    counts.add_argument("--table", default=str(TABLE))
    sub.add_parser("self-test")
    args = parser.parse_args()
    return {"check": cmd_check, "relaxed": cmd_relaxed, "counts": cmd_counts, "self-test": cmd_self_test}[args.verb](args)


if __name__ == "__main__":
    sys.exit(main())
