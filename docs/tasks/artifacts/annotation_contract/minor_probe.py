#!/usr/bin/env python3
"""ANNOTATION-CONTRACT .14: the minor points, on the interpreter. One case = a grammar, its entry, inputs.
Writes under rust/target/annotation_contract/minor/<pid>/ only (ignored). Reads the debug ast_pipeline.
Run from anywhere: python3 docs/tasks/artifacts/annotation_contract/minor_probe.py [CASE-PREFIX...] Prints: case, input, rc, the accepted= field, the tree (one line) or the error line."""
import json, os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(HERE))))
BIN = os.path.join(REPO, "rust", "target", "debug", "ast_pipeline")
WORK = os.path.join(REPO, "rust", "target", "annotation_contract", "minor", str(os.getpid()))
NUM = 'num := /[0-9]+/\n'
CASES = [
    ("spread_star", 'l := num ("," num)* -> [$1, $2*]\n' + NUM, "l", ["1,2,3"]),
    ("spread_plus", 'l := num ("," num)+ -> [$1, $2+]\n' + NUM, "l", ["1,2,3"]),
    ("spread_qmark", 'l := num ("," num)? -> [$1, $2?]\n' + NUM, "l", ["1,2", "1"]),
    ("flat_alone", 'l := num ("," num)* -> [$2**]\n' + NUM, "l", ["1,2,3"]),
    ("flat_mixed_after", 'l := num ("," num)* -> [$1, $2**]\n' + NUM, "l", ["1,2,3"]),
    ("flat_mixed_before", 'l := num ("," num)* -> [$2**, $1]\n' + NUM, "l", ["1,2,3"]),
    ("obj_four_props_depth3", 'r := "a" "b" "c" "d" -> {p: $1, q: $2, r: $3, s: {t: $4, u: {v: $1}}}\n', "r", ["abcd"]),
    ("num_int", 'r := "a" -> 42\n', "r", ["a"]),
    ("num_frac", 'r := "a" -> 3.14\n', "r", ["a"]),
    ("num_zero", 'r := "a" -> 0\n', "r", ["a"]),
    ("num_neg", 'r := "a" -> -2\n', "r", ["a"]),
    ("num_big", 'r := "a" -> 9007199254740993\n', "r", ["a"]),
    ("null_bare", 'r := "a" -> null\n', "r", ["a"]),
    ("null_in_obj", 'r := "a" -> {min: $1, max: null}\n', "r", ["a"]),
]
def run(name, grammar, entry, inputs):
    d = os.path.join(WORK, name); os.makedirs(d, exist_ok=True)
    g = os.path.join(d, "g.ebnf"); open(g, "w", encoding="utf-8").write("@entry: true\n" + grammar)
    for i, text in enumerate(inputs):
        t = os.path.join(d, f"in{i}.txt"); open(t, "w", encoding="utf-8").write(text)
        a = os.path.join(d, f"ast{i}.json")
        p = subprocess.run([BIN, g, "--interpret-entry-rule", entry, "--interpret-parse", t, "--interpret-parse-ast-json", a],
                           capture_output=True, text=True, timeout=120)
        acc = next((w for w in (p.stdout + p.stderr).split() if w.startswith("accepted=")), "-")
        if os.path.exists(a):
            tree = json.dumps(json.load(open(a)).get("content"), separators=(",", ":"))
        else:
            tree = "ERR " + " ".join((p.stderr or p.stdout).strip().splitlines()[-1:])[:220]
        print(f"{name}\t{text!r}\trc={p.returncode}\t{acc}\t{tree}")
        sys.stdout.flush()
if __name__ == "__main__":
    for c in CASES:
        if len(sys.argv) > 1 and not any(c[0].startswith(x) for x in sys.argv[1:]):
            continue
        run(*c)
