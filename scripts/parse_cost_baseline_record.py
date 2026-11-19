#!/usr/bin/env python3
"""scripts/parse_cost_baseline_record.py — the record of ADOPTED parse-cost baselines (REPO-HYGIENE.3, 2026-11-19).

WHAT IT IS. `PARSE-COST-RATCHET` compares a re-measure with a baseline. The baseline's two tables, its page and its
wall-clock file (entries.tsv, rule_costs.tsv, cost.md, advisory.json) are what the instrument writes: benchmark outputs,
local since this slice, out of Git. What Git holds is ONE LINE PER ADOPTION in

    docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet/adopted_baselines.tsv

with the day, the four identity digests the binding counters are an exact function of, the three binding totals (the
ceiling a re-measure may not exceed) and the sha256 of the three baseline files that are exact functions of the tree.
A local copy of the baseline is HELD TO THE LAST LINE: a copy that does not match it is not the baseline, whatever it
says. Without this record a ratchet whose baseline is a local file compares with whatever is on disk.

WHO WRITES IT. `PGEN_PARSE_COST_REBASELINE=1 scripts/check_parse_cost_ratchet.sh`, the deliberate adoption, appends one
line when the adopted baseline differs from the last line in anything but the day. Nothing else writes it, and no
command writes a past line again: it is a record, not an output (the policy's "record concise outcomes").

    python3 scripts/parse_cost_baseline_record.py last                    # the last line, one field per row
    python3 scripts/parse_cost_baseline_record.py field NAME [--rev REV]  # one field of the last line; REV = a commit
    python3 scripts/parse_cost_baseline_record.py --self-test

EXIT 0 answered; 2 REFUSED (no record, no line, a malformed line, an unknown field, a revision without the record).
"""
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ART = "docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet"
RECORD = f"{ART}/adopted_baselines.tsv"

# the identity table's labels (cost.md, and the gate's `live` map) -> this record's columns
IDENTITY = {"grammar raw ast": "grammar_raw_ast", "generated parser": "generated_parser",
            "instrument": "instrument", "sample inputs": "sample_inputs"}
BINDING = ("entries", "committed", "memo_hits")
# the baseline files that are exact functions of the tree -> this record's columns (advisory.json is wall clock: it
# is machine-dependent by construction and no digest of it could be met again)
FILES = {"entries.tsv": "entries_tsv", "rule_costs.tsv": "rule_costs_tsv", "cost.md": "cost_md"}
FIELDS = ["adopted"] + list(IDENTITY.values()) + list(BINDING) + list(FILES.values())
DIGESTS = list(IDENTITY.values()) + list(FILES.values())

HEADER_COMMENT = f"""# {RECORD} — the ADOPTED parse-cost baselines, one line per adoption.
#
# Appended by `PGEN_PARSE_COST_REBASELINE=1 bash scripts/check_parse_cost_ratchet.sh` (make -C rust sv_parse_cost_rebaseline)
# and by nothing else. Never edited: the last line is what PARSE-COST-RATCHET holds the tree and the local baseline to.
#   adopted            the day of the adoption
#   grammar_raw_ast … sample_inputs   the four inputs the binding counters are an exact function of (sha256)
#   entries, committed, memo_hits     the binding totals over the pinned sample: the ceiling
#   entries_tsv, rule_costs_tsv, cost_md   sha256 of the local baseline files this adoption wrote
# Reader and rules: scripts/parse_cost_baseline_record.py
"""


class RecordError(Exception):
    """The record cannot be read as what it claims to be. Never caught to produce a pass."""


def parse(text):
    """Every adoption of a record's text, oldest first. Refuses a header that moved, a line of another width, a digest
    that is not 64 hex digits, a total that is not a positive integer and a day that is not a date."""
    rows, header = [], None
    for n, raw in enumerate(text.splitlines(), 1):
        if not raw.strip() or raw.startswith("#"):
            continue
        cells = raw.split("\t")
        if header is None:
            if cells != FIELDS:
                raise RecordError(f"line {n}: the header is {cells}, expected {FIELDS}")
            header = cells
            continue
        if len(cells) != len(FIELDS):
            raise RecordError(f"line {n}: {len(cells)} field(s), expected {len(FIELDS)}")
        row = dict(zip(FIELDS, cells))
        if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", row["adopted"]):
            raise RecordError(f"line {n}: adopted is {row['adopted']!r}, expected YYYY-MM-DD")
        for name in DIGESTS:
            if not re.fullmatch(r"[0-9a-f]{64}", row[name]):
                raise RecordError(f"line {n}: {name} is not a sha256")
        for name in BINDING:
            if not re.fullmatch(r"[1-9]\d*", row[name]):
                raise RecordError(f"line {n}: {name} is {row[name]!r}, expected a positive integer")
            row[name] = int(row[name])
        rows.append(row)
    if header is None:
        raise RecordError("no header line")
    return rows


def read(path=None):
    """The adoptions of the record on disk. A record that is not there is refused: it is tracked."""
    path = path or os.path.join(ROOT, RECORD)
    if not os.path.isfile(path):
        raise RecordError(f"{path} is absent; it is tracked, so this is a broken checkout")
    with open(path, encoding="utf-8") as fh:
        return parse(fh.read())


def last(path=None):
    """The last adoption, or None when the record holds none yet (a first baseline)."""
    rows = read(path)
    return rows[-1] if rows else None


def format_line(row):
    missing = [f for f in FIELDS if f not in row]
    if missing:
        raise RecordError(f"an adoption without {missing}")
    line = "\t".join(str(row[f]) for f in FIELDS)
    parse("\t".join(FIELDS) + "\n" + line + "\n")  # a line this reader would refuse is never written
    return line


def same_baseline(a, b):
    """True when two adoptions name one baseline: every field but the day."""
    return a is not None and b is not None and all(str(a[f]) == str(b[f]) for f in FIELDS if f != "adopted")


def append(row, path=None):
    """Append one adoption. Returns False, writing nothing, when the last line already names this baseline. The record's
    earlier bytes are never rewritten: the file is opened for appending."""
    path = path or os.path.join(ROOT, RECORD)
    line = format_line(row)
    if not os.path.isfile(path):
        raise RecordError(f"{path} is absent; an adoption is appended to the record, never to a new file")
    with open(path, encoding="utf-8") as fh:
        text = fh.read()
    rows = parse(text)
    if rows and same_baseline(rows[-1], row):
        return False
    with open(path, "a", encoding="utf-8") as fh:
        fh.write(("" if text.endswith("\n") else "\n") + line + "\n")
    return True


def text_at(rev):
    """The record's text at a commit (`git show REV:RECORD`), scoped to this one command."""
    proc = subprocess.run(["git", "-C", ROOT, "show", f"{rev}:{RECORD}"], capture_output=True, text=True)
    if proc.returncode != 0:
        raise RecordError(f"{rev} does not hold {RECORD}: {(proc.stderr or '').strip().splitlines()[-1:]}")
    return proc.stdout


def field_of(text, name):
    if name not in FIELDS:
        raise RecordError(f"unknown field {name!r}; the fields are {FIELDS}")
    rows = parse(text)
    if not rows:
        raise RecordError("the record holds no adoption")
    return rows[-1][name]


def self_test():
    import shutil
    import tempfile
    good = bad = 0

    def check(name, ok):
        nonlocal good, bad
        if ok:
            good += 1
        else:
            bad += 1
            print(f"  FAIL  {name}")

    def refuses(name, text):
        try:
            parse(text)
            check(name, False)
        except RecordError:
            check(name, True)

    a, b, c = "a" * 64, "b" * 64, "c" * 64
    row = {"adopted": "2026-10-16", "grammar_raw_ast": a, "generated_parser": b, "instrument": c, "sample_inputs": a,
           "entries": 408323523, "committed": 7129342, "memo_hits": 175143977,
           "entries_tsv": b, "rule_costs_tsv": c, "cost_md": a}
    head = "\t".join(FIELDS) + "\n"
    line = format_line(row)
    check("a line round-trips", parse(head + line + "\n") == [row])
    check("comments and blank lines are skipped", parse(HEADER_COMMENT + "\n" + head + "\n" + line + "\n") == [row])
    check("a record with a header and no line holds no adoption", parse(HEADER_COMMENT + head) == [])
    refuses("a record with no header refuses", HEADER_COMMENT)
    refuses("a header with a column moved refuses", "\t".join(FIELDS[1:] + FIELDS[:1]) + "\n" + line + "\n")
    refuses("a line one field short refuses", head + "\t".join(line.split("\t")[:-1]) + "\n")
    refuses("a digest of 63 digits refuses", head + line.replace(a, a[:-1], 1) + "\n")
    refuses("a digest in capitals refuses", head + line.replace(b, b.upper(), 1) + "\n")
    refuses("a total that is not an integer refuses", head + line.replace("408323523", "408,323,523") + "\n")
    refuses("a total of zero refuses", head + line.replace("\t7129342\t", "\t0\t") + "\n")
    refuses("a day that is not a date refuses", head + line.replace("2026-10-16", "yesterday") + "\n")
    later = dict(row, adopted="2026-11-19")
    check("the same baseline on another day is the same baseline", same_baseline(row, later))
    check("a moved total is another baseline", not same_baseline(row, dict(row, entries=row["entries"] - 1)))
    check("a moved file digest is another baseline", not same_baseline(row, dict(row, cost_md=b)))
    check("no last line is no baseline", not same_baseline(None, row))
    check("field_of reads the LAST line", field_of(head + line + "\n" + format_line(dict(later, entries_tsv=c)) + "\n",
                                                   "entries_tsv") == c)
    for name, text, field in (("field_of refuses an unknown field", head + line + "\n", "entries_sha"),
                              ("field_of refuses a record with no adoption", head, "entries")):
        try:
            field_of(text, field)
            check(name, False)
        except RecordError:
            check(name, True)
    try:
        format_line({k: v for k, v in row.items() if k != "cost_md"})
        check("an adoption without a field is never formatted", False)
    except RecordError:
        check("an adoption without a field is never formatted", True)
    try:
        format_line(dict(row, generated_parser="not-a-digest"))
        check("a line the reader would refuse is never formatted", False)
    except RecordError:
        check("a line the reader would refuse is never formatted", True)

    base = os.path.join(ROOT, "rust", "target")
    os.makedirs(base, exist_ok=True)
    scratch = tempfile.mkdtemp(prefix="parse_cost_baseline_record.", dir=base)
    try:
        path = os.path.join(scratch, "adopted_baselines.tsv")
        try:
            append(row, path)
            check("an adoption is never appended to a file that is not there", False)
        except RecordError:
            check("an adoption is never appended to a file that is not there", True)
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(HEADER_COMMENT + head)
        check("a first adoption is appended", append(row, path) is True and last(path) == row)
        before = open(path, "rb").read()
        check("the same baseline again writes nothing", append(later, path) is False and open(path, "rb").read() == before)
        moved = dict(later, entries=row["entries"] - 7, entries_tsv=c)
        check("another baseline is appended", append(moved, path) is True)
        after = open(path, "rb").read()
        check("and the earlier bytes are untouched", after.startswith(before) and len(read(path)) == 2 and last(path) == moved)
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(before.decode().rstrip("\n"))
        check("a record that lost its final newline still gets a line of its own",
              append(moved, path) is True and read(path) == [row, moved])
        try:
            read(os.path.join(scratch, "absent.tsv"))
            check("an absent record refuses", False)
        except RecordError:
            check("an absent record refuses", True)
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    print(f"PARSE-COST-BASELINE-RECORD-SELF-TEST: pass={good} fail={bad}")
    return 1 if bad else 0


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    try:
        if argv == ["last"]:
            row = last()
            if row is None:
                raise RecordError("the record holds no adoption")
            for name in FIELDS:
                print(f"{name}\t{row[name]}")
            return 0
        if len(argv) in (2, 4) and argv[0] == "field" and (len(argv) == 2 or argv[2] == "--rev"):
            if len(argv) == 4:
                text = text_at(argv[3])
            else:
                path = os.path.join(ROOT, RECORD)
                if not os.path.isfile(path):
                    raise RecordError(f"{RECORD} is absent; it is tracked, so this is a broken checkout")
                with open(path, encoding="utf-8") as fh:
                    text = fh.read()
            print(field_of(text, argv[1]))
            return 0
    except RecordError as exc:
        print(f"PARSE-COST-BASELINE-RECORD: REFUSED: {exc}", file=sys.stderr)
        return 2
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
