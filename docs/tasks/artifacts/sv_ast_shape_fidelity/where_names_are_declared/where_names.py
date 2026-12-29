"""Where each name of declarations.sv sits in a SystemVerilog tree: the table behind the parser book's page "Where Names
Are Declared" (SV-AST-SHAPE-FIDELITY.25's offer to Nexsim, agreed 2026-12-18).

Every name in declarations.sv is unique and spelled `n_*`. For each, every occurrence of its text in the tree is
printed with the innermost object that has a `kind` (or `type`) on its path, the field path from that object to the
text, and the kind of the object above it. The declaring occurrence is the one whose path ends in the declaration's own
field; the others are uses. The tree's object keys are sorted, so key order says nothing of the text's order.

Produce the tree with either backend, then read it:
  parseability_probe --parse-dump-ast systemverilog declarations.sv tree.json --profile sv_2017
  ast_pipeline grammars/systemverilog.ebnf --grammar-profile sv_2017 --interpret-parse declarations.sv \
      --interpret-parse-ast-json tree.json
  python3 where_names.py tree.json > where.txt
Two readings compare with `diff`. Exit 1 if a name of the file is absent from the tree.
"""
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent


def load_tree(path):
    doc = json.loads(Path(path).read_text(encoding="utf-8"))
    # The interpreter wraps the value as {content: {Json: …}}; the probe's dump is the value itself or the same envelope.
    while isinstance(doc, dict) and set(doc) & {"content", "Json"} and "kind" not in doc and "type" not in doc:
        doc = doc.get("content", doc.get("Json"))
        if isinstance(doc, dict) and "Json" in doc:
            doc = doc["Json"]
    return doc


def tag_of(node):
    for key in ("kind", "type"):
        if isinstance(node.get(key), str):
            return node[key]
    return None


def occurrences(value, name, path, out):
    if isinstance(value, str):
        if value == name:
            out.append(path)
    elif isinstance(value, dict):
        for key, child in value.items():
            occurrences(child, name, path + [(key, value)], out)
    elif isinstance(value, list):
        for index, child in enumerate(value):
            occurrences(child, name, path + [(index, value)], out)


def main():
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    tree = load_tree(sys.argv[1])
    source = (HERE / "declarations.sv").read_text(encoding="utf-8")
    names = []
    for match in re.finditer(r"\bn_[a-z0-9_]+\b", source):
        if match.group(0) not in names:
            names.append(match.group(0))
    absent = 0
    for name in names:
        found = []
        occurrences(tree, name, [], found)
        if not found:
            print(f"{name:24} ABSENT")
            absent += 1
            continue
        for path in found:
            tagged = [i for i, (key, node) in enumerate(path) if isinstance(node, dict) and tag_of(node)]
            if not tagged:
                print(f"{name:24} {'-':26} " + "".join(f".{k}" if isinstance(n, dict) else f"[{k}]" for k, n in path))
                continue
            inner = tagged[-1]
            parent = tag_of(path[tagged[-2]][1]) if len(tagged) > 1 else "-"
            below = "".join(f".{k}" if isinstance(n, dict) else f"[{k}]" for k, n in path[inner:])
            print(f"{name:24} {tag_of(path[inner][1]):26} {below:44} in {parent}")
    return 1 if absent else 0


if __name__ == "__main__":
    sys.exit(main())
