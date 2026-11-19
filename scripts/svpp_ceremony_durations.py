#!/usr/bin/env python3
"""scripts/svpp_ceremony_durations.py - how long the svpp release ceremony takes, read from the runs, never from memory.

SV-CORPUS-GRAD.13c.2v.28 (2026-11-07). THE FINDING: before release 1.0.13 the director was told "about 5 hours". The chain
took 9 h 1 min: the number recalled was the previous release's re-key, one phase of six. The same table shows why the re-key
had grown: it took 2 h 49 at five lane jobs and 5 h 01 at three.

THE RULE: a duration told to anyone comes from `estimate`, which prints the whole span of recorded runs with the lane
parameters each ran under. A phase is quoted as a phase.

VERBS
  read <scratch>                     the per-phase and whole wall clock of a run from <scratch>/steps.tsv
  record <scratch> --release X       append that run as a row of the tracked table (fails if the release has a row)
  estimate                           what the table says to expect
  markdown                           the table as the book's derived block
  --check-book                       the book's block equals the table's render
  --self-test                        each verb on throwaway files

EXIT 0 ok; 1 a check failed; 2 refused (no such run, or a table that cannot be read).
"""
import os
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TABLE = "docs/tasks/artifacts/sv_corpus_grad/svpp_ceremony_durations.tsv"
BOOK = "docs/systemverilog_preprocessor_parser_book/src/schema-versioning.md"
BEGIN = "<!-- BEGIN DERIVED svpp_ceremony_durations.py markdown -->"
END = "<!-- END DERIVED svpp_ceremony_durations.py -->"
PHASES = ["build", "tests", "family", "mirror", "rekey", "final"]
COLUMNS = ["release", "lane_jobs", "lane_probe", "start", "whole_s"] + [f"{p}_s" for p in PHASES] + ["note"]


class Refused(Exception):
    pass


def clock(seconds):
    minutes = round(int(seconds) / 60)
    hours, rest = divmod(minutes, 60)
    return f"{hours} h {rest:02d} min" if hours else f"{rest} min"


def read_run(scratch):
    path = Path(scratch) / "steps.tsv"
    if not path.is_file():
        raise Refused(f"{path} does not exist: no recorded run")
    rows = [line.rstrip("\n").split("\t") for line in path.read_text().splitlines() if line.strip()]
    rows = [r for r in rows if len(r) >= 6]
    if not rows:
        raise Refused(f"{path} records no step")
    parameters = {}
    side = Path(scratch) / "steps.parameters"
    if side.is_file():
        parameters = dict(l.split("\t", 1) for l in side.read_text().splitlines() if "\t" in l)
    # The whole is the span from the first start to the last end. A stall or a resume stays inside it, because a person waited.
    start = min(int(r[2]) for r in rows)
    end = max(int(r[3]) for r in rows)
    phases = {}
    for phase, _name, began, ended, *_ in rows:
        phases[phase] = phases.get(phase, 0) + int(ended) - int(began)
    return {"start": start, "whole": end - start, "phases": phases, "steps": len(rows),
            "lane_jobs": parameters.get("lane_jobs", "?"), "lane_probe": parameters.get("lane_probe", "?")}


def read_table(root):
    path = Path(root) / TABLE
    if not path.is_file():
        raise Refused(f"{path} does not exist")
    rows = []
    for line in path.read_text().splitlines():
        if not line.strip() or line.startswith(("#", "release\t")):
            continue
        cells = line.split("\t")
        if len(cells) != len(COLUMNS):
            raise Refused(f"{path}: a row has {len(cells)} cells, the table has {len(COLUMNS)}: {line[:80]}")
        rows.append(dict(zip(COLUMNS, cells)))
    if not rows:
        raise Refused(f"{path} holds no run")
    return rows


def cmd_read(scratch):
    run = read_run(scratch)
    for phase in PHASES:
        if phase in run["phases"]:
            print(f"  {phase:7s} {clock(run['phases'][phase])}")
    print(f"CEREMONY-DURATION: whole={clock(run['whole'])} whole_s={run['whole']} steps={run['steps']} "
          f"lane_jobs={run['lane_jobs']} lane_probe={run['lane_probe']}")
    return 0


def cmd_record(root, scratch, release, note, readings=True):
    """One command records a chain twice: its durations here, and the digests of the readings it left in the release
    record (scripts/sv_rekey_movers.py record), which is what the NEXT chain's before-copy is held to. The readings go
    first: if they cannot be recorded, no durations row is written either, so a chain is never half recorded."""
    run = read_run(scratch)
    rows = read_table(root)
    if any(r["release"] == release for r in rows):
        raise Refused(f"{release} already has a row")
    if readings:
        import subprocess
        done = subprocess.run([sys.executable, str(Path(__file__).resolve().parent / "sv_rekey_movers.py"), "--root", str(root),
                               "record", "--release", release], capture_output=True, text=True)
        if done.returncode != 0:
            raise Refused(f"the readings {release} left could not be recorded, so no row is written here either: "
                          f"{(done.stdout + done.stderr).strip()[-300:]}")
        print(done.stdout.strip())
    import datetime
    start = datetime.datetime.fromtimestamp(run["start"]).strftime("%Y-%m-%d %H:%M")
    cells = [release, run["lane_jobs"], run["lane_probe"], start, str(run["whole"])] + \
            [str(run["phases"].get(p, 0)) for p in PHASES] + [note]
    with open(Path(root) / TABLE, "a") as handle:
        handle.write("\t".join(cells) + "\n")
    print(f"CEREMONY-RECORDED: {release} whole={clock(run['whole'])}")
    return 0


def cmd_estimate(root):
    rows = read_table(root)
    last = rows[-1]
    print(f"CEREMONY-ESTIMATE: the last run, {last['release']}, took {clock(last['whole_s'])} whole at lane_jobs={last['lane_jobs']} "
          f"on the {last['lane_probe'].split('/')[2] if '/' in last['lane_probe'] else last['lane_probe']} probe; of that the re-key "
          f"{clock(last['rekey_s'])}. Quote the whole, and name the host's load: the table is a record of runs, not a promise.")
    if last["note"]:
        print(f"  what {last['release']}'s whole holds: {last['note']}")
    for row in rows:
        print(f"  {row['release']:8s} whole {clock(row['whole_s']):>11s}  re-key {clock(row['rekey_s']):>11s}  lane_jobs={row['lane_jobs']}")
    return 0


def render(rows):
    out = [BEGIN, "",
           "| release | whole | build | tests | family | mirror | re-key | final | lane jobs | lane probe | note |",
           "|---|---|---|---|---|---|---|---|---|---|---|"]
    for r in rows:
        probe = r["lane_probe"].split("/")[2] if r["lane_probe"].count("/") >= 2 else r["lane_probe"]
        out.append(f"| `{r['release']}` | {clock(r['whole_s'])} | " + " | ".join(clock(r[f"{p}_s"]) for p in PHASES) +
                   f" | {r['lane_jobs']} | {probe} | {r['note']} |")
    out += ["", END]
    return "\n".join(out)


def cmd_markdown(root):
    print(render(read_table(root)))
    return 0


def cmd_check_book(root):
    text = (Path(root) / BOOK).read_text()
    if BEGIN not in text or END not in text:
        print(f"svpp-ceremony-durations: {BOOK} holds no derived block", file=sys.stderr)
        return 1
    published = text[text.index(BEGIN):text.index(END) + len(END)]
    if published != render(read_table(root)):
        print(f"svpp-ceremony-durations: {BOOK} does not equal the table; re-splice `markdown`", file=sys.stderr)
        return 1
    print("svpp-ceremony-durations: OK (the book's block equals the table)")
    return 0


def self_test(root):
    base = Path(root) / f"rust/target/svpp_durations_selftest.{os.getpid()}"
    shutil.rmtree(base, ignore_errors=True)
    (base / Path(TABLE).parent).mkdir(parents=True)
    (base / Path(BOOK).parent).mkdir(parents=True)
    scratch = base / "s"
    scratch.mkdir()
    passed = failed = 0

    def check(title, condition):
        nonlocal passed, failed
        passed, failed = (passed + 1, failed) if condition else (passed, failed + 1)
        print(f"  {'PASS' if condition else 'FAIL'}  {title}")

    def refused(call):
        try:
            call()
        except Refused:
            return True
        return False

    check("a directory with no run REFUSES", refused(lambda: read_run(scratch)))
    (scratch / "steps.tsv").write_text("build\ta\t100\t160\t0\tok\nrekey\tb\t200\t3800\t0\tok\nrekey\tc\t3800\t3860\t0\taccepted: r\n")
    (scratch / "steps.parameters").write_text("lane_jobs\t3\nlane_probe\trust/target/debug/parseability_probe\n")
    run = read_run(scratch)
    check("the whole is the span, a stall stays inside it", run["whole"] == 3760)
    check("a phase is the sum of its steps", run["phases"] == {"build": 60, "rekey": 3660})
    check("the lane parameters are read", run["lane_jobs"] == "3")
    check("an absent table REFUSES", refused(lambda: read_table(base)))
    (base / TABLE).write_text("release\t" + "\t".join(COLUMNS[1:]) + "\n")
    check("an empty table REFUSES", refused(lambda: read_table(base)))
    (base / TABLE).write_text("release\t" + "\t".join(COLUMNS[1:]) + "\nshort\trow\n")
    check("a row of the wrong width REFUSES", refused(lambda: read_table(base)))
    (base / TABLE).write_text("release\t" + "\t".join(COLUMNS[1:]) + "\n1.0.1\t5\trust/target/debug/parseability_probe\t2026-01-01 00:00\t3600\t1\t1\t1\t1\t1\t1\tn\n")
    check("a chain whose readings cannot be recorded gets no durations row either",
          refused(lambda: cmd_record(base, scratch, "1.0.2", "note")) and len(read_table(base)) == 1)
    cmd_record(base, scratch, "1.0.2", "note", readings=False)
    check("record appends a row", read_table(base)[-1]["whole_s"] == "3760")
    check("a release is recorded once", refused(lambda: cmd_record(base, scratch, "1.0.2", "note", readings=False)))
    (base / BOOK).write_text("before\n" + render(read_table(base)) + "\nafter\n")
    check("the book's block reads current", cmd_check_book(base) == 0)
    (base / BOOK).write_text((base / BOOK).read_text().replace("1.0.2", "1.0.3"))
    check("a book that moved alone is RED", cmd_check_book(base) == 1)
    shutil.rmtree(base, ignore_errors=True)
    print(f"SVPP-CEREMONY-DURATIONS-SELF-TEST: pass={passed} fail={failed}")
    return 1 if failed else 0


def main(argv):
    try:
        if argv[:1] == ["--self-test"]:
            return self_test(ROOT)
        if argv[:1] == ["--check-book"]:
            return cmd_check_book(ROOT)
        if argv[:1] == ["estimate"]:
            return cmd_estimate(ROOT)
        if argv[:1] == ["markdown"]:
            return cmd_markdown(ROOT)
        if len(argv) >= 2 and argv[0] == "read" and argv[1]:
            return cmd_read(argv[1])
        if len(argv) >= 4 and argv[0] == "record" and argv[2] == "--release":
            note = argv[argv.index("--note") + 1] if "--note" in argv else ""
            return cmd_record(ROOT, argv[1], argv[3], note)
    except Refused as refusal:
        print(f"CEREMONY-DURATIONS-REFUSED: {refusal}", file=sys.stderr)
        return 2
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
