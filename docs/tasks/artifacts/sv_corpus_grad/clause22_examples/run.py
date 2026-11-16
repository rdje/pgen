#!/usr/bin/env python3
"""SV-CORPUS-GRAD.13c.2v.50, owed item 5 - the examples a standard prints under its compiler-directive clause, read by the
preprocessor grammar's own parser and by the preprocess-then-parse pipeline under each reader of the service.

  run.py <examples file> [--profile sv_2023] [--probe rust/target/release/parseability_probe] [--out rust/target/svpp_c22]

One line per example and reader:
  CLAUSE22: name=… profile=… reader=tree|stage expect=… oracle=… parser_rc=… rc=… verdict=ok|DIFFERS [what differs]
and a total. `rc` is the pipeline's exit code: 3 the preprocessor refused, 1 the SystemVerilog parser refused the expanded
text (most examples are fragments, so 1 says nothing about the preprocessor), 0 passed, 101 the process panicked. Exit 1 if
any line reads DIFFERS. The expectations are written in the examples file's header.
The expanded text is compared with the standard's after comments and white space outside string literals are removed from both.
"""
import argparse
import os
import re
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "..", ".."))


def blocks(path):
    """(name, lines, expect, oracle, text, expected-or-None) per `@@` block; `#` lines are notes."""
    out, head, text, expected, into = [], None, [], None, None
    for line in open(path, encoding="utf-8").read().split("\n"):
        if line.startswith("@@="):
            expected, into = [], "expected"
        elif line.startswith("@@ "):
            if head:
                out.append(head + ("\n".join(text) + "\n", None if expected is None else "\n".join(expected) + "\n"))
            head = tuple(cell.strip() for cell in line[3:].split("|"))
            if len(head) != 4:
                sys.exit(f"run.py: a header does not have four cells: {line}")
            text, expected, into = [], None, "text"
        elif line.startswith("#") and into != "expected" and (head is None or not text or into == "text" and line.startswith("# ")):
            continue
        elif into == "text":
            text.append(line)
        elif into == "expected":
            expected.append(line)
    if head:
        out.append(head + ("\n".join(text) + "\n", None if expected is None else "\n".join(expected) + "\n"))
    for block in out:
        # the container ends each block with the blank before the next header: drop trailing blank lines
        pass
    return [(n, l, e, o, t.rstrip("\n") + "\n", None if x is None else x.rstrip("\n") + "\n") for n, l, e, o, t, x in out]


def normal(text, triple):
    """`text` with comments and with white space outside string literals removed."""
    out, i, n = [], 0, len(text)
    while i < n:
        c = text[i]
        if triple and text.startswith('"""', i):
            j = i + 3
            while j < n and not text.startswith('"""', j):
                j += 2 if text[j] == "\\" else 1
            out.append(text[i:j + 3]); i = j + 3
        elif c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            out.append(text[i:j + 1]); i = j + 1
        elif text.startswith("//", i):
            j = text.find("\n", i)
            i = n if j < 0 else j
        elif text.startswith("/*", i):
            j = text.find("*/", i + 2)
            i = n if j < 0 else j + 2
        elif c.isspace():
            i += 1
        else:
            out.append(c); i += 1
    return "".join(out)


ap = argparse.ArgumentParser()
ap.add_argument("examples")
ap.add_argument("--profile", default="sv_2023")
ap.add_argument("--probe", default="rust/target/release/parseability_probe")
ap.add_argument("--out", default="rust/target/svpp_c22")
args = ap.parse_args()
os.chdir(ROOT)
out_dir = os.path.join(args.out, args.profile)
os.makedirs(out_dir, exist_ok=True)
sha = subprocess.run(["shasum", "-a", "256", args.probe], capture_output=True, text=True).stdout[:12]
print(f"# probe sha256 {sha} profile {args.profile} examples {os.path.basename(args.examples)}")
triple = args.profile.startswith("sv_2023")
total = differs = 0
for name, lines, expect, oracle, text, expected in blocks(args.examples):
    source = os.path.join(out_dir, name + ".sv")
    open(source, "w", encoding="utf-8", newline="").write(text)
    parser_rc = subprocess.run([args.probe, "--parse", "systemverilog_preprocessor", source, "--profile", args.profile],
                               capture_output=True, text=True, errors="replace").returncode
    for reader in ("tree", "stage"):
        emitted = os.path.join(out_dir, f"{name}.{reader}.txt")
        if os.path.exists(emitted):
            os.unlink(emitted)
        run = subprocess.run([args.probe, "--parse", "systemverilog", source, "--profile", args.profile, "--preprocess",
                              "--expander", reader, "--emit-preprocessed", emitted], capture_output=True, text=True, errors="replace")
        rc = run.returncode
        last = (run.stdout + run.stderr).strip().split("\n")[-1].replace(ROOT + "/", "").replace(out_dir + "/", "")
        what = ""
        for kind in expect.split("+"):
            if what:
                break
            if kind == "syntax":
                what = "" if parser_rc == 0 else "the preprocessor parser refuses the text"
            elif kind == "illegal":
                what = "" if rc == 3 else "the preprocessor does not refuse it"
            elif kind == "refused":
                what = "" if rc != 0 else "the pipeline passes it"
            elif kind == "passes":
                what = "" if rc == 0 else f"the pipeline does not pass (rc {rc}): " + last[:160]
            elif kind in ("legal", "expands"):
                if parser_rc != 0:
                    what = "the preprocessor parser refuses the text"
                elif rc == 3:
                    what = "the preprocessor refuses it: " + re.sub(r"^preprocess_failed for grammar 'systemverilog' on '[^']*': ", "", last)[:160]
                elif rc not in (0, 1):
                    what = f"the pipeline ended with exit code {rc}: " + last[:160]
                elif kind == "expands":
                    got = open(emitted, encoding="utf-8", errors="replace").read() if os.path.exists(emitted) else ""
                    if normal(got, triple) != normal(expected, triple):
                        what = "the expanded text differs: " + repr(" ".join(got.split()))[:200]
            else:
                sys.exit(f"run.py: unknown expectation {kind} at {name}")
        total += 1
        differs += bool(what)
        print(f"CLAUSE22: name={name} profile={args.profile} reader={reader} expect={expect} oracle={oracle} parser_rc={parser_rc} rc={rc} "
              f"verdict={'DIFFERS ' + what if what else 'ok'}")
print(f"CLAUSE22-TOTAL: profile={args.profile} examples={total // 2} readings={total} ok={total - differs} differs={differs}")
sys.exit(1 if differs else 0)
