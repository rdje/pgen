#!/usr/bin/env python3
"""scripts/sv_rekey_movers.py - a release's SystemVerilog re-key compared against ITS OWN before-copy, and nothing else.

SV-CORPUS-GRAD.13c.2v.28 (2026-11-07). THE FINDING: release 1.0.12's `REKEY-MOVERS: IDENTICAL` was read against the copy
taken before 1.0.11's build, because the comparator was a scratch script cloned from release to release with its baseline
directory as a default. Nothing could notice: a directory of older dumps compares as happily as the right one. The claim
held, by luck (that older copy against today's dumps reads IDENTICAL on all 15 files), and the same clone had three more
ways to pass without comparing anything: no file named, a row too short to key, and a dump that was empty on both sides.

THE RULE: the baseline has no default, and it proves what it is. The readings are local outputs, ignored by git. What Git
holds is the RELEASE RECORD (docs/tasks/artifacts/sv_corpus_grad/svpp_release_readings.tsv): one line per release chain, the
digest of each of the 20 readings that chain left. `snapshot` holds every reading on disk to the record's last line at
HEAD, and `compare` holds every copy to the record's last line at the baseline revision. A copy from any other release
has other wall-clock columns and therefore another digest, and is REFUSED.

WHY A RECORD (REPO-HYGIENE.3, 2026-11-19). Until then the anchor was the tracked REPORTS, which name the readings' digests
in their identity tables. Those reports are outputs a chain writes again, and they left Git on 2026-11-19
(PGEN-REPO-HYGIENE-0008). Nobody had re-pointed this tool: `snapshot` went on printing its line with 3 of 20 readings held
(19 before), and `compare` would have accepted any copy of the other 17. A revision that has no record (any commit before
the record's first) is still read through the reports it tracked, so a deliberate older comparison works as it did; the
verdict line names the anchor it used.

A moved verdict and a moved message are different events. The lane dumps carry the preprocessor's message in a column, and
a release that rewords a message moves it on every row it reaches, so that column is counted apart. Without
--messages-may-move a moved message is a mover like any other.

VERBS
  snapshot <scratch>                 copy every reading into <scratch>/before_dumps with MANIFEST.tsv, on a tree with no
                                     modified tracked file under the readings' directory and whose 20 readings are the
                                     ones the release record at HEAD names (all 20, or REFUSED)
  record --release X                 after a chain: append the release's line to the record (the 20 digests of the live
                                     readings). REFUSED when X has a line, or when no reading moved since the last line
  compare <scratch> <group>...       compare the live readings with that copy; groups: raw, pipeline, tables, all
      [--messages-may-move]          a release that declares it rewords messages: a message-only row is counted, not RED
      [--baseline-rev REV]           read the record at REV instead of HEAD (a read after the release commit, whose own
                                     line is by then the last; or a deliberate comparison with an older copy); the
                                     verdict line names it
      [--declared-movers TABLE]      a release that DECLARES the verdicts it moves (SVPP-EXPANSION.9.3(d) part 3, the reader
                                     switch): TABLE has the columns profile, suite, relpath, stage, tree (the statuses before
                                     and after). A moved row of a pipeline reading, of a pipeline library or of the
                                     re-adjudication table is counted as declared when the table names it with those two
                                     statuses; any other mover is RED, and so is a row the table names for a pipeline
                                     reading that did not move. The verdict is DECLARED-ONLY.
                                     A sixth column, `position`, reading `moved` on a row whose two statuses are equal
                                     (SV-CORPUS-GRAD.13c.2v.52, the third stop of svpp 1.0.21's chain), declares a row whose
                                     VERDICT STANDS and whose refusal stands at another byte of the expanded text: the release
                                     moved text before it (three OpenTitan units, where a formal named in a block comment
                                     is no longer replaced). Such a row of a pipeline reading or of a pipeline library is
                                     declared when its one differing cell is the byte (`furthest`); its message, which
                                     names the source line and column of the refusal, must not move. It excuses no move
                                     of the re-adjudication table, and a row so named that did not move is RED.
  --self-test                        each refusal and each RED shape on a throwaway repository under rust/target

EXIT 0 identical (or only declared message moves); 1 a mover; 2 REFUSED, nothing was compared.
"""
import hashlib
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

CHAR = "stimuli/sv/characterization"
BEFORE = "before_dumps"
MANIFEST = "MANIFEST.tsv"
RECORD = "docs/tasks/artifacts/sv_corpus_grad/svpp_release_readings.tsv"
RECORD_HEADER = (
    "# The readings each svpp / SystemVerilog release chain left under stimuli/sv/characterization/, one line per chain: the\n"
    "# sha256 of each. The readings are local outputs (not in Git); this line is what proves a copy of them is that\n"
    "# release's. Appended by `python3 scripts/sv_rekey_movers.py record --release X` after a chain (the durations table's\n"
    "# `record` calls it); read by its `snapshot` and `compare`. No command can write a past line again.\n"
    "release\trecorded\treadings\n")
REPORT_GLOBS = [f"{CHAR}/*.md", "docs/tasks/artifacts/sv_corpus_grad/*/*.md"]
NAMED_DIGEST = re.compile(r"`(" + re.escape(CHAR) + r"/[A-Za-z0-9_.]+\.tsv)`\s*\|\s*`([0-9a-f]{64})`")

GROUPS = {
    "raw": [f"{stem}{suffix}.tsv" for stem in ("results", "positions") for suffix in ("", "_sv2023", "_v2005")],
    "pipeline": [f"{stem}{suffix}.tsv" for stem in ("pipeline_results", "pipeline_library", "pipeline_library_members")
                 for suffix in ("", "_sv2023", "_sv2023_tolerant")],
    "tables": ["adjudication_manifest.tsv", "adjudication_manifest_sv2023.tsv", "adjudication_manifest_v2005.tsv",
               "pipeline_readjudication.tsv", "store_gate_cache.tsv"],
}
ALL_DUMPS = [name for files in GROUPS.values() for name in files]

# stem: (key columns, ignored columns, message columns). Ignored columns differ on every run and are no reading (a row's
# wall seconds; the memo's binary and instrument digests, which name the bytes that measured it). The longest matching
# stem wins. The memo's columns: lane, suite, relpath (the key), file_sha256, binary_sha256 (4), instrument_sha256 (5),
# verdict, names, forms. Column 5 was compared until SV-CORPUS-GRAD.13c.2v.65: svpp 1.0.25's chain edited the two
# instruments and stopped on 108 memo rows whose verdict, names and forms were all identical.
SPEC = {
    "results": ((0, 2), (), ()),
    "positions": ((0, 1), (), ()),
    "pipeline_results": ((0, 2), (3,), (6,)),
    "pipeline_library": ((0, 2), (4,), (7,)),
    "pipeline_library_members": ((0, 1, 2), (), ()),
    "adjudication_manifest": ((0, 1), (), ()),
    "pipeline_readjudication": ((0, 1), (), (9,)),
    "store_gate_cache": ((0, 1, 2), (4, 5), ()),
}


class Refused(Exception):
    pass


def spec_of(name):
    stem = name.rsplit(".", 1)[0]
    for key in sorted(SPEC, key=len, reverse=True):
        if stem == key or stem.startswith(key + "_"):
            return SPEC[key]
    raise Refused(f"no comparison spec for {name}")


def sha256(path):
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def git(root, *args):
    done = subprocess.run(["git", *args], cwd=root, capture_output=True, text=True)
    return done.returncode, done.stdout


def parse_record(text, where):
    """[(release, recorded, {reading: digest})] of a release record's text; REFUSED on a line it cannot read."""
    rows = []
    for number, line in enumerate(text.splitlines(), 1):
        if not line.strip() or line.startswith("#") or line.startswith("release\t"):
            continue
        cells = line.split("\t")
        pairs = dict(pair.split("=", 1) for pair in cells[2].split(" ") if "=" in pair) if len(cells) == 3 else {}
        if len(cells) != 3 or not cells[0] or not pairs or any(not re.fullmatch(r"[0-9a-f]{64}", d) for d in pairs.values()):
            raise Refused(f"{where} line {number} is not `release<TAB>date<TAB>name=sha256 ...`")
        rows.append((cells[0], cells[1], pairs))
    return rows


def named_digests(root, rev):
    """({file name: {digest, ...}}, anchor) at `rev`. The anchor is the release record's LAST line there (`record:<release>`,
    one digest per reading). A revision with no record is read through the reports it tracked (`reports`): every digest a
    report's identity table names, the anchor of every release before 2026-11-19."""
    rc, out = git(root, "show", f"{rev}:{RECORD}")
    if rc == 0:
        rows = parse_record(out, f"{RECORD} at {rev}")
        if not rows:
            raise Refused(f"{RECORD} at {rev} holds no release")
        release, _, digests = rows[-1]
        return {name: {digest} for name, digest in digests.items()}, f"record:{release}"
    rc, out = git(root, "grep", "-h", "-E", r"`stimuli/sv/characterization/[A-Za-z0-9_.]+\.tsv` *\| *`[0-9a-f]{64}`",
                  rev, "--", *REPORT_GLOBS)
    if rc not in (0, 1):
        raise Refused(f"git cannot read the reports at {rev}")
    named = {}
    for line in out.splitlines():
        for path, digest in NAMED_DIGEST.findall(line):
            named.setdefault(path.rsplit("/", 1)[1], set()).add(digest)
    return named, "reports"


def record(root, release):
    """Append the release's line: the digest of every live reading."""
    if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]*", release or ""):
        raise Refused(f"a release id is letters, digits, dots, dashes and underscores: {release!r}")
    char, path = root / CHAR, root / RECORD
    missing = [name for name in ALL_DUMPS if not (char / name).is_file()]
    if missing:
        raise Refused(f"no such reading: {missing[0]} (and {len(missing) - 1} more)")
    rows = parse_record(path.read_text(), RECORD) if path.is_file() else []
    if any(row[0] == release for row in rows):
        raise Refused(f"release {release} already has a line in {RECORD}")
    digests = {name: sha256(char / name) for name in sorted(ALL_DUMPS)}
    if rows and rows[-1][2] == digests:
        raise Refused(f"every reading is byte-equal to the ones release {rows[-1][0]} left: no chain ran since, nothing to record")
    import datetime
    line = f"{release}\t{datetime.date.today().isoformat()}\t" + " ".join(f"{name}={digest}" for name, digest in digests.items()) + "\n"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text((path.read_text() if path.is_file() else RECORD_HEADER) + line)
    print(f"REKEY-RECORD: release={release} readings={len(digests)} -> {RECORD}")


def snapshot(root, scratch):
    char = root / CHAR
    rc, out = git(root, "status", "--porcelain", "--", CHAR)
    if rc != 0 or out.strip():
        raise Refused(f"a tracked file under {CHAR} is modified, or a file there is neither tracked nor ignored: take the "
                      f"copy from a committed tree")
    rc, head = git(root, "rev-parse", "HEAD")
    if rc != 0:
        raise Refused("no HEAD")
    head = head.strip()
    before = scratch / BEFORE
    manifest = before / MANIFEST
    if manifest.exists():
        taken_at = next((l.split("\t", 1)[1] for l in manifest.read_text().splitlines() if l.startswith("# commit\t")), "")
        if taken_at != head:
            raise Refused(f"{manifest} was taken at {taken_at[:12]}, HEAD is {head[:12]}: a scratch directory name is not "
                          "a fresh directory, use another one")
    missing = [name for name in ALL_DUMPS if not (char / name).is_file()]
    if missing:
        raise Refused(f"no such reading: {missing[0]} (and {len(missing) - 1} more)")
    named, anchor = named_digests(root, "HEAD")
    if anchor.startswith("record:"):
        # the record names EVERY reading: one it does not name, or names with another digest, is not that release's
        unnamed = [name for name in ALL_DUMPS if name not in named]
        if unnamed:
            raise Refused(f"the release record at HEAD ({anchor[7:]}) names no digest for {', '.join(unnamed[:3])} "
                          f"({len(unnamed)} of {len(ALL_DUMPS)})")
    stale = [name for name in ALL_DUMPS if name in named and named[name] != {sha256(char / name)}]
    if stale:
        what = (f"the release record at HEAD names (release {anchor[7:]}): a lane ran since that release, or its line was "
                f"never recorded (`record --release X` after a chain)") if anchor.startswith("record:") else "the reports at HEAD name"
        raise Refused(f"the reading on disk is not what {what}: {', '.join(stale[:3])} ({len(stale)} of {len(ALL_DUMPS)})")
    before.mkdir(parents=True, exist_ok=True)
    rows = []
    for name in ALL_DUMPS:
        shutil.copyfile(char / name, before / name)
        rows.append(f"{name}\t{sha256(before / name)}")
    manifest.write_text(f"# commit\t{head}\n# anchor\t{anchor}\n" + "\n".join(rows) + "\n")
    print(f"REKEY-SNAPSHOT: files={len(rows)} held={sum(name in named for name in ALL_DUMPS)} anchor={anchor} "
          f"commit={head[:12]} -> {before}")


def read_manifest(scratch):
    manifest = scratch / BEFORE / MANIFEST
    if not manifest.is_file():
        raise Refused(f"{manifest} does not exist: a copy this tool did not take names no release")
    commit = ""
    digests = {}
    for line in manifest.read_text().splitlines():
        if line.startswith("# commit\t"):
            commit = line.split("\t", 1)[1]
        elif line and not line.startswith("#"):
            name, digest = line.split("\t", 1)
            digests[name] = digest
    if not commit or not digests:
        raise Refused(f"{manifest} names no commit or no file")
    return commit, digests


def hold_the_baseline(root, scratch, names, rev):
    commit, digests = read_manifest(scratch)
    named, anchor = named_digests(root, rev)
    checked = 0
    for name in names:
        copy = scratch / BEFORE / name
        if name not in digests or not copy.is_file():
            raise Refused(f"{name} is not in the copy at {scratch / BEFORE}")
        actual = sha256(copy)
        if actual != digests[name]:
            raise Refused(f"{copy} no longer matches its manifest")
        if name in named:
            if actual not in named[name]:
                raise Refused(f"{copy} is not the {name} the {'release record' if anchor.startswith('record:') else 'reports'} "
                              f"at {rev} name{'s' if anchor.startswith('record:') else ''}: it is another release's copy "
                              f"(taken at {commit[:12]}). A deliberate comparison names its revision with --baseline-rev")
            checked += 1
        elif anchor.startswith("record:"):
            raise Refused(f"the release record at {rev} ({anchor[7:]}) names no digest for {name}: the copy cannot be held to it")
    return commit, checked, anchor


def rows_of(path, keys, ignored):
    out, malformed = {}, 0
    skip = set(keys) | set(ignored)
    with open(path, encoding="utf-8", errors="replace") as handle:
        for line in handle:
            if not line.strip() or line.startswith(("suite\t", "lane\t", "#")):
                continue
            cells = line.rstrip("\n").split("\t")
            if len(cells) <= max(keys):
                malformed += 1
                continue
            key = tuple(cells[i] for i in keys)
            value = tuple((j, cell) for j, cell in enumerate(cells) if j not in skip)
            out[key] = out.get(key, ()) + (value,)
    return out, malformed


def compare_one(before_path, after_path, name):
    keys, ignored, message = spec_of(name)
    before, bad_before = rows_of(before_path, keys, ignored)
    after, bad_after = rows_of(after_path, keys, ignored)
    strip = lambda value: tuple(tuple(cell for cell in row if cell[0] not in message) for row in value)
    moved = sorted(k for k in after if k in before and strip(after[k]) != strip(before[k]))
    message_only = sorted(k for k in after if k in before and after[k] != before[k] and strip(after[k]) == strip(before[k]))
    return {
        "before": before, "after": after, "moved": moved, "message_only": message_only,
        "added": len(set(after) - set(before)), "lost": len(set(before) - set(after)),
        "malformed": bad_before + bad_after,
    }


def message_of(rows, column):
    return next((cell for row in rows for j, cell in row if j == column), "")


PROFILE_OF_SUFFIX = {"": "sv_2017", "_sv2023": "sv_2023", "_sv2023_tolerant": "sv_2023_tolerant"}
# The column that holds the byte of the EXPANDED text at which the parser's refusal stands (`furthest`), per reading.
POSITION_COLUMN = {"pipeline_results": 5, "pipeline_library": 6}


def read_declared(path):
    """{profile: {(suite, relpath): (status before, status after, kind)}} from a movers table; REFUSED when it holds no row.

    kind is "verdict", or "position" for a row whose `position` cell reads `moved`: its verdict stands and its refusal
    stands at another byte of the expanded text (declared_split)."""
    if not path.is_file():
        raise Refused(f"no declared-movers table at {path}")
    header, table = None, {}
    for line in path.read_text(encoding="utf-8").split("\n"):
        if not line.strip() or line.startswith("#"):
            continue
        cells = line.split("\t")
        if header is None:
            header = cells
            if any(column not in header for column in ("profile", "suite", "relpath", "stage", "tree")):
                raise Refused(f"{path} has no columns profile, suite, relpath, stage, tree")
            continue
        row = dict(zip(header, cells))
        position = (row.get("position") or "").strip()
        if position not in ("", "moved"):
            raise Refused(f"{path}: the position cell of {row['relpath']} reads {position!r}; it is empty or `moved`")
        if position and row["stage"] != row["tree"]:
            raise Refused(f"{path}: {row['relpath']} is named with two statuses and a moved position: a row whose verdict "
                          f"moves is declared by its statuses alone")
        table.setdefault(row["profile"], {})[(row["suite"], row["relpath"])] = (row["stage"], row["tree"], "position" if position else "verdict")
    if not table:
        raise Refused(f"{path} declares no mover")
    return table


def declared_split(name, result, declared):
    """(declared movers, undeclared movers, declared rows that did not move) for one compared file."""
    stem = name.rsplit(".", 1)[0]
    if stem.startswith("pipeline_library_members") or not stem.startswith(("pipeline_results", "pipeline_library", "pipeline_readjudication")):
        return [], result["moved"], []
    # A table row whose two statuses are equal names a row both readers refuse: no verdict moves, and the re-adjudication's
    # LANDING of the refusal does (it is read from the message). Such a row is a mover of that table alone, and only by its
    # landing column; in a lane it is no mover, and not one that failed to move.
    # A table row that declares a moved POSITION names a lane row (or a library unit) whose verdict stands: the one cell
    # that differs is the byte of the expanded text at which the refusal stands. The message is a cell like any other
    # here (it names the source line and column, and text moved before a refusal does not move those), so a row whose
    # message moved as well is no position mover. In the re-adjudication table such a row declares nothing.
    if stem.startswith("pipeline_readjudication"):
        profile, status_column, by_path, landing_column, position_column = "sv_2017", 4, False, 5, None
    else:
        reading = "pipeline_results" if stem.startswith("pipeline_results") else "pipeline_library"
        profile, status_column, by_path, landing_column = PROFILE_OF_SUFFIX.get(stem[len(reading):]), 1, True, None
        position_column = POSITION_COLUMN[reading]
    rows = declared.get(profile, {})

    def named(key):
        """The table's row for a compared key: (suite, relpath) as is, or a repository path ending in the relpath."""
        if not by_path:
            return (key[0], key[1]) if (key[0], key[1]) in rows else None
        return next((row for row in rows if row[0] == key[0] and (key[-1] == row[1] or key[-1].endswith("/" + row[1]))), None)

    def cell(value, column):
        return next((c for row in value for j, c in row if j == column), "")

    def status(value):
        return cell(value, status_column)

    def differing_columns(before, after):
        """The columns in which a key's one row differs; None where the key has several rows, or rows of other cells."""
        if len(before) != 1 or len(after) != 1 or [j for j, _ in before[0]] != [j for j, _ in after[0]]:
            return None
        return {j for (j, was), (_, now) in zip(before[0], after[0]) if was != now}

    def as_declared(key, row):
        before, after = result["before"][key], result["after"][key]
        statuses = (status(before), status(after))
        if statuses != rows[row][:2]:
            return False
        if rows[row][2] == "position":
            return position_column is not None and differing_columns(before, after) == {position_column}
        if statuses[0] != statuses[1]:
            return True
        return landing_column is not None and cell(before, landing_column) != cell(after, landing_column)

    seen, ok, undeclared = set(), [], []
    for key in result["moved"]:
        row = named(key)
        if row is not None and as_declared(key, row):
            ok.append(key)
            seen.add(row)
        else:
            undeclared.append(key)
    missing = (sorted(r for r in set(rows) - seen if rows[r][0] != rows[r][1] or rows[r][2] == "position")
               if stem.startswith("pipeline_results") else [])
    return ok, undeclared, missing


def compare(root, scratch, group_names, messages_may_move, rev, declared=None):
    if not group_names:
        raise Refused("no group named: comparing nothing is not IDENTICAL (groups: raw, pipeline, tables, all)")
    names = []
    for group in group_names:
        if group == "all":
            names += ALL_DUMPS
        elif group in GROUPS:
            names += GROUPS[group]
        else:
            raise Refused(f"no group {group!r} (groups: raw, pipeline, tables, all)")
    names = list(dict.fromkeys(names))
    missing = [name for name in names if not (root / CHAR / name).is_file()]
    if missing:
        raise Refused(f"no live reading {missing[0]}")
    commit, held, anchor = hold_the_baseline(root, scratch, names, rev)
    bad = rows_total = messages_moved = declared_total = 0
    samples = []
    for name in names:
        result = compare_one(scratch / BEFORE / name, root / CHAR / name, name)
        size = max(len(result["before"]), len(result["after"]))
        rows_total += size
        empty = 1 if size == 0 else 0
        ok, undeclared, missing = declared_split(name, result, declared) if declared is not None else ([], result["moved"], [])
        declared_total += len(ok)
        bad += len(undeclared) + len(missing) + result["added"] + result["lost"] + result["malformed"] + empty
        messages_moved += len(result["message_only"])
        print(f"REKEY-MOVERS[{name}] rows_before={len(result['before'])} rows_after={len(result['after'])} "
              f"moved={len(result['moved'])} message_only={len(result['message_only'])} added={result['added']} "
              f"lost={result['lost']} malformed={result['malformed']}"
              + (f" declared={len(ok)} undeclared={len(undeclared)} declared_not_moved={len(missing)}" if declared is not None else "")
              + (" COMPARED-NOTHING" if empty else ""))
        for key in undeclared[:10]:
            print("  MOVED", key, str(result["before"][key])[:120], "->", str(result["after"][key])[:120])
        for row in missing[:10]:
            print("  DECLARED-NOT-MOVED", row)
        column = spec_of(name)[2]
        for key in result["message_only"]:
            if column and len(samples) < 12:
                samples.append((key, message_of(result["before"][key], column[0]), message_of(result["after"][key], column[0])))
    if not messages_may_move:
        bad += messages_moved
    for key, was, now in samples[:12]:
        print("  MESSAGE", key[-1], "\n    was:", was[:220], "\n    now:", now[:220])
    against = f"files={len(names)} rows={rows_total} digests_held={held} baseline={commit[:12]} rev={rev} anchor={anchor}"
    if bad:
        print(f"REKEY-MOVERS: MOVED {bad} {against}")
        return 1
    if declared_total:
        print(f"REKEY-MOVERS: DECLARED-ONLY declared={declared_total} messages_moved={messages_moved} {against}")
        return 0
    if messages_moved:
        print(f"REKEY-MOVERS: VERDICTS-IDENTICAL messages_moved={messages_moved} {against}")
        return 0
    print(f"REKEY-MOVERS: IDENTICAL {against}")
    return 0


def self_test(tool_root):
    base = tool_root / f"rust/target/sv_rekey_movers_selftest.{os.getpid()}"
    shutil.rmtree(base, ignore_errors=True)
    root = base / "repo"
    (root / CHAR).mkdir(parents=True)
    git_env = ["-c", "user.name=selftest", "-c", "user.email=selftest@invalid", "-c", "commit.gpgsign=false"]

    def run(*args):
        done = subprocess.run([sys.executable, str(Path(__file__).resolve()), "--root", str(root), *args],
                              capture_output=True, text=True)
        return done.returncode, done.stdout + done.stderr

    def write_readings(run_seconds):
        for name in ALL_DUMPS:
            if name.startswith("pipeline_results"):
                body = (f"s\tpass\ta.sv\t{run_seconds}\t0\t\t\ns\tpp_fail\tb.sv\t{run_seconds}\t3\t\tIEEE 1800-2017 reason\n"
                        f"s\tfail\tc.sv\t{run_seconds}\t1\t500\tinc.svh:3:4\n")
            elif name.startswith("store_gate_cache"):
                body = ("lane\tsuite\trelpath\tfile_sha256\tbinary_sha256\tinstrument_sha256\tverdict\tnames\tforms\n"
                        f"inst\ts\ta.sv\tf\tbin{run_seconds}\tinstr{run_seconds}\tverdict\tn\tfo\n")
            else:
                body = "s\tpass\ta.sv\tc3\tc4\tc5\tc6\tc7\tc8\tc9\n"
            (root / CHAR / name).write_text(body)

    def commit_report(message):
        """The anchor of every release before 2026-11-19: a tracked report whose identity table names each digest."""
        lines = [f"| x | `{CHAR}/{n}` | `{sha256(root / CHAR / n)}` |" for n in ALL_DUMPS]
        (root / CHAR / "report.md").write_text("\n".join(lines) + "\n")
        git(root, "add", ".")
        git(root, *git_env, "commit", "-q", "-m", message)

    def commit_record(release, message):
        """A release since then: the tool's own `record`, then the commit that carries the record's new line."""
        rc, text = run("record", "--release", release)
        if rc != 0:
            raise SystemExit(f"self-test setup: record --release {release} failed: {text}")
        git(root, "add", "-A")
        git(root, *git_env, "commit", "-q", "-m", message)

    subprocess.run(["git", "init", "-q", str(root)], check=True)
    # As in this repository: every reading is a local output, ignored by git; Git holds the release record, and beside the
    # readings one table kept by hand.
    (root / ".gitignore").write_text("".join(f"{CHAR}/{n}\n" for n in ALL_DUMPS))
    (root / CHAR / "hand_table.tsv").write_text("suite\trelpath\tdisposition\n")
    write_readings(1)
    commit_report("the last release before the record")
    legacy_rev = git(root, "rev-parse", "HEAD")[1].strip()
    legacy = base / "svppLEGACY"
    old = base / "svppOLD"
    new = base / "svppNEW"

    passed = failed = 0

    def check(title, got, want_rc, want_text):
        nonlocal passed, failed
        rc, text = got
        if rc == want_rc and want_text in text:
            passed += 1
            print(f"  PASS  {title}")
        else:
            failed += 1
            print(f"  FAIL  {title}: rc={rc} (wanted {want_rc}), {want_text!r} not in: {text[:300]}")

    def live(path_name, old_text, new_text):
        path = root / CHAR / path_name
        kept = path.read_text()
        path.write_text(kept.replace(old_text, new_text))
        return path, kept

    check("a revision with no record is read through the reports it tracked", run("snapshot", str(legacy)), 0, "anchor=reports")
    commit_record("r1", "the first recorded release")
    check("snapshot takes every reading and holds each to the record", run("snapshot", str(old)), 0,
          f"files={len(ALL_DUMPS)} held={len(ALL_DUMPS)} anchor=record:r1")
    check("no group named REFUSES (comparing nothing is not IDENTICAL)", run("compare", str(old)), 2, "no group named")
    check("a directory with no manifest REFUSES", run("compare", str(base / "nothing"), "all"), 2, "does not exist")
    check("the same readings read IDENTICAL, and the line names its anchor", run("compare", str(old), "all"), 0,
          f"digests_held={len(ALL_DUMPS)}")
    check("a release recorded twice REFUSES", run("record", "--release", "r1"), 2, "already has a line")
    check("a record when no reading moved REFUSES", run("record", "--release", "r1b"), 2, "nothing to record")
    check("a release id with a tab or a space REFUSES", run("record", "--release", "r 2"), 2, "a release id is")

    # The 1.0.12 case: a later release moved the readings and recorded its line, and this copy is from before it.
    write_readings(2)
    commit_record("r2", "the next release")
    check("another release's copy REFUSES (the 1.0.12 case)", run("compare", str(old), "all"), 2, "another release's copy")
    check("a deliberate older comparison names its revision", run("compare", str(old), "all", "--baseline-rev", "HEAD~1"),
          0, "rev=HEAD~1 anchor=record:r1")
    check("a copy taken under the reports is held to them at its own revision",
          run("compare", str(legacy), "all", "--baseline-rev", legacy_rev), 0, "anchor=reports")
    check("snapshot into a used directory at another commit REFUSES", run("snapshot", str(old)), 2, "not a fresh directory")
    check("the right copy of this release reads IDENTICAL", (run("snapshot", str(new)), run("compare", str(new), "all"))[1],
          0, "REKEY-MOVERS: IDENTICAL")

    # A reading that is not what the record names cannot be copied: a lane ran since the release, or its line is missing.
    path, kept = live("results.tsv", "pass", "pass")
    path.write_text(kept + "s\tpass\tz.sv\n")
    check("a reading the record does not name REFUSES at snapshot", run("snapshot", str(base / "other")), 2,
          "not what the release record at HEAD names (release r2)")
    path.write_text(kept)
    # ...and that holds for EVERY reading: the memo was named by no report, so the old anchor never held it.
    path = root / CHAR / "store_gate_cache.tsv"
    kept = path.read_text()
    path.write_text(kept + "moved\n")
    check("a moved memo, which no report ever named, REFUSES at snapshot", run("snapshot", str(base / "other")), 2,
          "store_gate_cache.tsv")
    path.write_text(kept)
    # A line of the record that lacks a reading holds nothing for it: REFUSED, never "held=19".
    record_path = root / RECORD
    kept = record_path.read_text()
    lines = kept.rstrip("\n").split("\n")
    lines[-1] = " ".join(cell for cell in lines[-1].split(" ") if not cell.startswith("positions.tsv="))
    record_path.write_text("\n".join(lines) + "\n")
    git(root, "add", "-A")
    git(root, *git_env, "commit", "-q", "-m", "a record line that lacks a reading")
    check("a record line that names no digest for a reading REFUSES at snapshot", run("snapshot", str(base / "other")), 2,
          "names no digest for positions.tsv")
    check("...and at compare", run("compare", str(new), "raw"), 2, "names no digest for positions.tsv")
    record_path.write_text(kept)
    git(root, "add", "-A")
    git(root, *git_env, "commit", "-q", "-m", "the record restored")
    check("the restored record holds the copy again (read at its own commit)", run("compare", str(new), "all"), 0,
          "REKEY-MOVERS: IDENTICAL")

    # A modified tracked file beside the readings means the tree is not a committed one.
    hand = root / CHAR / "hand_table.tsv"
    kept = hand.read_text()
    hand.write_text(kept + "s\tx.sv\tedited\n")
    check("a modified tracked file beside the readings REFUSES at snapshot", run("snapshot", str(base / "other")), 2,
          "take the copy from a committed tree")
    hand.write_text(kept)

    path, kept = live("results.tsv", "pass", "fail")
    check("a moved verdict is RED", run("compare", str(new), "raw"), 1, "MOVED")
    path.write_text(kept)
    path, kept = live("results.tsv", "a.sv", "b.sv")
    check("a lost and an added row are RED", run("compare", str(new), "raw"), 1, "added=1 lost=1")
    path.write_text(kept)
    path.write_text(kept + "tooshort\n")
    check("a row too short to key is RED", run("compare", str(new), "raw"), 1, "malformed=1")
    path.write_text(kept)
    path.write_text("")
    check("a reading that went empty is RED", run("compare", str(new), "raw"), 1, "lost=1")
    path.write_text(kept)

    path, kept = live("pipeline_results.tsv", "IEEE 1800-2017 reason", "IEEE 1800-2023 reason")
    check("a moved message is RED unless the release declares it", run("compare", str(new), "pipeline"), 1, "message_only=1")
    check("a declared message move is counted", run("compare", str(new), "pipeline", "--messages-may-move"), 0,
          "VERDICTS-IDENTICAL messages_moved=1")
    path.write_text(kept)
    path, kept = live("pipeline_results.tsv", "pp_fail", "pass")
    check("a declared message move does not excuse a moved verdict", run("compare", str(new), "pipeline", "--messages-may-move"),
          1, "MOVED")
    path.write_text(kept)
    path, kept = live("pipeline_results.tsv", "\t2\t", "\t99\t")
    check("a row's wall seconds are no reading", run("compare", str(new), "pipeline"), 0, "REKEY-MOVERS: IDENTICAL")
    path.write_text(kept)
    # the memo's two digests name the bytes that measured a row; its verdict, names and forms are the reading
    path, kept = live("store_gate_cache.tsv", "\tinstr", "\tinstrZ")
    check("the memo's instrument digest is no reading", run("compare", str(new), "tables"), 0, "REKEY-MOVERS: IDENTICAL")
    path.write_text(kept)
    for column, old_text, new_text in (("verdict", "\tverdict\t", "\tother\t"), ("names", "\tn\tfo", "\tnx\tfo"),
                                       ("forms", "\tfo\n", "\tfx\n")):
        path, kept = live("store_gate_cache.tsv", old_text, new_text)
        check(f"a memo row whose {column} moved is MOVED", run("compare", str(new), "tables"), 1, "MOVED")
        path.write_text(kept)

    # a release that declares its movers (the reader switch)
    table = base / "movers.tsv"
    head = "# derived\nprofile\tsuite\trelpath\tstage\ttree\tclass\n"
    table.write_text(head + "sv_2017\ts\ta.sv\tpass\tpp_fail\tc\n")
    path, kept = live("pipeline_results.tsv", "s\tpass\ta.sv", "s\tpp_fail\ta.sv")
    check("a mover the table names with its two statuses is DECLARED", run("compare", str(new), "pipeline", "--declared-movers", str(table)),
          0, "REKEY-MOVERS: DECLARED-ONLY declared=1")
    check("the same mover without the table is RED", run("compare", str(new), "pipeline"), 1, "MOVED")
    table.write_text(head + "sv_2017\ts\ta.sv\tfail\tpp_fail\tc\n")
    check("a mover the table names with other statuses is RED", run("compare", str(new), "pipeline", "--declared-movers", str(table)),
          1, "undeclared=1")
    table.write_text(head + "sv_2023\ts\ta.sv\tpass\tpp_fail\tc\n")
    check("a mover the table names under another profile is RED", run("compare", str(new), "pipeline", "--declared-movers", str(table)),
          1, "undeclared=1")
    path.write_text(kept)
    table.write_text(head + "sv_2017\ts\ta.sv\tpass\tpp_fail\tc\n")
    check("a declared row that did not move is RED", run("compare", str(new), "pipeline", "--declared-movers", str(table)),
          1, "declared_not_moved=1")
    check("a table that is absent REFUSES", run("compare", str(new), "pipeline", "--declared-movers", str(base / "none.tsv")),
          2, "no declared-movers table")
    table.write_text(head)
    check("a table that declares nothing REFUSES", run("compare", str(new), "pipeline", "--declared-movers", str(table)), 2,
          "declares no mover")

    # a row both readers refuse: its statuses are equal in the table, and the re-adjudication's landing of it moves
    # (the fixture's re-adjudication row is keyed (s, pass), its status column holds c4 and its landing column c5)
    table.write_text(head + "sv_2017\ts\tpass\tc4\tc4\tboth_refuse_context_to_engine\n")
    check("a row declared with equal statuses is no lane mover, and not one that failed to move",
          run("compare", str(new), "pipeline", "--declared-movers", str(table)), 0, "declared_not_moved=0")
    path, kept = live("pipeline_readjudication.tsv", "c4\tc5", "c4\tc5x")
    check("a re-adjudication row refused alike whose landing moved, named with equal statuses, is DECLARED",
          run("compare", str(new), "tables", "--declared-movers", str(table)), 0, "REKEY-MOVERS: DECLARED-ONLY declared=1")
    check("the same row without the table is RED", run("compare", str(new), "tables"), 1, "MOVED")
    path.write_text(kept)
    path, kept = live("pipeline_readjudication.tsv", "c5\tc6", "c5\tc6x")
    check("a row declared with equal statuses that moved elsewhere than its landing is RED",
          run("compare", str(new), "tables", "--declared-movers", str(table)), 1, "undeclared=1")
    path.write_text(kept)

    # a release that moves text BEFORE a refusal: the verdict stands, the byte of the expanded text moves (svpp 1.0.21)
    wide = "# derived\nprofile\tsuite\trelpath\tstage\ttree\tclass\tposition\n"
    table.write_text(wide + "sv_2017\ts\tc.sv\tfail\tfail\tc\tmoved\n")
    path, kept = live("pipeline_results.tsv", "\t500\tinc.svh:3:4", "\t490\tinc.svh:3:4")
    check("a refusal that stands at another byte, named with a moved position, is DECLARED",
          run("compare", str(new), "pipeline", "--declared-movers", str(table)), 0, "REKEY-MOVERS: DECLARED-ONLY declared=1")
    check("the same row without the table is RED", run("compare", str(new), "pipeline"), 1, "MOVED")
    table.write_text(head + "sv_2017\ts\tc.sv\tfail\tfail\tc\n")
    check("the same row named with equal statuses and no position is RED", run("compare", str(new), "pipeline", "--declared-movers", str(table)),
          1, "undeclared=1")
    table.write_text(wide + "sv_2023\ts\tc.sv\tfail\tfail\tc\tmoved\n")
    check("a moved position named under another profile is RED",
          run("compare", str(new), "pipeline", "--declared-movers", str(table)), 1, "undeclared=1 declared_not_moved=0")
    path.write_text(kept)
    table.write_text(wide + "sv_2017\ts\tc.sv\tfail\tfail\tc\tmoved\n")
    check("a row named with a moved position that did not move is RED", run("compare", str(new), "pipeline", "--declared-movers", str(table)),
          1, "declared_not_moved=1")
    path, kept = live("pipeline_results.tsv", "\t500\tinc.svh:3:4", "\t490\tinc.svh:9:1")
    check("a moved position does not excuse a refusal at another source line",
          run("compare", str(new), "pipeline", "--declared-movers", str(table), "--messages-may-move"), 1, "undeclared=1")
    path.write_text(kept)
    path, kept = live("pipeline_results.tsv", "s\tfail\tc.sv", "s\tpass\tc.sv")
    check("a moved position does not excuse a moved verdict", run("compare", str(new), "pipeline", "--declared-movers", str(table)),
          1, "undeclared=1")
    path.write_text(kept)
    table.write_text(wide + "sv_2017\ts\ta.sv\tpass\tpass\tc\tmoved\n")
    path, kept = live("pipeline_library.tsv", "c5\tc6", "c5\tc6x")
    check("a library unit whose refusal stands at another byte is DECLARED, and its lane row that did not move is RED",
          run("compare", str(new), "pipeline", "--declared-movers", str(table)), 1, "declared=1 undeclared=0 declared_not_moved=0")
    path.write_text(kept)
    path, kept = live("pipeline_library.tsv", "c5\tc6", "c5x\tc6x")
    check("a library unit that moved in another cell as well is RED", run("compare", str(new), "pipeline", "--declared-movers", str(table)),
          1, "undeclared=1")
    path.write_text(kept)
    path, kept = live("pipeline_readjudication.tsv", "c4\tc5", "c4\tc5x")
    table.write_text(wide + "sv_2017\ts\tpass\tc4\tc4\tc\tmoved\n")
    check("a moved position excuses no move of the re-adjudication table", run("compare", str(new), "tables", "--declared-movers", str(table)),
          1, "undeclared=1")
    path.write_text(kept)
    table.write_text(wide + "sv_2017\ts\tc.sv\tfail\tfail\tc\tshifted\n")
    check("a position cell that reads anything else REFUSES", run("compare", str(new), "pipeline", "--declared-movers", str(table)),
          2, "it is empty or `moved`")
    table.write_text(wide + "sv_2017\ts\tc.sv\tfail\tpp_fail\tc\tmoved\n")
    check("a moved position on a row named with two statuses REFUSES", run("compare", str(new), "pipeline", "--declared-movers", str(table)),
          2, "declared by its statuses alone")

    copy = new / BEFORE / "results.tsv"
    kept = copy.read_text()
    copy.write_text(kept + "tampered\n")
    check("a copy that no longer matches its manifest REFUSES", run("compare", str(new), "raw"), 2, "no longer matches")
    copy.write_text(kept)

    shutil.rmtree(base, ignore_errors=True)
    print(f"SV-REKEY-MOVERS-SELF-TEST: pass={passed} fail={failed}")
    return 1 if failed else 0


def main(argv):
    root = Path(__file__).resolve().parent.parent
    if argv[:1] == ["--root"]:
        root = Path(argv[1])
        argv = argv[2:]
    if argv[:1] == ["--self-test"]:
        return self_test(root)
    messages_may_move = "--messages-may-move" in argv
    argv = [a for a in argv if a != "--messages-may-move"]
    rev = "HEAD"
    if "--baseline-rev" in argv:
        at = argv.index("--baseline-rev")
        rev = argv[at + 1]
        del argv[at:at + 2]
    declared_path = None
    if "--declared-movers" in argv:
        at = argv.index("--declared-movers")
        declared_path = Path(argv[at + 1]) if os.path.isabs(argv[at + 1]) else root / argv[at + 1]
        del argv[at:at + 2]
    try:
        if len(argv) >= 2 and argv[0] == "snapshot":
            snapshot(root, Path(argv[1]) if os.path.isabs(argv[1]) else root / argv[1])
            return 0
        if len(argv) == 3 and argv[0] == "record" and argv[1] == "--release":
            record(root, argv[2])
            return 0
        if len(argv) >= 2 and argv[0] == "compare":
            scratch = Path(argv[1]) if os.path.isabs(argv[1]) else root / argv[1]
            return compare(root, scratch, argv[2:], messages_may_move, rev, read_declared(declared_path) if declared_path else None)
    except Refused as refusal:
        print(f"REKEY-MOVERS-REFUSED: {refusal}", file=sys.stderr)
        return 2
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
