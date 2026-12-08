#!/usr/bin/env python3
"""Two grammars, one list of patterns, no compile (REGEX-PCRE2-FIDELITY ROUTED-IN-5, part 3, the extended class).

For each pattern it prints
  - PCRE2's verdict: `pcre2test` under default options, the pattern alone;
  - the verdict of the grammar interpreter on the OLD grammar and on the NEW one
    (`ast_pipeline GRAMMAR --interpret-parse FILE`: the grammar alone, no post-parse validator, no build);
  - where both grammars accept, whether the typed trees are identical
    (`--interpret-parse-ast-json`; on 2026-11-23 the interpreter's tree of `(?[ [a] + \\n ])` under the released grammar
    was equal to the release probe's tree, the whole tree).
So a candidate grammar is read for its verdicts AND for the trees it moves before anything is generated or built.

  shape_harness.py OLD.ebnf NEW.ebnf PATTERNS.txt [--profile P] [--show] [--template T]... [--from-oracle SUBSTRING]

  PATTERNS.txt       one pattern per line; a line that begins with `#` is a comment. `-` reads no file (with --from-oracle).
  --template T       ask T with `{}` replaced by each line instead of the line itself (repeatable): `--template '(?[{}])'`
  --from-oracle S    add the oracle's one-line patterns that contain S (the tracked corpus of the PCRE2 compile oracle)
  --profile P        the grammar profile for both grammars (default: the grammar's default profile)
  --show             print every pattern, not only the disagreements with PCRE2 and the moved trees

Reads: PGEN_PCRE2TEST (default `pcre2test` in PATH), PGEN_AST_PIPELINE (default rust/target/debug/ast_pipeline, built
with `--features "generated_parsers ebnf_dual_run"`). Scratch files go under rust/target/regex_extended_class_harness.
Prints `SHAPE-HARNESS: …` last. EXIT 0: it is a reading, not a gate.

THE INTERPRETER MUST BE AS NEW AS THE SOURCES. The default path holds a pinned binary most of the time: the release
chains put the measured build of the SystemVerilog lanes back there. On 2026-12-08 that build was sixteen days old; it
did not know the predicate that bounds the nesting depth, and read the 13 deepest rows of `depth_cases.txt` as
accepted, on the released grammar too. So the first line printed names the binary and its build time, and the harness
stops (EXIT 2, nothing read) when the binary is older than the newest file under rust/src. Give a current build in
PGEN_AST_PIPELINE (each regex release keeps its own under rust/target/routed_in_5/g5/bin). To read with an older
engine on purpose, set PGEN_AST_PIPELINE_ALLOW_OLD=1: the line then says so.
"""
import json
import os
import subprocess
import sys
import time
from pathlib import Path

REPO = Path(__file__).resolve().parents[5]
SCRATCH = REPO / "rust" / "target" / "regex_extended_class_harness"
PCRE2TEST = os.environ.get("PGEN_PCRE2TEST", "pcre2test")
PIPELINE = os.environ.get("PGEN_AST_PIPELINE", str(REPO / "rust/target/debug/ast_pipeline"))
ORACLE = REPO / "regex_corpus_bundle/corpus/pcre2/canonical/pcre2_compile_oracle_cases.jsonl"
DELIMITERS = "/!\"'`-=_:;,%&@~"


def interpreter_line():
    """The line that names the interpreter, and whether it is older than the newest source file of the engine."""
    stamp = lambda seconds: time.strftime("%Y-%m-%d %H:%M UTC", time.gmtime(seconds))
    built = os.stat(PIPELINE).st_mtime
    newest = max((f.stat().st_mtime, f) for f in (REPO / "rust" / "src").rglob("*.rs"))
    stale = built < newest[0]
    line = (f"interpreter: {PIPELINE} built {stamp(built)}; newest source {newest[1].relative_to(REPO)} "
            f"{stamp(newest[0])}" + ("; OLDER THAN THE SOURCES" if stale else ""))
    return line, stale


def option(name, repeat=False):
    values = [sys.argv[i + 1] for i, a in enumerate(sys.argv[:-1]) if a == name]
    return values if repeat else (values[0] if values else None)


def pcre2(pattern):
    """`pcre2test`'s compile verdict. A pattern that ends in a backslash is written `/…/\\`: the manual of the pinned
    release, "If the terminating delimiter is immediately followed by a backslash … then a backslash is added to the
    end of the pattern". Written `/…\\/` the delimiter would be escaped and another pattern asked."""
    delimiter = next((d for d in DELIMITERS if d not in pattern), None)
    if delimiter is None:
        return "not asked"
    trailing = len(pattern) - len(pattern.rstrip("\\"))
    text = f"{delimiter}{pattern[:-1]}{delimiter}\\\n" if trailing % 2 == 1 else f"{delimiter}{pattern}{delimiter}\n"
    run = subprocess.run([PCRE2TEST], input=text, capture_output=True, text=True)
    for line in run.stdout.split("\n"):
        if line.startswith("Failed: error "):
            return "fail " + line.split()[2]
    return "ok"


def interpret(grammar, pattern, tag, profile):
    source, out = SCRATCH / "pattern.re", SCRATCH / f"tree_{tag}.json"
    source.write_text(pattern, encoding="utf-8")
    if out.exists():
        out.unlink()
    command = [PIPELINE, grammar, "--interpret-parse", str(source), "--interpret-parse-ast-json", str(out)]
    if profile:
        command += ["--grammar-profile", profile]
    run = subprocess.run(command, capture_output=True, text=True)
    line = [l for l in (run.stdout + run.stderr).split("\n") if l.startswith("INTERPRET-PARSE: grammar")]
    if not line:
        return "error", None
    if "accepted=true" in line[0]:
        return "ok", json.loads(out.read_text(encoding="utf-8")) if out.exists() else None
    return "fail@" + line[0].split("furthest_position=")[1].split()[0], None


def extended_class_node(node):
    if isinstance(node, dict):
        if node.get("kind") == "extended_class":
            return node
        node = list(node.values())
    if isinstance(node, list):
        for child in node:
            found = extended_class_node(child)
            if found:
                return found
    return None


def main():
    if len(sys.argv) < 4:
        sys.exit(__doc__)
    old, new, listing = sys.argv[1:4]
    profile, show = option("--profile"), "--show" in sys.argv
    lines = [] if listing == "-" else [l for l in Path(listing).read_text(encoding="utf-8").split("\n") if l and not l.startswith("#")]
    templates = option("--template", repeat=True)
    patterns = [t.replace("{}", l) for l in lines for t in templates] if templates else list(lines)
    needle = option("--from-oracle")
    if needle:
        seen = set(patterns)
        for row in ORACLE.read_text(encoding="utf-8").split("\n"):
            if row.strip():
                case = json.loads(row)
                text = case["pattern"]
                if needle in text and "\n" not in text and "hex" not in (case["compile"]["options"] or []) and text not in seen:
                    seen.add(text)
                    patterns.append(text)
    line, stale = interpreter_line()
    print(line)
    if stale and os.environ.get("PGEN_AST_PIPELINE_ALLOW_OLD") != "1":
        print("SHAPE-HARNESS: NOT READ: the interpreter is older than the sources (see the head of this file)")
        sys.exit(2)
    SCRATCH.mkdir(parents=True, exist_ok=True)
    agree = same = both = moved = newly = lost = 0
    for pattern in patterns:
        want = pcre2(pattern)
        old_verdict, old_tree = interpret(old, pattern, "old", profile)
        new_verdict, new_tree = interpret(new, pattern, "new", profile)
        as_pcre2 = (new_verdict == "ok") == (want == "ok")
        agree += as_pcre2
        note = ""
        if old_verdict == "ok" and new_verdict == "ok":
            both += 1
            if old_tree == new_tree:
                same += 1
            else:
                moved += 1
                note = "TREE MOVED"
        elif new_verdict == "ok":
            newly += 1
            note = "newly accepted"
        elif old_verdict == "ok":
            lost += 1
            note = "newly refused"
        if show or not as_pcre2 or note == "TREE MOVED":
            print(f"{'    ' if as_pcre2 else 'DIFF'} pcre2={want:<9} old={old_verdict:<8} new={new_verdict:<8} {note:<15} {pattern!r}")
            if note == "TREE MOVED":
                print("       old:", json.dumps(extended_class_node(old_tree) or old_tree)[:300])
                print("       new:", json.dumps(extended_class_node(new_tree) or new_tree)[:300])
    print(f"SHAPE-HARNESS: patterns={len(patterns)} new_agrees_with_pcre2={agree} both_accept={both} trees_identical={same} "
          f"trees_moved={moved} newly_accepted={newly} newly_refused={lost} profile={profile or 'default'}")


if __name__ == "__main__":
    main()
