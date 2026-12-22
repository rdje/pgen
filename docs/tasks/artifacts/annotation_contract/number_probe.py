#!/usr/bin/env python3
"""ANNOTATION-CONTRACT.15: what a return template's number literal and `$N` index become, on both backends.

For each literal, `r := "a" -> {n: LIT}` (and for each index, `r := "a" "b" -> {n: $N}`) is
  - read by the interpreter on the text `a` (or `ab`): the value of `n` in the typed tree (run);
  - generated as a parser: the constant the generated source holds for `n` (read in the generated text, not run).

usage (from the repo root): python3 docs/tasks/artifacts/annotation_contract/number_probe.py
Uses the debug ast_pipeline; writes only under rust/target/annotation_contract/numbers/ (ignored).
"""
import json, os, re, subprocess

REPO = os.getcwd()
B = os.path.join(REPO, "rust", "target", "debug", "ast_pipeline")
OUT = os.path.join(REPO, "rust", "target", "annotation_contract", "numbers")

LITERALS = ["42", "1.5", "007", "-0.0", "1.0e3", "1e3", "9007199254740993", "9223372036854775807",
            "9223372036854775808", "18446744073709551616", "-9223372036854775808", "-9223372036854775809", "1.0e400"]
INDICES = ["$2", "$3", "$9223372036854775807", "$99999999999999999999"]


def cell(tag, grammar, text):
    d = os.path.join(OUT, tag); os.makedirs(d, exist_ok=True)
    g, i, o, rs = (os.path.join(d, n) for n in ("g.ebnf", "in.txt", "o.json", "p.rs"))
    open(g, "w").write(grammar); open(i, "w").write(text)
    for f in (o, rs):
        if os.path.exists(f): os.remove(f)
    env = dict(os.environ); env.pop("CI", None); env["PGEN_STRICT_ANNOTATION_VALIDATION"] = "1"
    p = subprocess.run([B, g, "--interpret-entry-rule", "r", "--interpret-parse", i, "--interpret-parse-ast-json", o],
                       capture_output=True, text=True, env=env, timeout=300)
    if p.returncode == 0 and os.path.exists(o):
        interp = json.dumps(json.load(open(o))["content"]["Json"]["n"])
    else:
        interp = "refused: " + next((l.strip() for l in (p.stdout + p.stderr).splitlines() if "rror" in l), "")[:110]
    q = subprocess.run([B, g, "--generate-parser", "--trace", "-o", rs], capture_output=True, text=True, env=env, timeout=600)
    codes = sorted(set(re.findall(r"\b([EW]_RET_[A-Z_]+)\b", q.stdout + q.stderr)))
    if q.returncode == 0 and os.path.exists(rs):
        src = open(rs).read()
        m = re.search(r'\("n",\s*(PgenValue::[A-Za-z0-9_]+\((?:[^()]|\([^()]*\))*\))', src)
        gen = m.group(1) if m else "(a reference: read at parse time)"
    else:
        gen = "refused: " + next((l.strip() for l in (q.stdout + q.stderr).splitlines() if l.startswith("Error")), "")[:110]
    return interp, gen, codes


def main():
    print("template\tinterpreter (run)\tgenerated source (read)\tcodes under strict --trace")
    for lit in LITERALS:
        r = cell("lit_" + re.sub(r"[^0-9a-z]", "_", lit), f'@entry: true\nr := "a" -> {{n: {lit}}}\n', "a")
        print(f"{{n: {lit}}}\t{r[0]}\t{r[1]}\t{' '.join(r[2])}")
    for ref in INDICES:
        r = cell("idx_" + ref[1:], f'@entry: true\nr := "a" "b" -> {{n: {ref}}}\n', "ab")
        print(f"{{n: {ref}}}\t{r[0]}\t{r[1]}\t{' '.join(r[2])}")


if __name__ == "__main__":
    main()
