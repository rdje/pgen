#!/usr/bin/env python3
"""REKEY-MOVER-TEXT: a lane row moved in a release's re-key. Did the text the preprocessing service writes for it move?

SV-CORPUS-GRAD.13c.2v.52 (svpp release 1.0.21, the stop of its third chain).

THE QUESTION. `scripts/sv_rekey_movers.py compare` names a row of a pipeline reading whose cells moved. Where the
verdict stands and the byte moved at which the parser refuses the expanded text (`furthest`), one of two things
happened: the release wrote other text before that byte, or the parser reads the same text another way. They are told
apart by reading the row under the previous release's probe and under this release's, with the lane's own context, and
comparing the two expanded texts.

WHAT IT DOES. It asks `stimuli/sv/pipeline_context_args.sh` for the row's flags, as the lane does (the unit files, the
include directories, the symbols, and the profile's library where it stands), runs each probe with `--preprocess
--emit-preprocessed`, and writes into `--out`: `args.txt`, `old.sv`, `new.sv`, `old.err`, `new.err`. Then one line:
  REKEY-MOVER-TEXT: profile=P file=F old_rc=N new_rc=N old_bytes=N new_bytes=N lines_that_differ=N
      differing_inside_block_comments_only=N refused_at_old=N refused_at_new=N moved_by=N
      bytes_shorter_before_the_refusal=N origin_same=yes|no verdict=V
V is one of
  the_text_is_the_same                         the service wrote the same bytes: a moved byte is the parser's
  text_moved_inside_block_comments_only        every line that differs is the same once its block comments are removed,
                                               the refusal's source line and column are the same, and the refusal moved
                                               by exactly the bytes the text before it lost: a row to DECLARE with a
                                               moved position (`sv_rekey_movers.py --declared-movers`, column `position`)
  not_explained                                anything else: read `old.sv` against `new.sv`

WHAT IT DOES NOT SAY. Whether the change inside the comments is right; that is the release's decision and its tests'.
And it reads one row. Which rows a release will move this way is read before the chain from a comparison of the
service's text over the corpus: the rows the parser refuses after the first byte that differs.

USAGE (from the repository root)
  sv_rekey_mover_text.py --old PROBE --new PROBE --profile P --suite S --file REPO_RELATIVE_PATH --out FRESH_DIR
  sv_rekey_mover_text.py --self-test

EXIT 0 the text is the same or moved inside block comments only; 1 not explained; 2 an input is missing, the output
directory exists, or a probe wrote no text.
"""
import argparse
import os
import re
import subprocess
import sys

BLOCK_COMMENT = re.compile(rb"/\*.*?\*/", re.S)
LIBRARY_SUFFIX = {"sv_2017": "", "sv_2023": "_sv2023", "sv_2023_tolerant": "_sv2023_tolerant"}


def compare_texts(old, new, refused_at_old, refused_at_new, origin_same):
    """The counts and the verdict for two expanded texts and the two bytes at which the parser refused them.

    A refusal byte of None means the probe named none (the text was accepted, or refused before the parser)."""
    counts = {"lines_that_differ": 0, "differing_inside_block_comments_only": 0, "bytes_shorter_before_the_refusal": 0}
    moved_by = None if refused_at_old is None or refused_at_new is None else refused_at_old - refused_at_new
    if old == new:
        return counts, moved_by, "the_text_is_the_same"
    old_lines, new_lines = old.split(b"\n"), new.split(b"\n")
    if len(old_lines) != len(new_lines):
        # a line was added or lost: there is no line-by-line account, and a comment that differs does not explain it
        counts["lines_that_differ"] = abs(len(old_lines) - len(new_lines))
        return counts, moved_by, "not_explained"
    offset = 0
    for was, now in zip(old_lines, new_lines):
        if was != now:
            counts["lines_that_differ"] += 1
            if BLOCK_COMMENT.sub(b"", was) == BLOCK_COMMENT.sub(b"", now):
                counts["differing_inside_block_comments_only"] += 1
            if refused_at_old is not None and offset < refused_at_old:
                counts["bytes_shorter_before_the_refusal"] += len(was) - len(now)
        offset += len(was) + 1
    explained = (counts["lines_that_differ"] == counts["differing_inside_block_comments_only"] and origin_same
                 and (moved_by is None or moved_by == counts["bytes_shorter_before_the_refusal"]))
    return counts, moved_by, "text_moved_inside_block_comments_only" if explained else "not_explained"


def self_test():
    passed = failures = 0

    def check(name, got, want):
        nonlocal passed, failures
        ok = got == want
        passed += ok
        failures += not ok
        print(f"  {'PASS' if ok else 'FAIL'}  {name}" + ("" if ok else f": got {got!r}, wanted {want!r}"))

    old = b"a;\ntypedef item t; /* the type item */\nb c\n"
    new = b"a;\ntypedef item t; /* the type T */\nb c\n"
    counts, moved, verdict = compare_texts(old, new, 42, 39, True)
    check("a formal left as written in a block comment before the refusal", (counts["lines_that_differ"], counts["bytes_shorter_before_the_refusal"], moved, verdict),
          (1, 3, 3, "text_moved_inside_block_comments_only"))
    check("the same texts and a refusal that moved by another count", compare_texts(old, new, 42, 40, True)[2], "not_explained")
    check("the same texts and a refusal at another source line", compare_texts(old, new, 42, 39, False)[2], "not_explained")
    check("a comment that differs AFTER the refusal moves no byte", compare_texts(old, new, 2, 2, True)[1:], (0, "text_moved_inside_block_comments_only"))
    check("text that differs outside a comment", compare_texts(b"x /* c */ y\n", b"x /* c */ z\n", 9, 9, True)[2], "not_explained")
    check("equal texts", compare_texts(old, old, 42, 40, True)[2], "the_text_is_the_same")
    check("a line that was lost", compare_texts(b"a\nb\n", b"a\n", None, None, True)[2], "not_explained")
    check("accepted before and after, a comment differs", compare_texts(old, new, None, None, True)[1:], (None, "text_moved_inside_block_comments_only"))
    print(f"REKEY-MOVER-TEXT-SELF-TEST: pass={passed} fail={failures}")
    return 1 if failures else 0


def main():
    if "--self-test" in sys.argv[1:]:
        return self_test()
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--old", required=True, help="the previous release's parseability_probe")
    ap.add_argument("--new", required=True, help="this release's parseability_probe")
    ap.add_argument("--profile", required=True, choices=sorted(LIBRARY_SUFFIX))
    ap.add_argument("--suite", required=True)
    ap.add_argument("--file", required=True, help="the row's path, relative to the repository")
    ap.add_argument("--out", required=True, help="a fresh directory")
    a = ap.parse_args()
    for path in (a.old, a.new, a.file, "stimuli/sv/pipeline_context_args.sh"):
        if not os.path.isfile(path):
            print(f"sv_rekey_mover_text: no such file {path} (run from the repository root)", file=sys.stderr)
            return 2
    if os.path.exists(a.out):
        print(f"sv_rekey_mover_text: {a.out} exists: give a fresh directory", file=sys.stderr)
        return 2
    os.makedirs(a.out)
    env = dict(os.environ)
    library = f"stimuli/sv/characterization/pipeline_library{LIBRARY_SUFFIX[a.profile]}"
    env.setdefault("PGEN_PIPELINE_LIB_DIR", library)
    listed = subprocess.run(["bash", "-c", 'source stimuli/sv/pipeline_context_args.sh; context_args "$1" "$2"', "_", a.suite, a.file],
                            capture_output=True, text=True, env=env)
    if listed.returncode:
        print(f"sv_rekey_mover_text: the context of {a.file} could not be read: {listed.stderr[-300:]}", file=sys.stderr)
        return 2
    flags = [cell for line in listed.stdout.splitlines() if "\t" in line for cell in line.split("\t", 1)]
    open(os.path.join(a.out, "args.txt"), "w", encoding="utf-8").write("\n".join(flags) + "\n")
    read = {}
    for name, probe in (("old", a.old), ("new", a.new)):
        text_path = os.path.join(a.out, f"{name}.sv")
        run = subprocess.run([probe, "--parse", "systemverilog", a.file, "--profile", a.profile, "--preprocess", *flags,
                              "--emit-preprocessed", text_path], capture_output=True)
        open(os.path.join(a.out, f"{name}.err"), "wb").write(run.stderr)
        if not os.path.isfile(text_path):
            print(f"sv_rekey_mover_text: the {name} probe wrote no text (rc={run.returncode}): {run.stderr[-300:].decode('utf-8', 'replace')}", file=sys.stderr)
            return 2
        err = run.stderr.decode("utf-8", "replace")
        at = re.search(r"furthest_position=(\d+)", err)
        origin = re.search(r"\[origin=([^\]]*)\]", err)
        read[name] = (run.returncode, open(text_path, "rb").read(), int(at.group(1)) if at else None, origin.group(1) if origin else "")
    origin_same = read["old"][3] == read["new"][3]
    counts, moved_by, verdict = compare_texts(read["old"][1], read["new"][1], read["old"][2], read["new"][2], origin_same)
    shown = lambda value: "-" if value is None else value
    print(f"REKEY-MOVER-TEXT: profile={a.profile} file={a.file} old_rc={read['old'][0]} new_rc={read['new'][0]} "
          f"old_bytes={len(read['old'][1])} new_bytes={len(read['new'][1])} lines_that_differ={counts['lines_that_differ']} "
          f"differing_inside_block_comments_only={counts['differing_inside_block_comments_only']} "
          f"refused_at_old={shown(read['old'][2])} refused_at_new={shown(read['new'][2])} moved_by={shown(moved_by)} "
          f"bytes_shorter_before_the_refusal={counts['bytes_shorter_before_the_refusal']} "
          f"origin_same={'yes' if origin_same else 'no'} verdict={verdict}")
    return 0 if verdict != "not_explained" else 1


if __name__ == "__main__":
    sys.exit(main())
