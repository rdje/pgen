#!/usr/bin/env python3
"""scripts/inspect_unpublished_history.py — what a push would publish, READ before it is published.

THE DECISION IT SERVES (docs/decisions/project_unpublished_history_is_published_as_it_is.md, 2026-11-19): this
repository's history is append-only. A commit that is not pushed yet is published AS IT IS; no commit is rewritten to
take a file out of it, published or not. What the director's rule of 2026-11-18 asks of unpublished history is an
INSPECTION ("Inspect unpublished history before publishing: deleting a tracked file does not remove its old blobs"),
and this tool is that inspection, made the same way before every push (.githooks/pre-push runs it).

WHAT IT READS. Every blob reachable from --head and not from --base: the blobs the push would hand to the remote for
the first time. Each is classed by today's declarations of generated destinations (scripts/check_generated_artifacts.py:
one classifier, not a second copy), and each is read whole for strings shaped like key material.

WHAT STOPS A PUSH (exit 1).
  (1) A secret-shaped string in any such blob: a private-key block, a cloud or forge token, an assigned password.
      A secret is not history, it is an incident: the push stops, the secret is revoked first, and what is done with
      the commit that holds it is the director's decision at that moment. Nothing here rewrites anything.
  (2) A commit that is NOT an ancestor of ENFORCED_SINCE and adds or changes a path today's declarations call
      generated. Up to that commit the history holds generated files, as the published history does (measured
      2026-11-19: 76 % of its stored bytes), and it is published as it is. After it, the commit hook refuses such a
      file; a commit that carries one anyway went past the hook, and it does not go out unseen.

WHAT IT REPORTS, AND DOES NOT STOP ON. How many blobs and stored bytes the push adds, how many of them are generated,
and how many blobs hold a home-directory path (a privacy note: the published tip holds such files already).

  python3 scripts/inspect_unpublished_history.py [--base REV] [--head REV]   # default: origin/main .. HEAD
  python3 scripts/inspect_unpublished_history.py --published [REV]           # what REV's own history holds (context)
  python3 scripts/inspect_unpublished_history.py --citations [--base REV]    # commit ids the tracked files cite
  python3 scripts/inspect_unpublished_history.py --self-test

READ-ONLY: git rev-list, cat-file, log, merge-base. It writes no file and changes no ref.
EXIT 0 inspected, nothing that stops a push; 1 a breach, named; 2 REFUSED (a revision that does not exist, a base that
is not an ancestor of the head).
"""
import argparse
import collections
import importlib.util
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TAG = "UNPUBLISHED-HISTORY"

# The last commit of this history that adds or changes a file today's declarations call generated: PGEN-REPO-HYGIENE-0003,
# 2026-11-18, the commit that opened the adoption. Measured 2026-11-19 over the 154 commits not yet published: 72 add or
# change such a file, and this is the last of them. Every commit after it only removes them.
ENFORCED_SINCE = "31eb84c0d6993dbc654b096450d53ccf55d4184c"

# Shapes of key material. Each is a shape a tool or a service issues; none is a shape prose or a digest takes (a
# sha256 is 64 hex digits and matches none of them). The self-test builds its positives at run time, so this file
# holds no string of these shapes itself.
SECRET_SHAPES = (
    ("a private-key block", re.compile(rb"-----BEGIN [A-Z ]*PRIVATE KEY-----")),
    ("an AWS access key id", re.compile(rb"(?<![A-Z0-9])AKIA[0-9A-Z]{16}(?![A-Z0-9])")),
    ("a GitHub token", re.compile(rb"gh[pousr]_[A-Za-z0-9]{36,}|github_pat_[A-Za-z0-9_]{40,}")),
    ("a Slack token", re.compile(rb"xox[baprs]-[A-Za-z0-9-]{20,}")),
    ("an API key of the sk- form", re.compile(rb"(?<![A-Za-z0-9])sk-(ant-)?[A-Za-z0-9_-]{24,}")),
    ("a Google API key", re.compile(rb"AIza[0-9A-Za-z_-]{35}")),
    ("a bearer token", re.compile(rb"[Bb]earer\s+[A-Za-z0-9._~+/-]{30,}")),
    ("a JSON web token", re.compile(rb"eyJ[A-Za-z0-9_-]{15,}\.eyJ[A-Za-z0-9_-]{15,}\.[A-Za-z0-9_-]{10,}")),
    ("an assigned secret", re.compile(
        rb"(?i)\b(api[_-]?key|secret[_-]?key|access[_-]?token|auth[_-]?token|passwd|password)\b\s*[:=]\s*['\"][^'\"\s]{12,}['\"]")),
)
HOME_PATH = re.compile(rb"/Users/[A-Za-z0-9._-]+/|/home/[A-Za-z0-9._-]+/")


class Refused(Exception):
    """The inspection cannot be made. Never caught to print a pass."""


def git(*args, data=None, check=True):
    proc = subprocess.run(["git", "-C", ROOT, *args], capture_output=True, input=data)
    if check and proc.returncode != 0:
        raise Refused(f"git {' '.join(args[:3])} …: {proc.stderr.decode(errors='replace').strip().splitlines()[-1:]}")
    return proc


def classifier():
    """The commit hook's own classifier: what is a generated destination is decided in one place."""
    spec = importlib.util.spec_from_file_location("pgen_artifact_hook", os.path.join(ROOT, "scripts", "check_generated_artifacts.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return lambda path: module.classify(path, b"") is not None


def secret_shapes(data):
    """The names of the secret shapes a blob's bytes hold."""
    return [name for name, shape in SECRET_SHAPES if shape.search(data)]


def parse_name_status(text):
    """`git log --format=@%H --name-status --no-renames` -> [(commit, [(status, path), …]), …], newest first."""
    commits = []
    for line in text.splitlines():
        if line.startswith("@"):
            commits.append((line[1:].strip(), []))
        elif line.strip() and commits:
            status, _, path = line.partition("\t")
            commits[-1][1].append((status.strip(), path))
    return commits


def adders(commits, is_generated):
    """The commits that ADD or CHANGE a generated path, with how many. A commit that only removes them is not one."""
    out = []
    for commit, changes in commits:
        n = sum(1 for status, path in changes if status[:1] in ("A", "M", "T", "C", "R") and is_generated(path))
        if n:
            out.append((commit, n))
    return out


def late_adders(adding, grandfathered):
    """The adders the decision does not cover: those that are not ENFORCED_SINCE or one of its ancestors."""
    return [(commit, n) for commit, n in adding if commit not in grandfathered]


def new_objects(base, head):
    """(oid, path) of every object reachable from head and not from base."""
    out = []
    for line in git("rev-list", "--objects", f"{base}..{head}").stdout.decode(errors="replace").splitlines():
        oid, _, path = line.partition(" ")
        out.append((oid, path))
    return out


def blob_sizes(oids):
    """oid -> (size, stored size) for the blobs among `oids`."""
    feed = "".join(o + "\n" for o in oids).encode()
    out = {}
    for line in git("cat-file", "--batch-check=%(objectname) %(objecttype) %(objectsize) %(objectsize:disk)", data=feed).stdout.decode().splitlines():
        oid, kind, size, disk = line.split()
        if kind == "blob":
            out[oid] = (int(size), int(disk))
    return out


def read_blobs(oids):
    """Yield (oid, bytes) for each blob, through one `git cat-file --batch`."""
    proc = subprocess.Popen(["git", "-C", ROOT, "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    try:
        for oid in oids:
            proc.stdin.write((oid + "\n").encode())
            proc.stdin.flush()
            header = proc.stdout.readline().split()
            if len(header) != 3:
                raise Refused(f"blob {oid} could not be read")
            data = proc.stdout.read(int(header[2]))
            proc.stdout.read(1)
            yield oid, data
    finally:
        proc.stdin.close()
        proc.stdout.close()
        proc.wait()


def resolve(rev):
    proc = git("rev-parse", "--verify", "--quiet", rev + "^{commit}", check=False)
    if proc.returncode != 0:
        raise Refused(f"`{rev}` is not a commit of this repository")
    return proc.stdout.decode().strip()


def inspect(base, head):
    base_id, head_id = resolve(base), resolve(head)
    if git("merge-base", "--is-ancestor", base_id, head_id, check=False).returncode != 0:
        raise Refused(f"{base} is not an ancestor of {head}: what the push would publish is not a range of commits")
    is_generated = classifier()
    objects = new_objects(base_id, head_id)
    sizes = blob_sizes([oid for oid, _ in objects])
    blobs = [(oid, path) for oid, path in objects if oid in sizes]
    generated = [(oid, path) for oid, path in blobs if is_generated(path)]
    commits = parse_name_status(git("log", "--format=@%H", "--name-status", "--no-renames", f"{base_id}..{head_id}").stdout.decode(errors="replace"))
    adding = adders(commits, is_generated)
    grandfathered = set()
    if adding and git("cat-file", "-e", ENFORCED_SINCE + "^{commit}", check=False).returncode == 0:
        grandfathered = set(git("rev-list", ENFORCED_SINCE).stdout.decode().split())
    late = late_adders(adding, grandfathered)
    secrets, home = [], 0
    paths = dict(blobs)
    for oid, data in read_blobs([oid for oid, _ in blobs]):
        found = secret_shapes(data)
        if found:
            secrets.append((paths[oid], found))
        if HOME_PATH.search(data):
            home += 1
    stored = sum(sizes[oid][1] for oid, _ in blobs)
    generated_stored = sum(sizes[oid][1] for oid, _ in generated)
    verdict = "OK" if not secrets and not late else "BREACH"
    print(f"{TAG}: commits={len(commits)} new_blobs={len(blobs)} stored_mb={stored / 1e6:.1f} generated_blobs={len(generated)} "
          f"generated_stored_mb={generated_stored / 1e6:.1f} commits_adding_generated={len(adding)} "
          f"of_which_after_enforcement={len(late)} secret_shaped_blobs={len(secrets)} home_path_blobs={home} {verdict}")
    for path, found in secrets[:20]:
        print(f"{TAG}: ✗ {path}: holds {', '.join(found)}. A secret is not published: stop, revoke it, and tell the director.", file=sys.stderr)
    for commit, n in late[:20]:
        print(f"{TAG}: ✗ commit {commit[:12]} adds or changes {n} generated path(s) and is later than {ENFORCED_SINCE[:12]}: it went "
              f"past the commit hook. Remove the file in a NEW commit and read how it was committed; the history is not rewritten.",
              file=sys.stderr)
    return 1 if secrets or late else 0


def published(rev):
    rev_id = resolve(rev)
    is_generated = classifier()
    objects = []
    for line in git("rev-list", "--objects", rev_id).stdout.decode(errors="replace").splitlines():
        oid, _, path = line.partition(" ")
        objects.append((oid, path))
    sizes = blob_sizes([oid for oid, _ in objects])
    total = generated = total_stored = generated_stored = 0
    for oid, path in objects:
        if oid in sizes:
            total += 1
            total_stored += sizes[oid][1]
            if is_generated(path):
                generated += 1
                generated_stored += sizes[oid][1]
    share = 100.0 * generated_stored / total_stored if total_stored else 0.0
    print(f"PUBLISHED-HISTORY: rev={rev} commits={len(git('rev-list', rev_id).stdout.split())} blobs={total} stored_mb={total_stored / 1e6:.1f} "
          f"generated_blobs={generated} generated_stored_mb={generated_stored / 1e6:.1f} generated_share_pct={share:.0f}")
    return 0


CITED = re.compile(r"(?<![0-9a-f])[0-9a-f]{7,40}(?![0-9a-f])")
CITING_SUFFIXES = (".md", ".sh", ".py", ".json", ".tsv", ".txt", ".yml", ".yaml", ".toml", ".rs", "Makefile")
MACHINE_SUFFIXES = (".sh", ".py", ".json", ".rs", ".yml", ".yaml", "Makefile")


def cited_commits(text, by_prefix):
    """The commit ids a text cites: each run of 7 to 40 hex digits that begins a commit of this history."""
    out = []
    for match in CITED.finditer(text):
        word = match.group(0)
        hit = next((full for full in by_prefix.get(word[:7], ()) if full.startswith(word)), None)
        if hit:
            out.append(hit)
    return out


def citations(base, head):
    """What a rewrite would break: how often the tracked files cite a commit, and how often one of base..head."""
    base_id, head_id = resolve(base), resolve(head)
    every = git("rev-list", head_id).stdout.decode().split()
    in_range = set(git("rev-list", f"{base_id}..{head_id}").stdout.decode().split())
    by_prefix = collections.defaultdict(list)
    for full in every:
        by_prefix[full[:7]].append(full)
    files = [f for f in git("ls-files").stdout.decode().split("\n")
             if f.endswith(CITING_SUFFIXES) and not f.startswith(("stimuli/sv/subs/", "stimuli/vhdl/subs/"))]
    total = collections.Counter(); ranged = collections.Counter(); machine = set()
    for name in files:
        try:
            with open(os.path.join(ROOT, name), encoding="utf-8", errors="replace") as handle:
                text = handle.read()
        except OSError:
            continue
        for full in cited_commits(text, by_prefix):
            total[full] += 1
            if full in in_range:
                ranged[full] += 1
                if name.endswith(MACHINE_SUFFIXES):
                    machine.add((name, full[:9]))
    print(f"COMMIT-CITATIONS: commits={len(every)} cited_commits={len(total)} citations={sum(total.values())} "
          f"range_commits={len(in_range)} cited_range_commits={len(ranged)} range_citations={sum(ranged.values())} "
          f"range_citations_in_scripts_and_contracts={len(machine)}")
    for name, short in sorted(machine):
        print(f"  {name} cites {short}")
    return 0


def self_test():
    good = bad = 0

    def check(name, ok):
        nonlocal good, bad
        if ok:
            good += 1
        else:
            bad += 1
            print(f"  FAIL  {name}")

    # positives, each built here so that this file holds no secret-shaped string
    a36, a40 = "a" * 36, "b" * 40
    positives = {
        "a private-key block": "-----BEGIN " + "RSA PRIVATE" + " KEY-----",
        "an AWS access key id": "AK" + "IA" + "ABCDEFGHIJKLMNOP",
        "a GitHub token": "gh" + "p_" + a36,
        "a Slack token": "xo" + "xb-" + "1234567890-abcdefghijkl",
        "an API key of the sk- form": "s" + "k-" + "abcdefghijklmnopqrstuvwxyz12",
        "a Google API key": "AI" + "za" + "B" * 35,
        "a bearer token": "Authorization: Bear" + "er " + a40,
        "a JSON web token": "ey" + "J" + "a" * 20 + "." + "ey" + "J" + "b" * 20 + "." + "c" * 16,
        "an assigned secret": "pass" + "word = \"" + "correct-horse-battery" + "\"",
    }
    for name, text in positives.items():
        check(f"reads {name}", secret_shapes(text.encode()) == [name])
    check("every shape has a positive", set(positives) == {name for name, _ in SECRET_SHAPES})
    for name, text in (("a sha256 digest", "e880d4d69928f48d2241c644b461285015741317a849009b39c92cd4da9779d6"),
                       ("the word password in a sentence", "the password is asked once and never stored"),
                       ("a short assignment", "password = \"x\""),
                       ("an unquoted assignment", "password=correct-horse-battery-staple"),
                       ("a public key block", "-----BEGIN PUBLIC KEY-----"),
                       ("a rule name that starts with sk", "task-sk-identifier_list"),
                       ("this tool's own source", open(os.path.abspath(__file__), encoding="utf-8").read())):
        check(f"does not read {name} as a secret", secret_shapes(text.encode()) == [])
    check("a home-directory path is read", bool(HOME_PATH.search(b"marker: /Users/someone/x.log")) and not HOME_PATH.search(b"docs/Users.md"))

    log = "@c3\nA\tdocs/tasks/x.md\n\n@c2\nM\tdocs/book-html/index.html\nD\tKNOWLEDGE_MAP.md\n\n@c1\nD\tdocs/book-html/print.html\n\n@c0\nA\tKNOWLEDGE_MAP.md\nA\tREADME.md\n"
    commits = parse_name_status(log)
    check("the log is read commit by commit", [c for c, _ in commits] == ["c3", "c2", "c1", "c0"] and commits[1][1] == [("M", "docs/book-html/index.html"), ("D", "KNOWLEDGE_MAP.md")])
    gen = lambda path: path.startswith("docs/book-html/") or path == "KNOWLEDGE_MAP.md"
    adding = adders(commits, gen)
    check("a commit that adds or changes a generated path is an adder, with its count", adding == [("c2", 1), ("c0", 1)])
    check("a commit that only removes them is not", "c1" not in dict(adding) and "c3" not in dict(adding))
    check("an adder that is the enforcement commit or an ancestor is covered by the decision", late_adders(adding, {"c0", "c1", "c2"}) == [])
    check("an adder later than it is not", late_adders(adding, {"c0", "c1"}) == [("c2", 1)])
    check("with the enforcement commit unknown, every adder is held", late_adders(adding, set()) == adding)
    try:
        resolve("no-such-revision-of-this-repository")
        check("a revision that does not exist is refused", False)
    except Refused:
        check("a revision that does not exist is refused", True)
    check("the hook's classifier is the one in use", classifier()("KNOWLEDGE_MAP.md") and not classifier()("README.md"))
    full_a, full_b = "31eb84c0d6993dbc654b096450d53ccf55d4184c", "31eb84c1" + "0" * 32
    by_prefix = {"31eb84c": [full_a, full_b]}
    check("a cited id is matched to the commit it begins", cited_commits("see `31eb84c0d` and 31eb84c0d6993dbc654b", by_prefix) == [full_a, full_a])
    check("a prefix two commits share is matched to the one it spells", cited_commits("31eb84c1", by_prefix) == [full_b])
    check("a digest, a short run and a word are not citations", cited_commits("e880d4d69928f48d2241c644b461285015741317a849009b39c92cd4da9779d6 31eb8 deadbeef", by_prefix) == [])
    print(f"INSPECT-UNPUBLISHED-HISTORY-SELF-TEST: pass={good} fail={bad}")
    return 1 if bad else 0


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--base", default="origin/main")
    parser.add_argument("--head", default="HEAD")
    parser.add_argument("--published", nargs="?", const="origin/main", default=None)
    parser.add_argument("--citations", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    try:
        if args.published is not None:
            return published(args.published)
        if args.citations:
            return citations(args.base, args.head)
        return inspect(args.base, args.head)
    except Refused as error:
        print(f"{TAG}: REFUSED: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
