#!/usr/bin/env python3
"""ANNOTATION-PLACEMENT.1 census: every directive written inside a rule body of the shipped grammars.

A directive at the start of a rule's own alternative lands in `branch_semantic_annotations`; one in the middle of an
alternative, or anywhere inside a nested group (`group_depth` >= 1), lands in
`branch_mid_sequence_semantic_annotations` (measured 2026-12-22). This lists each, with the placement matrix's
verdict for its directive there (placement_matrix.py), so the contract of `.2` can be checked against what ships.

usage (from the repo root): python3 docs/tasks/artifacts/annotation_placement/inbody_census.py GEN.json [...]
  GEN.json: a gen-AST dump (`ast_pipeline G.ebnf --generate-parser -o P.rs --dump-gen-ast GEN.json`), such as those
  docs/tasks/artifacts/engine_universal_services/c189_inline_or_census.py keeps under rust/target/eus189/.
  Optional: PGEN_PLACEMENT_MATRIX=rust/target/annotation_placement/matrix.tsv (the matrix's output) adds the verdicts.
Reads only; prints one line per directive, then one count line per dump.
"""
import json, os, sys

def verdicts():
    path = os.environ.get("PGEN_PLACEMENT_MATRIX", "rust/target/annotation_placement/matrix.tsv")
    v = {}
    if os.path.exists(path):
        for line in open(path, encoding="utf-8"):
            f = line.rstrip("\n").split("\t")
            if len(f) >= 4:
                v[(f[0], f[2])] = f[3]
    return v

def main(paths):
    v = verdicts()
    for p in paths:
        a = json.load(open(p, encoding="utf-8"))["annotations"]
        n_branch = n_mid = 0
        for rule, branches in sorted(a.get("branch_semantic_annotations", {}).items()):
            for i, entries in enumerate(branches):
                for e in entries:
                    n_branch += 1
                    print(f"{os.path.basename(p)}\t{rule}\talternative {i + 1}\tbranch start\t@{e['name']}\t"
                          f"{v.get((e['name'], 'branch'), '?')}")
        for rule, branches in sorted(a.get("branch_mid_sequence_semantic_annotations", {}).items()):
            for i, entries in enumerate(branches):
                for e in entries:
                    n_mid += 1
                    name = e["annotation"]["name"]
                    print(f"{os.path.basename(p)}\t{rule}\talternative {i + 1}\tmid-sequence (depth {e['group_depth']}, "
                          f"position {e['syntax_position']})\t@{name}\t{v.get((name, 'mid'), '?')}")
        print(f"COUNT {os.path.basename(p)} branch_start={n_branch} mid_sequence={n_mid}")

if __name__ == "__main__":
    main(sys.argv[1:])
