#!/usr/bin/env python3
"""scripts/sv_rekey_movers.py - a release's SystemVerilog re-key compared against ITS OWN before-copy, and nothing else.

SV-CORPUS-GRAD.13c.2v.28 (2026-11-07). THE FINDING: release 1.0.12's `REKEY-MOVERS: IDENTICAL` was read against the copy
taken before 1.0.11's build, because the comparator was a scratch script cloned from release to release with its baseline
directory as a default. Nothing could notice: a directory of older dumps compares as happily as the right one. The claim
held, by luck (that older copy against today's dumps reads IDENTICAL on all 15 files), and the same clone had three more
ways to pass without comparing anything: no file named, a row too short to key, and a dump that was empty on both sides.

THE RULE: the baseline has no default, and it proves what it is. The readings are ignored by git, but the tracked reports
name each one's digest, so `compare` holds every copy to the digest the reports at the baseline revision name. A copy from
any other release has other wall-clock columns and therefore another digest, and is REFUSED.

A moved verdict and a moved message are different events. The lane dumps carry the preprocessor's message in a column, and
a release that rewords a message moves it on every row it reaches, so that column is counted apart. Without
--messages-may-move a moved message is a mover like any other.

VERBS
  snapshot <scratch>                 copy every reading into <scratch>/before_dumps with MANIFEST.tsv, on a tree whose
                                     tracked readings are unmodified and whose dumps are what the reports at HEAD name
  compare <scratch> <group>...       compare the live readings with that copy; groups: raw, pipeline, tables, all
      [--messages-may-move]          a release that declares it rewords messages: a message-only row is counted, not RED
      [--baseline-rev REV]           read the reports at REV instead of HEAD (a read after the release commit, or a
                                     deliberate comparison with an older copy); the verdict line names it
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
# wall seconds; the memo's binary digest, which names the bytes that measured it). The longest matching stem wins.
SPEC = {
    "results": ((0, 2), (), ()),
    "positions": ((0, 1), (), ()),
    "pipeline_results": ((0, 2), (3,), (6,)),
    "pipeline_library": ((0, 2), (4,), (7,)),
    "pipeline_library_members": ((0, 1, 2), (), ()),
    "adjudication_manifest": ((0, 1), (), ()),
    "pipeline_readjudication": ((0, 1), (), (9,)),
    "store_gate_cache": ((0, 1, 2), (4,), ()),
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


def named_digests(root, rev):
    """Every dump digest a tracked report names at `rev`: {file name: {digest: [report, ...]}}."""
    rc, out = git(root, "grep", "-h", "-E", r"`stimuli/sv/characterization/[A-Za-z0-9_.]+\.tsv` *\| *`[0-9a-f]{64}`",
                  rev, "--", *REPORT_GLOBS)
    if rc not in (0, 1):
        raise Refused(f"git cannot read the reports at {rev}")
    named = {}
    for line in out.splitlines():
        for path, digest in NAMED_DIGEST.findall(line):
            named.setdefault(path.rsplit("/", 1)[1], set()).add(digest)
    return named


def snapshot(root, scratch):
    char = root / CHAR
    rc, out = git(root, "status", "--porcelain", "--", CHAR)
    if rc != 0 or out.strip():
        raise Refused(f"the tracked readings under {CHAR} are modified: take the copy from a committed tree")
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
    named = named_digests(root, "HEAD")
    stale = [name for name in ALL_DUMPS if name in named and named[name] != {sha256(char / name)}]
    if stale:
        raise Refused(f"the dump on disk is not what the reports at HEAD name: {', '.join(stale[:3])} "
                      f"({len(stale)} of {len(ALL_DUMPS)})")
    before.mkdir(parents=True, exist_ok=True)
    rows = []
    for name in ALL_DUMPS:
        shutil.copyfile(char / name, before / name)
        rows.append(f"{name}\t{sha256(before / name)}")
    manifest.write_text(f"# commit\t{head}\n" + "\n".join(rows) + "\n")
    print(f"REKEY-SNAPSHOT: files={len(rows)} named_by_a_report={sum(name in named for name in ALL_DUMPS)} "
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
    named = named_digests(root, rev)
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
                raise Refused(f"{copy} is not the {name} the reports at {rev} name: it is another release's copy "
                              f"(taken at {commit[:12]}). A deliberate comparison names its revision with --baseline-rev")
            checked += 1
    return commit, checked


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


def compare(root, scratch, group_names, messages_may_move, rev):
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
    commit, held = hold_the_baseline(root, scratch, names, rev)
    bad = rows_total = messages_moved = 0
    samples = []
    for name in names:
        result = compare_one(scratch / BEFORE / name, root / CHAR / name, name)
        size = max(len(result["before"]), len(result["after"]))
        rows_total += size
        empty = 1 if size == 0 else 0
        bad += len(result["moved"]) + result["added"] + result["lost"] + result["malformed"] + empty
        messages_moved += len(result["message_only"])
        print(f"REKEY-MOVERS[{name}] rows_before={len(result['before'])} rows_after={len(result['after'])} "
              f"moved={len(result['moved'])} message_only={len(result['message_only'])} added={result['added']} "
              f"lost={result['lost']} malformed={result['malformed']}" + (" COMPARED-NOTHING" if empty else ""))
        for key in result["moved"][:10]:
            print("  MOVED", key, str(result["before"][key])[:120], "->", str(result["after"][key])[:120])
        column = spec_of(name)[2]
        for key in result["message_only"]:
            if column and len(samples) < 12:
                samples.append((key, message_of(result["before"][key], column[0]), message_of(result["after"][key], column[0])))
    if not messages_may_move:
        bad += messages_moved
    for key, was, now in samples[:12]:
        print("  MESSAGE", key[-1], "\n    was:", was[:220], "\n    now:", now[:220])
    against = f"files={len(names)} rows={rows_total} digests_held={held} baseline={commit[:12]} rev={rev}"
    if bad:
        print(f"REKEY-MOVERS: MOVED {bad} {against}")
        return 1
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
                body = f"s\tpass\ta.sv\t{run_seconds}\t0\t\t\ns\tpp_fail\tb.sv\t{run_seconds}\t3\t\tIEEE 1800-2017 reason\n"
            elif name.startswith("store_gate_cache"):
                body = f"lane\tsuite\trelpath\tfile\tbinary\ninst\ts\ta.sv\tf\tbin{run_seconds}\tverdict\n"
            else:
                body = "s\tpass\ta.sv\tc3\tc4\tc5\tc6\tc7\tc8\tc9\n"
            (root / CHAR / name).write_text(body)

    def commit_report(message):
        lines = [f"| x | `{CHAR}/{n}` | `{sha256(root / CHAR / n)}` |" for n in ALL_DUMPS]
        (root / CHAR / "report.md").write_text("\n".join(lines) + "\n")
        git(root, "add", ".")
        git(root, *git_env, "commit", "-q", "-m", message)

    subprocess.run(["git", "init", "-q", str(root)], check=True)
    # As in this repository: the lanes' dumps are ignored by git, the tables are tracked.
    (root / ".gitignore").write_text("".join(f"{CHAR}/{n}\n" for n in GROUPS["raw"] + GROUPS["pipeline"]))
    write_readings(1)
    commit_report("first")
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

    check("snapshot takes every reading", run("snapshot", str(old)), 0, f"files={len(ALL_DUMPS)}")
    check("no group named REFUSES (comparing nothing is not IDENTICAL)", run("compare", str(old)), 2, "no group named")
    check("a directory with no manifest REFUSES", run("compare", str(base / "nothing"), "all"), 2, "does not exist")
    check("the same readings read IDENTICAL", run("compare", str(old), "all"), 0, "REKEY-MOVERS: IDENTICAL")

    # The 1.0.12 case: a later release moved the readings and its reports, and this copy is from before it.
    write_readings(2)
    commit_report("the next release")
    check("another release's copy REFUSES (the 1.0.12 case)", run("compare", str(old), "all"), 2, "another release's copy")
    check("a deliberate older comparison names its revision", run("compare", str(old), "all", "--baseline-rev", "HEAD~1"),
          0, "rev=HEAD~1")
    check("snapshot into a used directory at another commit REFUSES", run("snapshot", str(old)), 2, "not a fresh directory")
    check("the right copy of this release reads IDENTICAL", (run("snapshot", str(new)), run("compare", str(new), "all"))[1],
          0, "REKEY-MOVERS: IDENTICAL")

    # A dump that is not what the reports name cannot be copied.
    path, kept = live("results.tsv", "pass", "pass")
    path.write_text(kept + "s\tpass\tz.sv\n")
    check("a dump the reports do not name REFUSES at snapshot", run("snapshot", str(base / "other")), 2, "not what the reports")
    path.write_text(kept)

    # A modified tracked reading means the copy would not be of a committed tree.
    path = root / CHAR / "store_gate_cache.tsv"
    kept = path.read_text()
    path.write_text(kept + "moved\n")
    check("a modified tracked reading REFUSES at snapshot", run("snapshot", str(base / "other")), 2, "take the copy from a committed tree")
    path.write_text(kept)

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
    try:
        if len(argv) >= 2 and argv[0] == "snapshot":
            snapshot(root, Path(argv[1]) if os.path.isabs(argv[1]) else root / argv[1])
            return 0
        if len(argv) >= 2 and argv[0] == "compare":
            scratch = Path(argv[1]) if os.path.isabs(argv[1]) else root / argv[1]
            return compare(root, scratch, argv[2:], messages_may_move, rev)
    except Refused as refusal:
        print(f"REKEY-MOVERS-REFUSED: {refusal}", file=sys.stderr)
        return 2
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
