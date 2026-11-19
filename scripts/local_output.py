"""Is an output TRACKED, or a LOCAL OUTPUT a run writes? One answer for the tools that read outputs (REPO-HYGIENE.3).

Since PGEN-REPO-HYGIENE-0008 the pages and records a release chain re-derives are untracked and ignored: a fresh checkout
has none of them. A reader of such a file follows the rule decided in REPO-HYGIENE.3 (docs/tasks/REPO-HYGIENE.md):

  - a path the INDEX holds is tracked: absent from the tree, it is a broken checkout, and the reader FAILS;
  - a path the index does not hold is a local output: absent, the reader WRITES it when the inputs to do so are at hand
    and it costs seconds, and otherwise says NOT EVALUATED by name, with the command that writes it.

The test reads the index (`git ls-files --error-unmatch`), so a staged new file counts as tracked. A git that cannot
answer counts as tracked too: excusing an absent file needs a reading, never the lack of one.

    sys.path.insert(0, str(ROOT / "scripts")); from local_output import is_tracked
"""
import subprocess
from pathlib import Path


def is_tracked(root, path) -> bool:
    """True when the index of the repository at `root` holds `path` (absolute, or relative to `root`)."""
    root = Path(root).resolve()
    candidate = Path(path)
    if not candidate.is_absolute():
        candidate = root / candidate
    try:
        rel = candidate.resolve().relative_to(root)
    except ValueError:
        return True  # outside the repository: not a local output of it
    try:
        proc = subprocess.run(["git", "-C", str(root), "ls-files", "--error-unmatch", "--", str(rel)],
                              capture_output=True, text=True)
    except OSError:
        return True
    if proc.returncode == 0:
        return True
    return "did not match any file" not in proc.stderr


if __name__ == "__main__":   # for the shell doctrines:  python3 scripts/local_output.py is-tracked PATH  (0 tracked, 1 local)
    import sys
    if len(sys.argv) != 3 or sys.argv[1] != "is-tracked":
        print("usage: local_output.py is-tracked PATH   (exit 0: the index holds it; 1: a local output; 2: usage)", file=sys.stderr)
        sys.exit(2)
    sys.exit(0 if is_tracked(Path(__file__).resolve().parents[1], sys.argv[2]) else 1)
