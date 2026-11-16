#!/usr/bin/env python3
"""SV-CORPUS-GRAD.13c.2v.52 - the fragments the preprocessor grammar's own parser gives each define's macro text, read through
the interpreter (no build of a parser needed).

  fragments.py [--bin rust/target/debug/ast_pipeline] [--grammar grammars/systemverilog_preprocessor.ebnf] [--profile sv_2017] <text>...

One line per define: `FRAGMENTS: <text>: define <n>: kind:'text' | kind:'text' ...`. A fragment's text is written with its
layout (the white space and comments before it) in brackets. `refused` where the parser refuses the text.
"""
import argparse
import json
import os
import subprocess
import sys
import tempfile


def tree(binary, grammar, profile, path):
    with tempfile.TemporaryDirectory(dir=os.environ.get("PGEN_FRAGMENTS_TMP", "rust/target")) as scratch:
        dump = os.path.join(scratch, "tree.json")
        run = subprocess.run([binary, grammar, "--interpret-parse", path, "--interpret-parse-ast-json", dump, "--grammar-profile", profile],
                             capture_output=True, text=True, errors="replace", timeout=600)
        if "accepted=true" not in run.stdout or not os.path.exists(dump) or not os.path.getsize(dump):
            return None
        doc = json.load(open(dump, encoding="utf-8"))
        return doc["content"]["Json"] if isinstance(doc, dict) and "content" in doc else doc


def fragments(node, out):
    if isinstance(node, dict):
        if isinstance(node.get("fragments"), list):
            row = []
            for fragment in node["fragments"]:
                if not isinstance(fragment, dict):
                    continue
                body = fragment.get("body")
                layout, text = (body[0], body[1]) if isinstance(body, list) and len(body) == 2 else ([], body)
                layout = "".join(piece for piece in layout if isinstance(piece, str)) if isinstance(layout, list) else str(layout)
                row.append(f"{fragment.get('kind')}:[{layout!r}]{text!r}")
            out.append(row)
        for value in node.values():
            fragments(value, out)
    elif isinstance(node, list):
        for value in node:
            fragments(value, out)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", default="rust/target/debug/ast_pipeline")
    ap.add_argument("--grammar", default="grammars/systemverilog_preprocessor.ebnf")
    ap.add_argument("--profile", default="sv_2017")
    ap.add_argument("texts", nargs="+")
    args = ap.parse_args()
    if not os.access(args.bin, os.X_OK):
        sys.exit(f"fragments.py: no interpreter at {args.bin}")
    print(f"# grammar {args.grammar} profile {args.profile}")
    for path in args.texts:
        name = os.path.basename(path)
        found = tree(args.bin, args.grammar, args.profile, path)
        if found is None:
            print(f"FRAGMENTS: {name}: refused")
            continue
        rows = []
        fragments(found, rows)
        for index, row in enumerate(rows):
            print(f"FRAGMENTS: {name}: define {index}: " + " | ".join(row))


if __name__ == "__main__":
    main()
