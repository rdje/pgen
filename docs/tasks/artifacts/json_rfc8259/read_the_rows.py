#!/usr/bin/env python3
"""read_the_rows.py PROBE [--no-profiles] [--show]: what a built parser says of the rows written from the JSON standards.

The rows are rust/test_data/json_conformance/standard_rows.tsv: a text, and the verdict RFC 8259 (with ECMA-404) and RFC 4627 give it.
They were written by hand from the sentences of the standards, never from a parser's answer, so a wrong row of this output is the parser's.
PROBE is a parseability_probe. --no-profiles reads a parser that knows no JSON profile (the releases before json 1.0.0) against the column of
RFC 8259 alone. --show prints every wrong text.
Exit 0: every row got its verdict. Exit 1: some did not. Exit 2: the reading itself failed."""
import collections, json, os, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(HERE))))
BANK = os.path.join(ROOT, "rust/test_data/json_conformance/standard_rows.tsv")


def rows():
    out = []
    for number, line in enumerate(open(BANK, encoding="utf-8"), 1):
        if line.startswith("#") or not line.strip():
            continue
        cells = line.rstrip("\n").split("\t")
        if len(cells) != 4 or not set(cells[1:3]) <= {"accept", "refuse"}:
            sys.stderr.write(f"JSON-ROWS: line {number} of the bank is no row: {line!r}\n")
            sys.exit(2)
        out.append((cells[0], cells[1], cells[2], json.loads(cells[3])))
    return out


def verdict(probe, path, profile):
    command = [probe, "--parse", "json", path] + (["--profile", profile] if profile else [])
    result = subprocess.run(command, capture_output=True, timeout=120)
    if result.returncode not in (0, 1):
        sys.stderr.write(f"JSON-ROWS: {command} ended with {result.returncode}: {result.stderr[-300:]!r}\n")
        sys.exit(2)
    return "accept" if result.returncode == 0 else "refuse"


def main():
    arguments = [a for a in sys.argv[1:] if not a.startswith("--")]
    options = {a for a in sys.argv[1:] if a.startswith("--")}
    if len(arguments) != 1 or not options <= {"--no-profiles", "--show"}:
        sys.stderr.write(__doc__ + "\n")
        return 2
    bank = rows()
    readings = [(None, 1, "rfc_8259")] if "--no-profiles" in options else [("rfc_8259", 1, "rfc_8259"), ("rfc_4627", 2, "rfc_4627")]
    wrong_in_all = 0
    scratch = os.path.join(ROOT, "rust/target/json_conformance")
    os.makedirs(scratch, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=scratch) as folder:
        path = os.path.join(folder, "row.json")
        for profile, column, standard in readings:
            counts = collections.Counter()
            wrong = collections.defaultdict(list)
            for row in bank:
                with open(path, "wb") as handle:
                    handle.write(row[3].encode("utf-8"))
                said = verdict(arguments[0], path, profile)
                kind = "right" if said == row[column] else "refused_wrongly" if said == "refuse" else "accepted_wrongly"
                counts[row[0], kind] += 1
                if kind != "right":
                    wrong[row[0], kind].append(row[3])
            total = collections.Counter()
            for section in sorted({row[0] for row in bank}):
                cells = {kind: counts[section, kind] for kind in ("right", "refused_wrongly", "accepted_wrongly")}
                total.update(cells)
                print(f"  {standard} section {section}: " + " ".join(f"{k}={v}" for k, v in cells.items()))
            print(f"JSON-ROWS: standard={standard} profile={profile or 'none'} rows={len(bank)} right={total['right']} "
                  f"refused_wrongly={total['refused_wrongly']} accepted_wrongly={total['accepted_wrongly']}")
            wrong_in_all += total["refused_wrongly"] + total["accepted_wrongly"]
            if "--show" in options:
                for (section, kind), texts in sorted(wrong.items()):
                    print(f"  {section} {kind}: " + " ".join(json.dumps(t) for t in texts))
    return 1 if wrong_in_all else 0


if __name__ == "__main__":
    sys.exit(main())
