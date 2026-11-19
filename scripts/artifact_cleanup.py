#!/usr/bin/env python3
"""The session directive's §8 artifact cleanup, as one tool: a read-only census and gated removals under rust/target.

Leaf OPS-MEMSAFE.11 (the pass had no tracked tool: each pass hand-wrote its gates, and two of them stopped on the wrong
gate). The safe inventory and the KEEP rules are docs/decisions/feedback_disk_hygiene_proactive.md; the record of the
latest pass is docs/ARTIFACT_CLEANUP.md, which `record` writes and `census` reads.

  artifact_cleanup.py census [--stray-days N]       read-only: the record's age, the disk, and every top-level entry of
                                                    rust/target in one class (below); prints ARTIFACT-CLEANUP-CENSUS:
  artifact_cleanup.py apply [--allow-cited] PATH... remove these paths under rust/target, every gate first (below)
  artifact_cleanup.py apply --stray [--stray-days N] remove the census's stray class, every gate first
  artifact_cleanup.py sweep [--dry-run]             `cargo sweep --time 1` in rust/, the same repository gates first;
                                                    its reach is every Cargo profile directory below rust/target that
                                                    its own verbose dry run names, at any depth and in any class: it
                                                    removes only what Cargo's fingerprints show untouched for a day
  artifact_cleanup.py record --summary "ONE LINE"   overwrite docs/ARTIFACT_CLEANUP.md with the date and that line
  artifact_cleanup.py --self-test                   every gate and class on a scratch repository under rust/target

The classes of a top-level entry of rust/target, decided by a property of the entry and never by a list of names:
  cargo      the workspace's own target layout (debug/, release/, ...): never removed whole; `sweep` acts there
  keep       named in scripts/artifact_cleanup_keep.txt: never removed, not even with --allow-cited
  cited      a tracked file names the entry (a whole word, or inside a {a,b} expansion, or a target/<prefix>* glob):
             evidence a record points to, removed only by an explicit `apply --allow-cited`
  cache      a nested cargo target (it holds CACHEDIR.TAG): a gate's build cache, its working set; removed when the
             disk needs room, by `apply --allow-cited` (the gates that build it name it)
  stray      none of the above, and nothing in it touched for --stray-days (default 7): the class `apply --stray` removes
  young      none of the above, touched within --stray-days: kept until it ages

The gates, each read and never assumed; every one is evaluated for every path before anything is removed, and one
refusal removes nothing:
  repository  no tracked file under rust/target; `git status` empty; scripts/check_no_background_jobs.sh exits 0 AND
              prints `handoff: OK`; no push-mirror run directory (rust/target/ci_workflow_local_gate/*)
  path        repository-relative under rust/target and below it; no symlinked ancestor; it exists; not a cargo-owned
              entry; not a KEEP path, inside one or holding one; not cited unless --allow-cited; no git worktree in it
  handles     no open file or working directory under it (for `sweep`: under any directory of its reach), from ONE
              system-wide `lsof` listing whose reading is valid only if it lists this process itself (a failed lsof
              never reads as "no handles": the 2026-11-12 pass)
"""
import argparse
import datetime
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[1]
TARGET = Path("rust/target")
KEEP_FILE = Path("scripts/artifact_cleanup_keep.txt")
RECORD_FILE = Path("docs/ARTIFACT_CLEANUP.md")
MIRROR_RUNS = TARGET / "ci_workflow_local_gate"
JOBS_SCRIPT = Path("scripts/check_no_background_jobs.sh")
CARGO_OWNED = frozenset({"debug", "release", "doc", "package", "tmp", "build", "CACHEDIR.TAG", ".rustc_info.json",
                         ".package-cache", ".cargo-lock", "flycheck0"})
DEFAULT_STRAY_DAYS = 7
RECORD_DUE_HOURS = 24
WORD = frozenset(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_")
TOKEN = re.compile(rb"[A-Za-z0-9_]+")
BRACE = re.compile(rb"\{([^{}\s]*,[^{}\s]*)\}")
NAME_CHARS = frozenset(WORD | set(b".+-"))
BRACE_REACH = 256
TARGET_GLOB = re.compile(rb"target/([A-Za-z0-9_.+-]+)\*")
SWEEP_LINE = re.compile(r'cleaning: "(?P<path>[^"]+)" with (?P<how>\w+)')
RECORD_DATE = re.compile(r"Last census: \*\*(\d{4}-\d{2}-\d{2} \d{2}:\d{2})\*\*")
RECORD_HEADER = (
    "# Artifact cleanup record (§8 of the session directive — overwrite-only, latest entry only)\n"
)
RECORD_FOOTER = (
    "How to read this file: a fresh session runs `python3 scripts/artifact_cleanup.py census`, which reads the date above "
    "and prints `due=yes` when it is older than 24 hours; the pass is then `apply --stray`, `sweep` after the day's chain, "
    "and `record --summary`, which rewrites this file (TOOLBOX.md, quick chooser; leaf OPS-MEMSAFE.11). The classes and the "
    "KEEP rules are in docs/decisions/feedback_disk_hygiene_proactive.md.\n"
)


class Refusal(Exception):
    """A gate stopped the pass; nothing was removed."""


class Context:
    """The repository a pass acts on, and the two outside commands it runs (the self-test replaces both)."""

    def __init__(self, root, jobs_check=None, sweep_command=None, now=None):
        self.root = Path(root)
        self.jobs_check = jobs_check or self._real_jobs_check
        self.sweep_command = sweep_command or self._real_sweep
        self.now = now or time.time

    def path(self, rel):
        return self.root / rel

    def git(self, *args):
        env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
        return subprocess.run(["git", *args], cwd=self.root, env=env, capture_output=True, check=True).stdout

    def _real_jobs_check(self):
        proc = subprocess.run(["bash", str(JOBS_SCRIPT)], cwd=self.root, capture_output=True, text=True)
        return proc.returncode, proc.stdout + proc.stderr

    def _real_sweep(self, dry_run):
        cmd = ["cargo", "sweep", "--time", "1", "-v"] + (["--dry-run"] if dry_run else [])
        proc = subprocess.run(cmd, cwd=self.root / "rust", capture_output=True, text=True)
        return proc.returncode, proc.stdout + proc.stderr


# ---------------------------------------------------------------------------------------------------------------- reads

def read_keep(ctx):
    """The KEEP list: one repository-relative path under rust/target per line, a tab, the reason."""
    keep = {}
    for number, line in enumerate(ctx.path(KEEP_FILE).read_text(encoding="utf-8").splitlines(), 1):
        if not line.strip() or line.startswith("#"):
            continue
        rel, sep, reason = line.partition("\t")
        norm = Path(os.path.normpath(rel.strip()))
        if not sep or not reason.strip():
            raise Refusal(f"{KEEP_FILE}:{number}: a path, a tab and a reason are required")
        if norm.parts[:2] != TARGET.parts or len(norm.parts) < 3:
            raise Refusal(f"{KEEP_FILE}:{number}: {rel} is not a path below {TARGET}")
        keep[norm] = reason.strip()
    return keep


class Citations:
    """What the tracked files name: the whole-word test of `git grep -w -F`, plus {a,b} expansions and target/<p>* globs.

    One read of every tracked file; a name made of word characters is a set lookup, any other name is searched in the
    joined text with the same word boundaries `git grep -w` uses.
    """

    def __init__(self, ctx):
        self.words = set()
        self.prefixes = set()
        blobs = []
        for rel in ctx.git("ls-files", "-z").split(b"\0"):
            if not rel:
                continue
            try:
                data = (ctx.root / os.fsdecode(rel)).read_bytes()
            except (FileNotFoundError, IsADirectoryError):
                continue
            self.words.update(TOKEN.findall(data))
            for expansion in brace_expansions(data):
                self.words.update(TOKEN.findall(expansion))
                blobs.append(expansion)
            self.prefixes.update(TARGET_GLOB.findall(data))
            blobs.append(data)
        self.text = b"\n".join(blobs)

    def cites(self, name):
        raw = os.fsencode(name)
        if any(raw.startswith(prefix) for prefix in self.prefixes):
            return True
        if all(byte in WORD for byte in raw):
            return raw in self.words
        if not all(token in self.words for token in TOKEN.findall(raw)):
            return False
        at = self.text.find(raw)
        while at != -1:
            end = at + len(raw)
            if (at == 0 or self.text[at - 1] not in WORD) and (end == len(self.text) or self.text[end] not in WORD):
                return True
            at = self.text.find(raw, at + 1)
        return False


def brace_expansions(data):
    """Each `head{a,b}tail` of the text written out as `headatail`, `headbtail` (one level, no nesting).

    The braces are found first and the head and tail are then read outward over name characters, at most BRACE_REACH
    bytes each way: a regex with an unbounded leading class would backtrack quadratically on a long run of word bytes.
    """
    for match in BRACE.finditer(data):
        start = match.start()
        while start > 0 and match.start() - start < BRACE_REACH and data[start - 1] in NAME_CHARS:
            start -= 1
        end = match.end()
        while end < len(data) and end - match.end() < BRACE_REACH and data[end] in NAME_CHARS:
            end += 1
        head, tail = data[start:match.start()], data[match.end():end]
        for alternative in match.group(1).split(b","):
            yield head + alternative + tail


def open_paths(ctx):
    """Every path a process of this user holds open or works in, from one `lsof` listing; refuses an invalid reading."""
    if shutil.which("lsof") is None:
        raise Refusal("handles: lsof is not installed, so no reading of open files exists")
    proc = subprocess.run(["lsof", "-nP", "-w", "-Fpn"], capture_output=True, text=True, errors="replace")
    pids, names = set(), set()
    for line in proc.stdout.splitlines():
        if line.startswith("p"):
            pids.add(line[1:])
        elif line.startswith("n/"):
            names.add(os.path.realpath(line[1:]))
    # lsof exits 1 on any unreadable process, so its exit code is not the reading; its lines are, and they are valid
    # only if they hold this process (its working directory and its own script are open files of it).
    if str(os.getpid()) not in pids:
        raise Refusal(f"handles: the lsof listing does not hold this process (rc={proc.returncode}, "
                      f"{len(pids)} processes); a reading that misses its own reader is no reading")
    return names


def holders_under(paths, held):
    """For each path, the held paths at or under it."""
    found = {}
    for path in paths:
        real = os.path.realpath(path)
        inside = [h for h in held if h == real or h.startswith(real + os.sep)]
        if inside:
            found[path] = inside
    return found


def tree_reading(path):
    """(bytes on disk, newest mtime) of a file or a whole tree, symlinks not followed."""
    st = os.lstat(path)
    size, newest = st.st_blocks * 512, st.st_mtime
    if os.path.isdir(path) and not os.path.islink(path):
        for base, dirs, files in os.walk(path):
            for entry in dirs + files:
                try:
                    est = os.lstat(os.path.join(base, entry))
                except FileNotFoundError:
                    continue
                size += est.st_blocks * 512
                newest = max(newest, est.st_mtime)
    return size, newest


def du_mb(path):
    out = subprocess.run(["du", "-sk", str(path)], capture_output=True, text=True).stdout.split()
    return int(out[0]) // 1024 if out else 0


def du_total_mb(paths):
    """The bytes of a SET of paths, each hard-linked inode counted once: one `du -c` over all of them. Separate `du` calls
    double-count shared inodes, and one `du` over several paths credits a shared inode to whichever comes first, so a
    per-directory figure depends on argument order (2026-11-19: two orders made two directories seem to shrink 750 MB)."""
    existing = [str(p) for p in paths if os.path.lexists(p)]
    if not existing:
        return 0
    out = subprocess.run(["du", "-skc", *existing], capture_output=True, text=True).stdout.strip().splitlines()
    return int(out[-1].split()[0]) // 1024 if out else 0


def sweep_reach(ctx):
    """Every directory `cargo sweep --time 1` acts on, as its own verbose dry run names them.

    cargo-sweep cleans every Cargo profile directory below the target, at any depth (measured 2026-11-19: 50-odd, one
    seven levels down, inside entries this tool classes `cited` and `cache`), not only debug/ and release/. The listing
    is valid only if it names the target root itself; a run that names nothing is no reading.
    """
    rc, text = ctx.sweep_command(True)
    root = os.path.realpath(ctx.path(TARGET))
    found = [(m.group("path"), m.group("how")) for m in SWEEP_LINE.finditer(text)]
    if rc != 0 or not any(os.path.realpath(path) == root for path, _ in found):
        first = next((line for line in text.splitlines() if line.strip()), "no output")
        raise Refusal(f"sweep: the dry run did not name {TARGET} itself (rc={rc}): {first}; its reach is unknown")
    reach = sorted({os.path.realpath(path) for path, _ in found if os.path.realpath(path) != root})
    outside = [path for path in reach if not path.startswith(root + os.sep)]
    if outside:
        raise Refusal(f"sweep: the dry run names a directory outside {TARGET}: {outside[0]}")
    return reach


def record_age_hours(ctx):
    path = ctx.path(RECORD_FILE)
    if not path.exists():
        return None, None
    match = RECORD_DATE.search(path.read_text(encoding="utf-8"))
    if not match:
        return None, None
    stamp = datetime.datetime.strptime(match.group(1), "%Y-%m-%d %H:%M")
    return match.group(1), (ctx.now() - stamp.timestamp()) / 3600


# -------------------------------------------------------------------------------------------------------------- classes

def classify(ctx, stray_days, keep=None, citations=None):
    """Every top-level entry of rust/target in exactly one class, with its reading."""
    keep = read_keep(ctx) if keep is None else keep
    citations = Citations(ctx) if citations is None else citations
    keep_tops = {Path(*p.parts[:3]) for p in keep}
    rows = []
    target = ctx.path(TARGET)
    for name in sorted(os.listdir(target)):
        rel = TARGET / name
        full = target / name
        if name in CARGO_OWNED:
            rows.append(("cargo", rel, None, None))
            continue
        if rel in keep_tops:
            rows.append(("keep", rel, None, None))
            continue
        if citations.cites(name):
            rows.append(("cited", rel, None, None))
            continue
        if full.is_dir() and not full.is_symlink() and (full / "CACHEDIR.TAG").exists():
            rows.append(("cache", rel, None, None))
            continue
        size, newest = tree_reading(full)
        age_days = (ctx.now() - newest) / 86400
        rows.append(("stray" if age_days >= stray_days else "young", rel, size, age_days))
    return rows


# ---------------------------------------------------------------------------------------------------------------- gates

def repository_gates(ctx):
    """The gates every removal and every sweep passes first; returns the reasons it stopped, empty when clear."""
    reasons = []
    tracked = ctx.git("ls-files", "-z", "--", str(TARGET)).split(b"\0")
    tracked = [t for t in tracked if t]
    if tracked:
        reasons.append(f"repository: {len(tracked)} tracked file(s) under {TARGET}, first {os.fsdecode(tracked[0])}")
    status = ctx.git("status", "--porcelain").decode(errors="replace").splitlines()
    if status:
        reasons.append(f"repository: the working tree is not clean ({len(status)} entries, first `{status[0]}`)")
    rc, text = ctx.jobs_check()
    if rc != 0 or not any(line.startswith("handoff: OK") for line in text.splitlines()):
        first = next((line for line in text.splitlines() if line.strip()), "no output")
        reasons.append(f"repository: the background-job census did not print `handoff: OK` (rc={rc}): {first}")
    runs = ctx.path(MIRROR_RUNS)
    if runs.is_dir() and any(runs.iterdir()):
        reasons.append(f"repository: a push-mirror run directory exists under {MIRROR_RUNS}: no cleanup beside a mirror")
    return reasons


def path_gates(ctx, rels, allow_cited, keep, citations, worktrees):
    """The per-path gates; returns {rel: [reasons]} for each refused path."""
    refused = {}
    target_real = os.path.realpath(ctx.path(TARGET))
    for raw in rels:
        reasons = []
        given = Path(raw)
        if given.is_absolute():
            try:
                given = given.relative_to(ctx.root)
            except ValueError:
                refused[raw] = [f"path: {raw} is outside the repository"]
                continue
        rel = Path(os.path.normpath(given))
        if rel.parts[:2] != TARGET.parts or len(rel.parts) < 3:
            refused[raw] = [f"path: {rel} is not below {TARGET}"]
            continue
        full = ctx.path(rel)
        parent_real = os.path.realpath(full.parent)
        lexical_parent = os.path.join(target_real, *rel.parts[2:-1]) if len(rel.parts) > 3 else target_real
        if parent_real != lexical_parent:
            refused[raw] = [f"path: {rel} has a symlinked ancestor (it resolves to {parent_real})"]
            continue
        if not os.path.lexists(full):
            refused[raw] = [f"path: {rel} does not exist"]
            continue
        top = rel.parts[2]
        if top in CARGO_OWNED:
            reasons.append(f"cargo: {Path(*rel.parts[:3])} is the workspace's own target layout: use `sweep`")
        for kept, reason in keep.items():
            if rel == kept or kept in rel.parents or rel in kept.parents:
                reasons.append(f"keep: {kept} ({reason})")
        if not allow_cited and citations.cites(top):
            reasons.append(f"cited: a tracked file names `{top}`; pass --allow-cited after reading what it cites")
        real = os.path.realpath(full)
        for tree in worktrees:
            if tree == real or tree.startswith(real + os.sep):
                reasons.append(f"worktree: {tree} is a git worktree: remove it with `git worktree remove`")
        if reasons:
            refused[raw] = reasons
    return refused


def worktree_paths(ctx):
    out = ctx.git("worktree", "list", "--porcelain").decode(errors="replace")
    return [os.path.realpath(line[len("worktree "):]) for line in out.splitlines() if line.startswith("worktree ")][1:]


# ------------------------------------------------------------------------------------------------------------- commands

def cmd_census(ctx, stray_days, out=print):
    stamp, age = record_age_hours(ctx)
    due = age is None or age > RECORD_DUE_HOURS
    usage = shutil.disk_usage(ctx.path(TARGET))
    rows = classify(ctx, stray_days)
    keep = read_keep(ctx)
    out(f"record: {RECORD_FILE} last census {stamp or 'unreadable'}"
        + (f", {age:.1f} h ago" if age is not None else "") + (" (DUE)" if due else ""))
    out(f"disk: {usage.used * 100 // usage.total} % used, {usage.free // 2**30} GiB free")
    for path, reason in keep.items():
        out(f"keep: {path} {'present' if ctx.path(path).exists() else 'ABSENT'} ({reason})")
    for cls in ("cargo", "cache"):
        for row in rows:
            if row[0] == cls:
                out(f"{cls}: {row[1]} {du_mb(ctx.path(row[1]))} MB")
    try:
        reach = sweep_reach(ctx)
        target_real = os.path.realpath(ctx.path(TARGET))
        tops = {os.path.relpath(p, target_real).split(os.sep)[0] for p in reach}
        out(f"sweep reach: {len(reach)} Cargo profile directories in {len(tops)} top-level entries, by its own dry run "
            f"(it acts inside them whatever their class: {', '.join(sorted(tops))})")
    except Refusal as refusal:
        out(f"sweep reach: unknown ({refusal})")
    cited = [r for r in rows if r[0] == "cited"]
    young = [r for r in rows if r[0] == "young"]
    stray = [r for r in rows if r[0] == "stray"]
    out(f"cited: {len(cited)} entries a tracked file names, kept as the evidence records point to")
    out(f"young: {len(young)} uncited entries touched within {stray_days} days, {sum(r[2] for r in young) // 2**20} MB, kept")
    for row in sorted(stray, key=lambda r: -r[2])[:20]:
        out(f"stray: {row[1]} {row[2] / 2**20:.1f} MB, newest {row[3]:.1f} days")
    if len(stray) > 20:
        out(f"stray: ... and {len(stray) - 20} more")
    stray_mb = sum(r[2] for r in stray) // 2**20
    out(f"ARTIFACT-CLEANUP-CENSUS: due={'yes' if due else 'no'} record_age_h={'-' if age is None else f'{age:.1f}'} "
        f"disk_used_pct={usage.used * 100 // usage.total} free_gib={usage.free // 2**30} entries={len(rows)} "
        f"cited={len(cited)} cache={sum(1 for r in rows if r[0] == 'cache')} young={len(young)} "
        f"stray={len(stray)} stray_mb={stray_mb} keep={len(keep)}")
    return 0


def cmd_apply(ctx, rels, allow_cited, stray, stray_days, out=print):
    keep = read_keep(ctx)
    citations = Citations(ctx)
    if stray:
        if rels:
            raise Refusal("apply: --stray takes no paths")
        rels = [str(r[1]) for r in classify(ctx, stray_days, keep, citations) if r[0] == "stray"]
        if not rels:
            out("ARTIFACT-CLEANUP-APPLY: removed=0 freed_mb=0 (no stray entry)")
            return 0
    if not rels:
        raise Refusal("apply: no path given")
    stops = repository_gates(ctx)
    refused = path_gates(ctx, rels, allow_cited, keep, citations, worktree_paths(ctx))
    clear = [r for r in rels if r not in refused]
    for path, inside in holders_under([ctx.path(os.path.normpath(r)) for r in clear], open_paths(ctx)).items():
        refused[str(Path(path).relative_to(ctx.root))] = [f"handles: {len(inside)} open file(s) or working "
                                                          f"directories under it, first {inside[0]}"]
    if stops or refused:
        for reason in stops:
            out(f"STOP: {reason}")
        for path, reasons in refused.items():
            for reason in reasons:
                out(f"REFUSED: {path}: {reason}")
        raise Refusal(f"apply: {len(stops)} repository stop(s), {len(refused)} refused path(s); nothing was removed")
    freed = 0
    for raw in rels:
        full = ctx.path(os.path.normpath(raw))
        size, _ = tree_reading(full)
        if full.is_dir() and not full.is_symlink():
            shutil.rmtree(full)
        else:
            full.unlink()
        freed += size
        out(f"removed {os.path.normpath(raw)} ({size / 2**20:.1f} MB)")
    out(f"ARTIFACT-CLEANUP-APPLY: removed={len(rels)} freed_mb={freed // 2**20}")
    return 0


def cmd_sweep(ctx, dry_run, out=print):
    stops = repository_gates(ctx)
    if stops:  # nothing runs, not even cargo-sweep's dry run, beside a mirror or a job
        for reason in stops:
            out(f"STOP: {reason}")
        raise Refusal("sweep: nothing was swept")
    reach = sweep_reach(ctx)
    held = holders_under(reach, open_paths(ctx))
    for path, inside in held.items():
        stops.append(f"handles: {len(inside)} open file(s) or working directories under "
                     f"{os.path.relpath(path, os.path.realpath(ctx.root))}, first {inside[0]}")
    if stops:
        for reason in stops:
            out(f"STOP: {reason}")
        raise Refusal("sweep: nothing was swept")
    tops = {}
    target_real = os.path.realpath(ctx.path(TARGET))
    for path in reach:
        top = os.path.relpath(path, target_real).split(os.sep)[0]
        tops[top] = tops.get(top, 0) + 1
    out(f"sweep reach: {len(reach)} Cargo profile directories in {len(tops)} top-level entries: "
        + ", ".join(f"{top} ({count})" for top, count in sorted(tops.items())))
    before = du_total_mb(reach)
    if dry_run:
        after = before
    else:
        rc, text = ctx.sweep_command(False)
        for line in text.strip().splitlines()[-1:]:
            out(f"cargo sweep: {line}")
        if rc != 0:
            raise Refusal(f"sweep: cargo sweep exited {rc}")
        after = du_total_mb(reach)
    out(f"ARTIFACT-CLEANUP-SWEEP: {'dry-run ' if dry_run else ''}reach={len(reach)} {before} -> {after} MB, "
        f"freed {before - after} MB (cargo sweep --time 1, one du over the whole reach)")
    return 0


def cmd_record(ctx, summary, out=print):
    if not summary.strip() or "\n" in summary:
        raise Refusal("record: the summary is one non-empty line")
    stamp = datetime.datetime.fromtimestamp(ctx.now()).strftime("%Y-%m-%d %H:%M")
    ctx.path(RECORD_FILE).write_text(
        f"{RECORD_HEADER}\nLast census: **{stamp}** — {summary.strip()}\n\n{RECORD_FOOTER}", encoding="utf-8")
    out(f"ARTIFACT-CLEANUP-RECORD: {RECORD_FILE} last census {stamp}")
    return 0


# ------------------------------------------------------------------------------------------------------------ self-test

def self_test():
    """Every class and every gate on a scratch repository under rust/target, with a held-open file and a mirror run."""
    scratch = ROOT / TARGET / "artifact_cleanup_selftest" / str(os.getpid())
    if scratch.exists():
        shutil.rmtree(scratch)
    failures, cases, holder = [], [0], None

    def check(label, condition):
        cases[0] += 1
        if not condition:
            failures.append(label)
            print(f"FAIL: {label}")

    def run(fn, *args):
        lines = []
        try:
            fn(*args, out=lines.append)
            return 0, "\n".join(lines)
        except Refusal as refusal:
            lines.append(f"REFUSAL: {refusal}")
            return 1, "\n".join(lines)

    def hold(path):
        """A child process that holds `path` open as its standard input; the parent's copy is closed at once."""
        with open(path) as handle:
            return subprocess.Popen(["sleep", "60"], stdin=handle)

    jobs = {"rc": 0, "text": "handoff: OK — stub"}
    sweeps = []

    def listing(t, extra=()):
        """What `cargo sweep -v` prints: the target root, then each profile directory it cleans."""
        lines = [f'[DEBUG] cleaning: "{t}" with remove_older_than']
        lines += [f'[DEBUG] cleaning: "{t / d}" with remove_not_built_with_in_a_profile'
                  for d in ("debug", "release", "nested_cache/debug", *extra)]
        return 0, "\n".join(lines + ["[INFO] Would clean: 0 B"])

    sweep_reply = {"value": listing}
    try:
        root = scratch / "repo"
        t = root / TARGET
        for d in ("scripts", "docs", "rust/src"):
            (root / d).mkdir(parents=True)
        ctx = Context(root, jobs_check=lambda: (jobs["rc"], jobs["text"]),
                      sweep_command=lambda dry: (sweeps.append(dry), sweep_reply["value"](t))[1])
        (root / ".gitignore").write_text("/rust/target/\n")
        (root / KEEP_FILE).write_text("# keep\nrust/target/keep_me\tthe measured binaries\n"
                                      "rust/target/keep_parent/inner\ta pinned copy\n")
        (root / "docs/notes.md").write_text("evidence in rust/target/cited_dir/log.txt and svpp_pop{,_k}/before;"
                                            " caches under rust/target/gate_cache_*; run.abc-1 ok; zab.cdz, ab, cd\n")
        (root / "rust/src/lib.rs").write_text("// mentions old_but_named\n")
        old = time.time() - 30 * 86400
        for d in ("stray_old", "stray_a", "cited_dir", "svpp_pop_k", "keep_me/sub", "keep_parent/inner", "held_dir",
                  "gate_cache_x", "nested_cache", "old_but_named", "run.abc-1", "run.abc-12", "ab.cd", "debug/deps",
                  "release"):
            (t / d).mkdir(parents=True)
        for f in ("stray_old/a.log", "stray_a/b.bin", "cited_dir/log.txt", "held_dir/file.txt", "nested_cache/x",
                  "svpp_pop_k/y", "old_but_named/z", "run.abc-1/w", "run.abc-12/w", "debug/deps/libx.rlib",
                  "loose_old.out"):
            (t / f).write_text("x" * 5000)
        (t / "nested_cache/CACHEDIR.TAG").write_text("Signature: 8a477f597d28d172789f06886806bc55\n")
        (t / "nested_cache/debug/deps").mkdir(parents=True)
        (t / "nested_cache/debug/deps/liby.rlib").write_text("y" * 5000)
        (t / "stray_young").mkdir()
        (t / "stray_young/new.log").write_text("fresh")
        os.symlink(root / "docs", t / "link_out")
        for base, dirs, files in os.walk(t):
            for entry in dirs + files:
                p = os.path.join(base, entry)
                if "stray_young" not in p:
                    os.utime(p, (old, old), follow_symlinks=False)
        for p in (t, t / "stray_old"):
            os.utime(p, (old, old))
        ctx.git("init", "-q")
        ctx.git("add", "-A")
        ctx.git("-c", "user.name=selftest", "-c", "user.email=selftest@invalid", "-c", "commit.gpgsign=false",
                "commit", "-q", "--no-verify", "-m", "seed")

        # Classes.
        classes = {str(r[1].name): r[0] for r in classify(ctx, 7)}
        check("class: stray_old is stray", classes.get("stray_old") == "stray")
        check("class: a loose old file is stray", classes.get("loose_old.out") == "stray")
        check("class: stray_young is young", classes.get("stray_young") == "young")
        check("class: cited_dir is cited (whole word)", classes.get("cited_dir") == "cited")
        check("class: svpp_pop_k is cited ({,_k} expansion)", classes.get("svpp_pop_k") == "cited")
        check("class: gate_cache_x is cited (target/<prefix>* glob)", classes.get("gate_cache_x") == "cited")
        check("class: old_but_named is cited (a code comment)", classes.get("old_but_named") == "cited")
        check("class: run.abc-1 is cited (a name with non-word characters)", classes.get("run.abc-1") == "cited")
        check("class: run.abc-12 is NOT cited by run.abc-1 (word boundary)", classes.get("run.abc-12") == "stray")
        check("class: ab.cd is NOT cited by zab.cdz (inside a longer word, its tokens elsewhere)",
              classes.get("ab.cd") == "stray")
        check("class: nested_cache is cache (CACHEDIR.TAG)", classes.get("nested_cache") == "cache")
        check("class: keep_me is keep", classes.get("keep_me") == "keep")
        check("class: keep_parent is keep (holds a KEEP path)", classes.get("keep_parent") == "keep")
        check("class: debug is cargo", classes.get("debug") == "cargo")

        # Census and record.
        rc, text = run(cmd_census, ctx, 7)
        check("census: rc 0 and the summary line", rc == 0 and "ARTIFACT-CLEANUP-CENSUS: due=yes" in text)
        check("census: prints the sweep's reach, the nested target named", "sweep reach: 3 Cargo profile" in text
              and "nested_cache" in text)
        rc, text = run(cmd_record, ctx, "a test pass, nothing removed")
        check("record: written", rc == 0 and (root / RECORD_FILE).read_text().count("Last census: **") == 1)
        stamp, age = record_age_hours(ctx)
        check("record: census reads it back as fresh", stamp is not None and age is not None and age < 0.1)
        check("record: a two-line summary is refused", run(cmd_record, ctx, "one\ntwo")[0] == 1)
        ctx.git("add", "-A")
        ctx.git("-c", "user.name=selftest", "-c", "user.email=selftest@invalid", "-c", "commit.gpgsign=false",
                "commit", "-q", "--no-verify", "-m", "record")

        # Path gates, each refused with nothing removed.
        for label, paths, reason in (
            ("a cited directory", ["rust/target/cited_dir"], "cited:"),
            ("a KEEP path", ["rust/target/keep_me"], "keep:"),
            ("inside a KEEP path", ["rust/target/keep_me/sub"], "keep:"),
            ("a directory holding a KEEP path", ["rust/target/keep_parent"], "keep:"),
            ("rust/target itself", ["rust/target"], "not below"),
            ("a cargo profile", ["rust/target/debug"], "cargo:"),
            ("inside a cargo profile", ["rust/target/debug/deps"], "cargo:"),
            ("outside rust/target", ["docs"], "not below"),
            ("an escape by ..", ["rust/target/../docs"], "not below"),
            ("an absolute path outside the repository", ["/"], "outside the repository"),
            ("a missing path", ["rust/target/nothing_here"], "does not exist"),
            ("below a symlinked ancestor", ["rust/target/link_out/notes.md"], "symlinked ancestor"),
        ):
            rc, text = run(cmd_apply, ctx, paths, False, False, 7)
            check(f"apply refuses {label}", rc == 1 and reason in text and "removed " not in text)
        check("refusals removed nothing", all((t / d).exists() for d in ("cited_dir", "keep_me", "keep_parent")))

        # Held file: refused, and the clear path beside it is not removed either (one refusal removes nothing).
        holder = hold(t / "held_dir/file.txt")
        time.sleep(0.5)
        rc, text = run(cmd_apply, ctx, ["rust/target/stray_a", "rust/target/held_dir"], False, False, 7)
        check("apply refuses a held file", rc == 1 and "handles:" in text)
        check("a refusal beside a clear path removes nothing", (t / "stray_a").exists() and (t / "held_dir").exists())
        rc, text = run(cmd_apply, ctx, ["rust/target/held_dir"], True, False, 7)
        check("--allow-cited does not pass a held file", rc == 1 and "handles:" in text)
        holder.kill()
        holder.wait()
        holder = None

        # Repository gates.
        (t / "ci_workflow_local_gate/run.xyz").mkdir(parents=True)
        rc, text = run(cmd_apply, ctx, ["rust/target/stray_a"], False, False, 7)
        check("apply stops beside a mirror run directory", rc == 1 and "push-mirror" in text)
        check("sweep stops beside a mirror run directory", run(cmd_sweep, ctx, False)[0] == 1)
        shutil.rmtree(t / "ci_workflow_local_gate")
        (root / "docs/untracked.md").write_text("dirty\n")
        rc, text = run(cmd_apply, ctx, ["rust/target/stray_a"], False, False, 7)
        check("apply stops on a dirty tree", rc == 1 and "not clean" in text)
        (root / "docs/untracked.md").unlink()
        ctx.git("add", "-f", "rust/target/stray_a/b.bin")
        rc, text = run(cmd_apply, ctx, ["rust/target/stray_a"], False, False, 7)
        check("apply stops on a tracked file under rust/target", rc == 1 and "tracked file" in text)
        ctx.git("rm", "-q", "--cached", "rust/target/stray_a/b.bin")
        jobs.update(rc=1, text="handoff: BLOCKED — a job")
        check("apply stops when the job census fails", run(cmd_apply, ctx, ["rust/target/stray_a"], False, False, 7)[0] == 1)
        jobs.update(rc=0, text="something else")
        rc, text = run(cmd_apply, ctx, ["rust/target/stray_a"], False, False, 7)
        check("apply stops when the job census exits 0 without `handoff: OK`", rc == 1 and "handoff: OK" in text)
        jobs.update(rc=0, text="handoff: OK — stub")

        # Removals that pass.
        rc, text = run(cmd_apply, ctx, ["rust/target/stray_old"], False, False, 7)
        check("apply removes a stray directory", rc == 0 and not (t / "stray_old").exists())
        rc, text = run(cmd_apply, ctx, ["rust/target/cited_dir"], True, False, 7)
        check("apply --allow-cited removes a cited directory", rc == 0 and not (t / "cited_dir").exists())
        rc, text = run(cmd_apply, ctx, [], False, True, 7)
        check("apply --stray removes the stray class only",
              rc == 0 and not (t / "loose_old.out").exists() and not (t / "run.abc-12").exists()
              and all((t / d).exists() for d in ("stray_young", "svpp_pop_k", "nested_cache", "keep_me", "debug")))
        check("apply --stray reports its line", "ARTIFACT-CLEANUP-APPLY: removed=" in text)
        check("a stray symlink is unlinked, its target untouched",
              not os.path.lexists(t / "link_out") and (root / "docs/notes.md").exists())
        check("apply --stray with nothing left removes nothing", "removed=0" in run(cmd_apply, ctx, [], False, True, 7)[1])

        # Sweep: its reach is what its own dry run names, nested profile directories included.
        del sweeps[:]
        rc, text = run(cmd_sweep, ctx, True)
        check("sweep --dry-run runs only the dry run", rc == 0 and sweeps == [True])
        check("sweep --dry-run reports a reach of three, the nested target among them",
              "reach=3" in text and "nested_cache (1)" in text)
        holder = hold(t / "debug/deps/libx.rlib")
        time.sleep(0.5)
        rc, text = run(cmd_sweep, ctx, False)
        check("sweep stops on a held file under debug", rc == 1 and "handles:" in text and False not in sweeps)
        holder.kill()
        holder.wait()
        holder = hold(t / "nested_cache/debug/deps/liby.rlib")
        time.sleep(0.5)
        rc, text = run(cmd_sweep, ctx, False)
        check("sweep stops on a held file in a nested target its dry run names",
              rc == 1 and "nested_cache/debug" in text and False not in sweeps)
        holder.kill()
        holder.wait()
        holder = None
        sweep_reply["value"] = lambda t: (0, '[DEBUG] cleaning: "' + str(t / "debug") + '" with x\n[INFO] Would clean: 0 B')
        rc, text = run(cmd_sweep, ctx, False)
        check("sweep refuses a dry run that does not name the target root", rc == 1 and "reach is unknown" in text)
        sweep_reply["value"] = lambda t: listing(t, extra=("../../outside/debug",))
        rc, text = run(cmd_sweep, ctx, False)
        check("sweep refuses a dry run that names a directory outside the target", rc == 1 and "outside" in text)
        sweep_reply["value"] = listing
        del sweeps[:]
        rc, text = run(cmd_sweep, ctx, False)
        check("sweep runs: the dry run for its reach, then the sweep", rc == 0 and sweeps == [True, False])
    except Exception as error:  # a case that crashes is a failed case, and the summary line is still printed
        failures.append(f"unexpected {type(error).__name__}: {error}")
        print(f"FAIL: unexpected {type(error).__name__}: {error}")
    finally:
        if holder is not None:
            holder.kill()
            holder.wait()
        shutil.rmtree(scratch, ignore_errors=True)
        try:
            scratch.parent.rmdir()  # only when no other self-test is using it
        except OSError:
            pass
    print(f"ARTIFACT-CLEANUP-SELF-TEST: {cases[0]} cases, {len(failures)} failed")
    return 1 if failures else 0


# ----------------------------------------------------------------------------------------------------------------- main

def main(argv):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--self-test", action="store_true")
    sub = parser.add_subparsers(dest="command")
    census = sub.add_parser("census")
    census.add_argument("--stray-days", type=float, default=DEFAULT_STRAY_DAYS)
    apply = sub.add_parser("apply")
    apply.add_argument("--allow-cited", action="store_true")
    apply.add_argument("--stray", action="store_true")
    apply.add_argument("--stray-days", type=float, default=DEFAULT_STRAY_DAYS)
    apply.add_argument("paths", nargs="*")
    sweep = sub.add_parser("sweep")
    sweep.add_argument("--dry-run", action="store_true")
    record = sub.add_parser("record")
    record.add_argument("--summary", required=True)
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    ctx = Context(ROOT)
    try:
        if args.command == "census":
            return cmd_census(ctx, args.stray_days)
        if args.command == "apply":
            return cmd_apply(ctx, args.paths, args.allow_cited, args.stray, args.stray_days)
        if args.command == "sweep":
            return cmd_sweep(ctx, args.dry_run)
        if args.command == "record":
            return cmd_record(ctx, args.summary)
    except Refusal as refusal:
        print(f"REFUSAL: {refusal}")
        return 1
    parser.print_help()
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
