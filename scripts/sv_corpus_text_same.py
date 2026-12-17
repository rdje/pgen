#!/usr/bin/env python3
"""CORPUS-TEXT-SAME: does the preprocessing service write the same text for every corpus file before and after a change,
and which rows of the pipeline lanes will a release's re-key therefore name?

SV-CORPUS-GRAD.13c.2v.54, owed item 6 (2026-11-17). Written for svpp release 1.0.21 as a scratch tool; tracked after that
release's third chain stopped 4 h 27 min in on three rows this comparison's own files predicted.

THE QUESTION. A release of the service changes what it writes for some texts. Two builds of `ast_pipeline --preprocess
systemverilog`, the released source's and the working tree's, are each given every file of the SystemVerilog corpus with
the pipeline lane's own context flags (`stimuli/sv/pipeline_context_args.sh`: unit predecessors, include directories,
symbols; no library, the preprocessor reads none). Each file is one of
  same_text                                   both accept, the same bytes
  same_refusal                                both refuse, the same message
  refusal_message_differs                     both refuse, another message
  verdict_accepted_to_refused / _refused_to_accepted
  text_differs_inside_block_comments_only     both accept; the texts are equal once block comments are removed
  text_differs                                both accept; the texts differ outside a block comment

THE SECOND QUESTION, which 1.0.21 did not ask. The re-key (`scripts/sv_rekey_movers.py`) compares every CELL of a lane
row, and a row the parser refuses holds the byte of the expanded text at which it was refused. Text that changes before
that byte moves it, with the verdict standing. So, against the lane's dump as it stands before the release (`--lane`):
  a predicted VERDICT mover   a file the old build accepts and the new refuses (or the reverse)
  a predicted POSITION mover  a file whose text differs, whose lane row is `fail`, and whose first differing byte stands
                              before the row's `furthest` byte
Both are written to `<out>/predicted_movers.tsv` in the form `sv_rekey_movers.py --declared-movers` reads (profile, suite,
relpath, stage, tree, class, position), the path relative to the suite. The verdict rows carry `?` where this tool cannot
know the lane's status after the release (the parser has not run): read each and write its two statuses.

THE THIRD QUESTION (SV-CORPUS-GRAD.13c.2v.55, svpp 1.0.23; `--source-maps`). A lane row the parser refuses also holds
where that byte came from (`file:line:column`), read through the service's source map as the probe reads it
(`origin_of_position`: the chunk that holds the byte, its first column plus the characters before the byte). A release
that changes the map and not the text moves that cell alone. With `--source-maps` each build also writes its map
(`--source-map-json`), and for every file with the same text and another map
  map_differs                                  counted beside the classes above (the file is still `same_text`)
  a predicted ORIGIN mover                     its lane row is `fail` and the two maps name two origins for the row's byte
The rows go to `<out>/predicted_origin_movers.tsv` (profile, suite, relpath, the origin before, the origin after). The
re-key counts such a row as a moved message (`sv_rekey_movers.py --messages-may-move`), which names no row in advance:
this table is what the moved rows are read against after the chain. `origin_before_is_the_lanes=N of M` says how many of
the origins this tool derives from the OLD map are the cell the lane holds, over the refused rows of files whose map
differs: the check that this tool reads a map as the probe does.

WHAT IT DOES NOT SAY. Whether a difference is right. And the prediction reads the text WITHOUT the lane's library, as the
preprocessor does; a row it does not name can still move if the parser's own reading moves, which the chain's sweep reads.

USAGE (from the repository root; both binaries are release builds of `ast_pipeline`, e.g. of `scripts/engine_mini_tree.sh`)
  sv_corpus_text_same.py --old BIN --new BIN --profile sv_2017|sv_2023|sv_2023_tolerant --out FRESH_DIR
                         [--lane stimuli/sv/characterization/pipeline_results<suffix>.tsv] [--jobs 4] [--limit N]
                         [--source-maps]
  sv_corpus_text_same.py --self-test

EXIT 0 the comparison ran (differences are a reading, not a failure); 2 an input is missing, the output directory exists,
or the context could not be derived.
"""
import argparse
import bisect
import collections
import concurrent.futures
import csv
import hashlib
import json
import os
import re
import subprocess
import sys

BLOCK_COMMENT = re.compile(rb"/\*.*?\*/", re.S)
SUMMARY = re.compile(rb"^preprocess summary:.*\n?", re.M)        # a note of the tool, no text: through 2026-12 it stood on standard output
LANE_SUFFIX = {"sv_2017": "", "sv_2023": "_sv2023", "sv_2023_tolerant": "_sv2023_tolerant"}
CORPUS = "stimuli/sv/characterization/results.tsv"


def classify(old, new):
    """The class of one file from two readings, each (exit code, bytes): the text where the code is 0, else the message."""
    if old[0] == 0 and new[0] == 0:
        old, new = ((0, SUMMARY.sub(b"", side[1])) for side in (old, new))
    if old == new:
        return "same_text" if old[0] == 0 else "same_refusal"
    if (old[0] == 0) != (new[0] == 0):
        return f"verdict_{'accepted' if old[0] == 0 else 'refused'}_to_{'accepted' if new[0] == 0 else 'refused'}"
    if old[0] != 0:
        return "refusal_message_differs"
    strip = lambda text: BLOCK_COMMENT.sub(b"", text)
    return "text_differs_inside_block_comments_only" if strip(old[1]) == strip(new[1]) else "text_differs"


def first_difference(old, new):
    """The first byte at which two texts differ; the shorter one's length where one is a prefix of the other."""
    for at, (was, now) in enumerate(zip(old, new)):
        if was != now:
            return at
    return min(len(old), len(new))


def suite_relative(suite, path, known):
    """The path inside its suite, as the re-adjudication table keys it: a key of `known` that ends the path, else the
    part after the suite's directory, else the path."""
    for key in sorted(known.get(suite, ()), key=len, reverse=True):
        if path == key or path.endswith("/" + key):
            return key
    marker = f"/subs/{suite}/"
    return path.split(marker, 1)[1] if marker in path else path


def predict(profile, cls, path, old_text, new_text, lane_row, known):
    """A row of the declared-movers table for one differing file, or None. `lane_row` is the lane's cells before the release."""
    if lane_row is None:
        return None
    suite, status, furthest = lane_row[0], lane_row[1], lane_row[5] if len(lane_row) > 5 else ""
    rel = suite_relative(suite, path, known)
    if cls.startswith("verdict_"):
        after = "pp_fail" if cls.endswith("_to_refused") else "?"
        return [profile, suite, rel, status, after, f"{cls}: read it and write the lane's status after the release", ""]
    if cls.startswith("text_differs") and status == "fail" and furthest.isdigit() and first_difference(old_text, new_text) < int(furthest):
        return [profile, suite, rel, "fail", "fail", f"the refusal stands at another byte of the expanded text ({cls})", "moved"]
    return None


def origin_of_position(entries, text, position, root):
    """The probe's `origin_of_position`: `file:line:column` of byte `position` of the expanded text `text` (bytes), read
    through the source map `entries` (the list `--source-map-json` writes), or None where no chunk starts at or before
    it. The column is the chunk's first column plus the CHARACTERS between the chunk's start and the byte; a byte that
    is no character boundary counts none, as the probe's slice does."""
    if not entries:
        return None
    index = bisect.bisect_right([entry["output_start"] for entry in entries], position) - 1
    if index < 0:
        return None
    entry = entries[index]
    end = min(entry["output_end"], len(text))
    clamped = max(min(position, end), entry["output_start"])
    try:
        chars = len(text[entry["output_start"]:clamped].decode("utf-8"))
    except UnicodeDecodeError:
        chars = 0
    name = entry["source"]["file"]
    if root and name.startswith(root):
        name = name[len(root):].lstrip("/")
    return f"{name}:{entry['source']['line']}:{entry['source']['column_start'] + chars}"


def self_test():
    passed = failed = 0

    def check(name, got, want):
        nonlocal passed, failed
        ok = got == want
        passed += ok
        failed += not ok
        print(f"  {'PASS' if ok else 'FAIL'}  {name}" + ("" if ok else f": got {got!r}, wanted {want!r}"))

    old, new = b"a;\nt x; /* type item */\nb c\n", b"a;\nt x; /* type T */\nb c\n"
    check("equal texts", classify((0, old), (0, old)), "same_text")
    check("equal refusals", classify((3, b"m"), (3, b"m")), "same_refusal")
    check("another message", classify((3, b"m"), (3, b"n")), "refusal_message_differs")
    check("accepted, then refused", classify((0, old), (3, b"m")), "verdict_accepted_to_refused")
    check("refused, then accepted", classify((3, b"m"), (0, old)), "verdict_refused_to_accepted")
    check("a comment that differs", classify((0, old), (0, new)), "text_differs_inside_block_comments_only")
    check("text that differs outside a comment", classify((0, b"x /* c */ y\n"), (0, b"x /* c */ z\n")), "text_differs")
    check("the summary line is no text", classify((0, b"x\npreprocess summary: bytes=2\n"), (0, b"x\npreprocess summary: bytes=3\n")),
          "same_text")
    check("a build that writes no summary", classify((0, b"x\npreprocess summary: bytes=2\n"), (0, b"x\n")), "same_text")
    check("the first differing byte", first_difference(old, new), 16)
    check("a prefix differs at its end", first_difference(b"ab", b"abc"), 2)
    known = {"s": {"t/a.sv"}}
    lane = ["s", "fail", "stimuli/sv/subs/s/t/a.sv", "0.1", "1", "40", "inc.svh:3:4"]
    check("a refusal after the differing byte is a position mover",
          predict("sv_2017", "text_differs_inside_block_comments_only", lane[2], old, new, lane, known),
          ["sv_2017", "s", "t/a.sv", "fail", "fail", "the refusal stands at another byte of the expanded text (text_differs_inside_block_comments_only)", "moved"])
    check("a refusal before the differing byte moves nothing",
          predict("sv_2017", "text_differs", lane[2], old, new, lane[:5] + ["7", ""], known), None)
    check("a file the parser accepts holds no byte to move",
          predict("sv_2017", "text_differs", lane[2], old, new, ["s", "pass", lane[2], "0.1", "0", "", ""], known), None)
    check("a file the new build refuses is a verdict mover",
          predict("sv_2017", "verdict_accepted_to_refused", lane[2], old, b"m", lane, known)[3:5], ["fail", "pp_fail"])
    check("a path with no known key is cut at its suite's directory", suite_relative("q", "stimuli/sv/subs/q/x/y.sv", {}), "x/y.sv")
    check("a file with no lane row predicts nothing", predict("sv_2017", "text_differs", "p", old, new, None, known), None)
    entry = lambda start, end, line, first: {"output_start": start, "output_end": end,
                                             "source": {"file": "/r/f.sv", "line": line, "column_start": first, "column_end": first + end - start - 1}}
    text = b" b */ wire w;\n"
    was, now = [entry(0, 5, 2, 1), entry(5, 14, 2, 1)], [entry(0, 5, 2, 1), entry(5, 14, 2, 6)]
    check("a byte of a cut line's rest, mapped from column 1", origin_of_position(was, text, 6, "/r"), "f.sv:2:2")
    check("the same byte, mapped to where it stands", origin_of_position(now, text, 6, "/r"), "f.sv:2:7")
    check("a byte before the cut is mapped alike", (origin_of_position(was, text, 3, "/r"), origin_of_position(now, text, 3, "/r")), ("f.sv:2:4", "f.sv:2:4"))
    check("a byte past the text lands on the last chunk's end", origin_of_position(now, text, 99, "/r"), "f.sv:2:15")
    check("a character of two bytes is one column", origin_of_position([entry(0, 6, 1, 1)], "a\u00e9b;\n".encode(), 3, "/r"), "f.sv:1:3")
    check("a byte inside a character counts no column", origin_of_position([entry(0, 6, 1, 1)], "a\u00e9b;\n".encode(), 2, "/r"), "f.sv:1:1")
    check("no map names no origin", origin_of_position([], text, 3, "/r"), None)
    print(f"SV-CORPUS-TEXT-SAME-SELF-TEST: pass={passed} fail={failed}")
    return 1 if failed else 0


def context_rows(rows):
    """{path: [flag, value, ...]} from the lane's own context tables, in one shell."""
    script = ('source stimuli/sv/pipeline_context_args.sh; while IFS=$\'\\t\' read -r suite rel; do [ -n "$rel" ] || continue; '
              'context_args "$suite" "$rel" | awk -F\'\\t\' -v r="$rel" \'NF>=2 { printf "%s\\t%s\\t%s\\n", r, $1, $2 }\'; done')
    env = dict(os.environ)
    env.pop("PGEN_PIPELINE_LIB_DIR", None)                       # no library: the preprocessor reads none
    done = subprocess.run(["bash", "-c", script], input="".join(f"{suite}\t{path}\n" for suite, path in rows),
                          capture_output=True, text=True, env=env)
    if done.returncode:
        raise RuntimeError(f"the context could not be derived: {done.stderr[-300:]}")
    flags = collections.defaultdict(list)
    for line in done.stdout.split("\n"):
        cells = line.split("\t")
        if len(cells) == 3:
            flags[cells[0]] += [cells[1], cells[2]]
    return flags


def main():
    if "--self-test" in sys.argv[1:]:
        return self_test()
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--old", required=True, help="the released source's ast_pipeline")
    ap.add_argument("--new", required=True, help="the working tree's ast_pipeline")
    ap.add_argument("--profile", required=True, choices=sorted(LANE_SUFFIX))
    ap.add_argument("--out", required=True, help="a fresh directory")
    ap.add_argument("--lane", help="the lane's dump before the release (default: the tracked path of the profile's lane)")
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--limit", type=int, default=0, help="read the first N corpus files only (a trial)")
    ap.add_argument("--source-maps", action="store_true", help="compare the two builds' source maps too and predict the origin movers")
    a = ap.parse_args()
    lane_path = a.lane or f"stimuli/sv/characterization/pipeline_results{LANE_SUFFIX[a.profile]}.tsv"
    for path in (a.old, a.new, CORPUS, lane_path, "stimuli/sv/pipeline_context_args.sh"):
        if not os.path.isfile(path):
            print(f"sv_corpus_text_same: no such file {path} (run from the repository root)", file=sys.stderr)
            return 2
    if os.path.exists(a.out):
        print(f"sv_corpus_text_same: {a.out} exists: give a fresh directory", file=sys.stderr)
        return 2
    csv.field_size_limit(1 << 30)
    read_rows = lambda path: [row for row in csv.reader(open(path, encoding="utf-8", errors="replace"), delimiter="\t", quoting=csv.QUOTE_NONE)]
    corpus = [(row[0], row[2]) for row in read_rows(CORPUS) if len(row) >= 3 and row[0] != "suite"]
    if a.limit:
        corpus = corpus[:a.limit]
    lane = {row[2]: row for row in read_rows(lane_path) if len(row) >= 3 and row[0] != "suite"}
    known = collections.defaultdict(set)
    table = "stimuli/sv/characterization/pipeline_readjudication.tsv"
    if os.path.isfile(table):
        for row in read_rows(table):
            if len(row) >= 2:
                known[row[0]].add(row[1])
    try:
        flags = context_rows(corpus)
    except RuntimeError as error:
        print(f"sv_corpus_text_same: {error}", file=sys.stderr)
        return 2
    os.makedirs(a.out)

    root = os.getcwd()
    maps_dir = os.path.join(a.out, "maps")
    if a.source_maps:
        os.makedirs(maps_dir)

    def read(binary, path, map_path=None):
        extra = ["--source-map-json", map_path] if map_path else []
        try:
            done = subprocess.run([binary, path, "--preprocess", "systemverilog", "--profile", a.profile, *flags.get(path, []), *extra],
                                  capture_output=True, timeout=900)
        except subprocess.TimeoutExpired:
            return ("timeout", b"")
        return (done.returncode, done.stdout if done.returncode == 0 else done.stderr)

    def one(row):
        suite, path = row
        stem = hashlib.sha256(path.encode()).hexdigest()[:16]
        old_map, new_map = (os.path.join(maps_dir, f"{stem}.{side}.map.json") for side in ("old", "new"))
        if a.source_maps:
            # the tool prints the map's path on its standard output: both builds write to ONE path, one after the other,
            # so the two outputs are compared as texts, and each map is kept under its own name
            shared = os.path.join(maps_dir, f"{stem}.map.json")
            old = read(a.old, path, shared)
            if os.path.exists(shared):
                os.replace(shared, old_map)
            new = read(a.new, path, shared)
            if os.path.exists(shared):
                os.replace(shared, new_map)
        else:
            old, new = read(a.old, path), read(a.new, path)
        cls = classify(old, new)
        origin_row = None
        map_differs = False
        if a.source_maps:
            if cls == "same_text" and os.path.exists(old_map) and os.path.exists(new_map):
                was, now = json.load(open(old_map, encoding="utf-8")), json.load(open(new_map, encoding="utf-8"))
                map_differs = was != now
                lane_row = lane.get(path)
                if map_differs and lane_row is not None and lane_row[1] == "fail" and len(lane_row) > 6 and lane_row[5].isdigit():
                    position = int(lane_row[5])
                    before, after = origin_of_position(was, old[1], position, root), origin_of_position(now, new[1], position, root)
                    origin_row = (suite_relative(lane_row[0], path, known), lane_row[0], lane_row[6], before, after)
            if not map_differs:
                for name in (old_map, new_map):
                    if os.path.exists(name):
                        os.remove(name)
        if cls.startswith("same"):
            return path, cls, None, map_differs, origin_row
        open(os.path.join(a.out, stem + ".old.txt"), "wb").write(old[1])
        open(os.path.join(a.out, stem + ".new.txt"), "wb").write(new[1])
        return path, cls, predict(a.profile, cls, path, old[1], new[1], lane.get(path), known), map_differs, origin_row

    counts, differences, predicted = collections.Counter(), [], []
    map_files, origin_rows = [], []
    with concurrent.futures.ThreadPoolExecutor(max_workers=a.jobs) as pool:
        for path, cls, row, map_differs, origin_row in pool.map(one, corpus):
            counts[cls] += 1
            if not cls.startswith("same"):
                differences.append((cls, path))
            if row:
                predicted.append(row)
            if map_differs:
                map_files.append(path)
            if origin_row:
                origin_rows.append(origin_row)
    with open(os.path.join(a.out, "differences.tsv"), "w", encoding="utf-8") as out:
        for cls, path in sorted(differences):
            out.write(f"{cls}\t{path}\t{hashlib.sha256(path.encode()).hexdigest()[:16]}\n")
    with open(os.path.join(a.out, "predicted_movers.tsv"), "w", encoding="utf-8") as out:
        out.write(f"# Derived by scripts/sv_corpus_text_same.py: profile {a.profile}, the lane before the release {lane_path}\n")
        out.write("profile\tsuite\trelpath\tstage\ttree\tclass\tposition\n")
        for row in sorted(predicted):
            out.write("\t".join(row) + "\n")
    print(f"CORPUS-TEXT-SAME: profile={a.profile} files={len(corpus)} " + " ".join(f"{k}={v}" for k, v in sorted(counts.items())))
    refused_rows = sum(1 for cls, path in differences if cls.startswith("text_differs") and lane.get(path, ["", ""])[1] == "fail")
    print(f"MOVERS-PREDICTED: profile={a.profile} texts_that_differ={sum(1 for cls, _ in differences if cls.startswith('text_differs'))} "
          f"of_those_refused_by_the_parser={refused_rows} position={sum(1 for row in predicted if row[6] == 'moved')} "
          f"verdict={sum(1 for row in predicted if row[6] != 'moved')} table={os.path.join(a.out, 'predicted_movers.tsv')}")
    for cls, path in sorted(differences)[:40]:
        print(f"  {cls}\t{path}")
    if a.source_maps:
        with open(os.path.join(a.out, "map_differs.tsv"), "w", encoding="utf-8") as out:
            for path in sorted(map_files):
                out.write(f"{path}\t{hashlib.sha256(path.encode()).hexdigest()[:16]}\n")
        movers = sorted(row for row in origin_rows if row[3] != row[4])
        with open(os.path.join(a.out, "predicted_origin_movers.tsv"), "w", encoding="utf-8") as out:
            out.write(f"# Derived by scripts/sv_corpus_text_same.py --source-maps: profile {a.profile}, the lane before the release {lane_path}\n")
            out.write("profile\tsuite\trelpath\torigin_before\torigin_after\n")
            for rel, suite, _, before, after in movers:
                out.write(f"{a.profile}\t{suite}\t{rel}\t{before}\t{after}\n")
        agree = sum(1 for row in origin_rows if row[2] == row[3])
        print(f"ORIGIN-MOVERS-PREDICTED: profile={a.profile} same_text_files_whose_map_differs={len(map_files)} "
              f"of_those_refused_by_the_parser={len(origin_rows)} origin_moves={len(movers)} "
              f"origin_before_is_the_lanes={agree} of {len(origin_rows)} table={os.path.join(a.out, 'predicted_origin_movers.tsv')}")
        for rel, suite, lane_origin, before, after in movers[:40]:
            print(f"  {suite}\t{rel}\t{before} -> {after}" + ("" if lane_origin == before else f"   (the lane holds {lane_origin})"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
